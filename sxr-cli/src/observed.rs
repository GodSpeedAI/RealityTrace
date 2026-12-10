//! `realitytrace observed ingest|derive` (WP-16): the CLI half over `sxr-observed`.
//! `derive` only reads the ledger. `ingest` appends `observation.recorded`
//! (accepted) or `ingest.rejected` (refused) and no other kind.

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use sxr_core::record_kinds::RecordKind;
use sxr_ledger::ledger::{Ledger, LedgerConfig};
use sxr_observed::compare::{CompareInput, Compared, Evaluator, compare};
use sxr_observed::derive::{Options, Until, derive};
use sxr_observed::df_cli::CliEvaluator;
use sxr_observed::ingest::{
    EXTENSION_KEY, EventValidator, EvidenceIndex, INGEST_NOTE_KEY, REJECTION_NOTE_KEY,
    SignatureCheck, UnsignedOnly, classify,
};
use sxr_observed::qualification::{self, QUALIFICATION_NOTE_KEY, Qualification, REFERENCES_KEY};
use sxr_observed::revision;
use sxr_observed::tail::ExpectedHead;
use sxr_observed::trusted::TrustedKeyVerifier;

use crate::state::{self, Ctx};
use crate::{envelopes, ledger_io};

fn sha_hex(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}

/// Classify and record every envelope in `input` (NDJSON, one per line).
/// Returns the per-line results and whether any line was rejected.
///
/// `trusted_emitters` is the WP-33 `--trusted-emitters` flag (else
/// `REALITYTRACE_TRUSTED_EMITTERS` / `SXR_TRUSTED_EMITTERS`): configured trust
/// is loaded and validated before anything is appended — a configured but
/// missing/malformed trust file is a hard error. Unconfigured keeps the
/// legacy `UnsignedOnly` behaviour byte-identically.
pub fn ingest(
    ctx: &Ctx,
    repo_id: &str,
    input: &str,
    trusted_emitters: Option<&Path>,
) -> Result<(Value, bool)> {
    let verifier = trusted_verifier(trusted_emitters)?;
    let unsigned_only = UnsignedOnly;
    let checker: &dyn SignatureCheck = match &verifier {
        Some(v) => v,
        None => &unsigned_only,
    };
    let enrollment = state::require_enrollment(ctx, repo_id)?;
    let mut repo = ledger_io::open_repo_ledger(ctx, repo_id)?;
    let existing_rows = repo.ledger.read_all().map_err(|e| anyhow!("read: {e}"))?;
    let evidence = EvidenceIndex::from_rows(&existing_rows);
    // Qualifications already recorded on `observation.recorded` rows, keyed
    // by occurrence id. The ledger append is idempotent on the occurrence,
    // so a replay returns the original row and its stored qualification --
    // never a newly computed one from replayed (possibly conflicting)
    // references. The first row for an occurrence wins.
    let mut stored: HashMap<String, (Qualification, Option<String>)> = HashMap::new();
    for row in &existing_rows {
        if row.record_kind != RecordKind::ObservationRecorded.as_str() {
            continue;
        }
        let Ok(payload) = serde_json::from_str::<Value>(&row.payload) else {
            continue;
        };
        let exts = &payload["extensions"];
        let occurrence_id = exts[INGEST_NOTE_KEY]["occurrence_id"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| {
                let ev = &exts[EXTENSION_KEY];
                match (
                    ev["source"]["system"].as_str(),
                    ev["source"]["record_id"].as_str(),
                ) {
                    (Some(system), Some(record_id)) => Some(format!("{system}:{record_id}")),
                    _ => None,
                }
            });
        if let Some(occurrence_id) = occurrence_id {
            stored.entry(occurrence_id).or_insert_with(|| {
                (
                    Qualification::from_json(&exts[QUALIFICATION_NOTE_KEY]),
                    exts[INGEST_NOTE_KEY]["signature_status"]
                        .as_str()
                        .map(str::to_owned),
                )
            });
        }
    }
    let validator = EventValidator::new();
    let mut results = vec![];
    let mut any_rejected = false;
    for (n, line) in input
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let candidate: Value =
            serde_json::from_str(line).unwrap_or_else(|_| Value::String(line.into()));
        match classify(&validator, &candidate, &evidence, checker) {
            Ok(acc) => {
                let oid = format!("interaction:{}", &sha_hex(&acc.occurrence_id)[..24]);
                let run = acc.event["correlation"]["run_id"]
                    .as_str()
                    .unwrap_or("unscoped");
                let key = acc.event["declaration_key"].as_str().unwrap_or_default();
                // The measurement's immutable references ride on the ingest
                // envelope as a RealityTrace-owned sibling extension; the
                // qualification and its limitations are computed here, at the
                // authenticated observation boundary, and recorded on the row.
                // References are authenticated only when the WP-33 verifier
                // confirmed the same-key binding over them
                // (`acc.references_authenticated`); the legacy `UnsignedOnly`
                // path (no trust configured) always reports false, keeping
                // its behaviour unchanged.
                let references = candidate
                    .get("extensions")
                    .and_then(|e| e.get(REFERENCES_KEY));
                let q = qualification::qualify(
                    references,
                    &acc.event,
                    &acc.signature,
                    acc.references_authenticated,
                );
                let sections = json!({
                    "observations": [{"observation_id": oid, "scope": format!("run:{run}")}],
                    "extensions": {
                        EXTENSION_KEY: acc.event,
                        INGEST_NOTE_KEY: {"accepted": true, "signature_status": acc.signature.as_str(),
                                          "occurrence_id": acc.occurrence_id},
                        QUALIFICATION_NOTE_KEY: q.to_json(),
                    },
                });
                let subject_refs = vec![
                    format!("observation:{oid}"),
                    format!("run:{run}"),
                    format!("target:{key}"),
                ];
                let env = envelopes::build(
                    RecordKind::ObservationRecorded,
                    repo_id,
                    &enrollment.checkout_id,
                    None,
                    None,
                    None,
                    vec![],
                    sections,
                    subject_refs.clone(),
                    None,
                    None,
                )?;
                let pos = ledger_io::append_record(
                    &mut repo,
                    RecordKind::ObservationRecorded,
                    Some(sha_hex(&format!("interaction-event+{}", acc.occurrence_id))),
                    subject_refs,
                    &env,
                )?;
                // On a replay the append above was a no-op returning the
                // original row's position; report that row's stored
                // qualification and signature status, not the values newly
                // computed from the replayed envelope. An exact replay is
                // therefore a no-op, and conflicting replayed references
                // never alter (or misreport) the original row.
                let (reported_q, reported_signature) = match stored.get(&acc.occurrence_id) {
                    Some((stored_q, stored_signature)) => (
                        stored_q.clone(),
                        stored_signature
                            .clone()
                            .unwrap_or_else(|| acc.signature.as_str().to_owned()),
                    ),
                    None => {
                        stored.insert(
                            acc.occurrence_id.clone(),
                            (q.clone(), Some(acc.signature.as_str().to_owned())),
                        );
                        (q, acc.signature.as_str().to_owned())
                    }
                };
                results.push(json!({"line": n + 1, "status": "accepted", "occurrence_id": acc.occurrence_id,
                    "signature_status": reported_signature, "qualified": reported_q.qualified,
                    "limitations": reported_q.limitations, "position": ledger_io::ledger_position_json(&pos)}));
            }
            Err(rej) => {
                any_rejected = true;
                let h = rej
                    .candidate_sha256
                    .trim_start_matches("sha256:")
                    .to_owned();
                let sections = json!({
                    "representations": [{"representation_id": format!("representation:rejected:{h}"),
                        "representation_kind": "atomic", "representation_type": "rejected_envelope_candidate",
                        "validation_status": "invalid", "content_hash": rej.candidate_sha256}],
                    "states": [{"state_id": format!("state:ingest-rejected:{h}"), "state_type": "validation",
                        "scope": format!("ingest:{h}")}],
                    "extensions": {REJECTION_NOTE_KEY: {"code": rej.code.as_str(), "reason": rej.reason,
                        "candidate_sha256": rej.candidate_sha256, "hints": rej.hints.to_json()}},
                });
                let subject_refs = vec![
                    format!("representation:rejected:{h}"),
                    format!("ingest:{h}"),
                ];
                let env = envelopes::build(
                    RecordKind::IngestRejected,
                    repo_id,
                    &enrollment.checkout_id,
                    None,
                    None,
                    None,
                    vec![],
                    sections,
                    subject_refs.clone(),
                    None,
                    None,
                )?;
                let pos = ledger_io::append_record(
                    &mut repo,
                    RecordKind::IngestRejected,
                    Some(sha_hex(&format!(
                        "ingest-rejected+{h}+{}",
                        rej.code.as_str()
                    ))),
                    subject_refs,
                    &env,
                )?;
                results.push(
                    json!({"line": n + 1, "status": "rejected", "code": rej.code.as_str(),
                    "reason": rej.reason, "position": ledger_io::ledger_position_json(&pos)}),
                );
            }
        }
    }
    Ok((json!({"results": results}), any_rejected))
}

pub struct DeriveArgs<'a> {
    pub repo: &'a str,
    pub world: &'a str,
    pub scope: &'a str,
    pub episode: &'a str,
    pub kind: &'a str,
    pub until: Option<&'a str>,
    pub profile: &'a str,
    pub declared: Option<&'a Path>,
    pub coverage_manifest: Option<&'a Path>,
    pub independent_systems: &'a [String],
    pub expected_head: Option<ExpectedHead>,
    /// Re-classification (AT-13): the world the events were emitted under.
    pub events_world: Option<&'a str>,
}

fn read_json(p: &Path) -> Result<Value> {
    serde_json::from_slice(&std::fs::read(p).with_context(|| format!("read {}", p.display()))?)
        .with_context(|| format!("parse {}", p.display()))
}

fn read_rows(ctx: &Ctx, repo: &str) -> Result<Vec<sxr_core::LedgerRow>> {
    state::require_enrollment(ctx, repo)?;
    let db = ctx.repo_dir(repo).join("ledger.db");
    if !db.is_file() {
        bail!(
            "ledger for repo {} not found at {}; refusing to treat a missing ledger as empty",
            repo,
            db.display()
        );
    }
    // The startup tail check is off: derive and compare verify the whole chain
    // themselves and report CHAIN_VERIFY_FAILED, the same code for every
    // verification failure.
    let cfg = LedgerConfig {
        tail_verify_on_open: 0,
        ..LedgerConfig::default()
    };
    Ledger::open(&db, repo, cfg)
        .and_then(|l| l.read_all())
        .map_err(|e| anyhow!("open ledger: {e}"))
}

/// Derive the observed representation (read-only). Returns canonical JSON text.
pub fn derive_command(ctx: &Ctx, a: &DeriveArgs) -> Result<String> {
    let rows = read_rows(ctx, a.repo)?;
    let declared_keys = a
        .declared
        .map(|p| -> Result<BTreeSet<String>> {
            serde_json::from_value(read_json(p)?).context("--declared must be a JSON array of keys")
        })
        .transpose()?;
    let coverage_manifest = a
        .coverage_manifest
        .map(|p| -> Result<Vec<(String, String)>> {
            let v: Vec<Value> = serde_json::from_value(read_json(p)?)
                .context("--coverage-manifest must be a JSON array")?;
            v.iter()
                .map(
                    |r| match (r["emitter"].as_str(), r["event_kind"].as_str()) {
                        (Some(e), Some(k)) => Ok((e.to_owned(), k.to_owned())),
                        _ => bail!("--coverage-manifest rows are {{emitter, event_kind}}"),
                    },
                )
                .collect()
        })
        .transpose()?;
    let opts = Options {
        events_world_ref: a.events_world.map(str::to_owned),
        world_ref: a.world.into(),
        scope: a.scope.into(),
        episode_ref: a.episode.into(),
        kind: a.kind.into(),
        profile_id: a.profile.into(),
        until: a
            .until
            .map(Until::parse)
            .transpose()
            .map_err(|e| anyhow!("{e}"))?
            .unwrap_or(Until::Head),
        declared_keys,
        coverage_manifest,
        independent_systems: a.independent_systems.iter().cloned().collect(),
        expected_head: a.expected_head.clone(),
    };
    Ok(derive(&rows, &opts).map_err(|e| anyhow!("{e}"))?.canonical)
}

pub struct CompareArgs<'a> {
    pub repo: &'a str,
    pub observed: &'a Path,
    pub reference: &'a Path,
    pub profile: &'a Path,
    pub mapping: &'a Path,
    pub world: &'a str,
    /// Re-classification (AT-13): the world the frozen reference was frozen under.
    pub reference_world: Option<&'a str>,
    pub declared_snapshot: &'a str,
    pub model: Option<&'a Path>,
    pub domainforge_bin: Option<&'a Path>,
    pub facts_out: Option<&'a Path>,
    pub expected_head: Option<ExpectedHead>,
}

/// The DomainForge binary: `--domainforge-bin`, else the environment variable
/// the other commands use (`REALITYTRACE_DOMAINFORGE_BIN`, `SXR_DOMAINFORGE_BIN`).
/// A configured path that is not a file is an error, never skipped. `PATH` is
/// not searched: the binary that decides must be named.
fn configured_binary(flag: Option<&Path>) -> Result<Option<std::path::PathBuf>> {
    let from_env = ["REALITYTRACE_DOMAINFORGE_BIN", "SXR_DOMAINFORGE_BIN"]
        .iter()
        .find_map(|k| std::env::var_os(k).filter(|v| !v.is_empty()));
    let Some(p) = flag.map(Path::to_path_buf).or(from_env.map(Into::into)) else {
        return Ok(None);
    };
    if !p.is_file() {
        bail!(
            "EVALUATE_UNAVAILABLE: configured DomainForge binary {} is not a file",
            p.display()
        );
    }
    Ok(Some(p))
}

/// The WP-33 trust file: `--trusted-emitters`, else the environment
/// (`REALITYTRACE_TRUSTED_EMITTERS`, `SXR_TRUSTED_EMITTERS`). A configured
/// path that is not a file is an error, never skipped (mirrors
/// `configured_binary`); unconfigured means the legacy `UnsignedOnly` path.
fn configured_trusted_emitters(flag: Option<&Path>) -> Result<Option<std::path::PathBuf>> {
    let from_env = ["REALITYTRACE_TRUSTED_EMITTERS", "SXR_TRUSTED_EMITTERS"]
        .iter()
        .find_map(|k| std::env::var_os(k).filter(|v| !v.is_empty()));
    let Some(p) = flag.map(Path::to_path_buf).or(from_env.map(Into::into)) else {
        return Ok(None);
    };
    if !p.is_file() {
        bail!(
            "TRUSTED_EMITTERS_UNAVAILABLE: configured trusted-emitters file {} is not a file",
            p.display()
        );
    }
    Ok(Some(p))
}

/// Load and validate the configured trust file. Configured-but-malformed is a
/// hard error raised before ingest appends anything; the file is
/// operator-provisioned and must never live inside the enrolled repo.
fn trusted_verifier(flag: Option<&Path>) -> Result<Option<TrustedKeyVerifier>> {
    let Some(p) = configured_trusted_emitters(flag)? else {
        return Ok(None);
    };
    let text = std::fs::read_to_string(&p)
        .with_context(|| format!("read trusted emitters {}", p.display()))?;
    let doc: Value = serde_json::from_str(&text)
        .with_context(|| format!("parse trusted emitters {}", p.display()))?;
    TrustedKeyVerifier::from_trusted_json(&doc)
        .map(Some)
        .map_err(|e| anyhow!("trusted emitters {}: {e}", p.display()))
}

/// Compare the observed representation with the declared expectations.
/// Read-only on the ledger; writes only `--facts-out` (the generated facts
/// file) when asked. Returns canonical JSON text.
pub fn compare_command(ctx: &Ctx, a: &CompareArgs) -> Result<String> {
    let rows = read_rows(ctx, a.repo)?;
    let (observed, reference, profile, mapping) = (
        read_json(a.observed)?,
        read_json(a.reference)?,
        read_json(a.profile)?,
        read_json(a.mapping)?,
    );
    let evaluator = match (configured_binary(a.domainforge_bin)?, a.model) {
        (Some(bin), Some(model)) => {
            Some(CliEvaluator::new(bin, model).map_err(|e| anyhow!("{e}"))?)
        }
        _ => None,
    };
    let Compared {
        canonical, facts, ..
    } = compare(&CompareInput {
        rows: &rows,
        observed: &observed,
        reference: &reference,
        profile: &profile,
        mapping: &mapping,
        world_ref: a.world,
        reference_world_ref: a.reference_world,
        snapshot: a.declared_snapshot,
        expected_head: a.expected_head.clone(),
        evaluator: evaluator.as_ref().map(|e| e as &dyn Evaluator),
    })
    .map_err(|e| anyhow!("{e}"))?;
    if let (Some(path), Some(text)) = (a.facts_out, facts) {
        std::fs::write(path, text).with_context(|| format!("write {}", path.display()))?;
    }
    Ok(canonical)
}

// ------------------------------------------------------------ WP-18 revision

fn read_all(paths: &[String]) -> Result<Vec<Value>> {
    paths.iter().map(|p| read_json(Path::new(p))).collect()
}

pub struct ProposeArgs<'a> {
    pub proposer: &'a str,
    pub scope: &'a str,
    pub old_world: &'a str,
    pub candidate_world: &'a str,
    pub rule: &'a str,
    pub rule_sha256: Option<&'a str>,
    pub compared: &'a [String],
    pub residuals: &'a [String],
    pub intended: &'a str,
    pub semantic_diff_sha256: &'a str,
}

/// Build a revision proposal (`revision-proposal.v1`). Pure: reads the named
/// files, no ledger.
pub fn propose_command(a: &ProposeArgs) -> Result<String> {
    let rule = read_json(Path::new(a.rule))?;
    let compared = read_all(a.compared)?;
    let intended: Value = serde_json::from_str(a.intended)
        .or_else(|_| read_json(Path::new(a.intended)))
        .context("--intended is neither JSON nor a JSON file")?;
    let doc = revision::propose(&revision::ProposeInput {
        proposer: a.proposer,
        scope: a.scope,
        old_world_ref: a.old_world,
        candidate_world_ref: a.candidate_world,
        rule: &rule,
        rule_sha256: a.rule_sha256,
        compared: &compared,
        diagnosis_residuals: a.residuals,
        intended_changes: &intended,
        semantic_diff_sha256: a.semantic_diff_sha256,
    })
    .map_err(|e| anyhow!("{e}"))?;
    revision::canonical(&doc).map_err(|e| anyhow!("{e}"))
}

/// The regression matrix text and whether it failed.
pub fn regression_command(
    proposal: &str,
    old: &[String],
    new: &[String],
) -> Result<(String, bool)> {
    let proposal = read_json(Path::new(proposal))?;
    let (old, new) = (read_all(old)?, read_all(new)?);
    let doc = revision::regression_matrix(&revision::MatrixInput {
        proposal: &proposal,
        old: &old,
        new: &new,
    })
    .map_err(|e| anyhow!("{e}"))?;
    let failed = doc["verdict"] == json!("fail");
    Ok((
        revision::canonical(&doc).map_err(|e| anyhow!("{e}"))?,
        failed,
    ))
}

pub struct DeltaArgs<'a> {
    pub frozen: &'a str,
    pub frozen_sha256: Option<&'a str>,
    pub old: &'a str,
    pub new: &'a str,
    pub control_old: Option<&'a str>,
    pub control_new: Option<&'a str>,
}

pub fn capability_delta_command(a: &DeltaArgs) -> Result<String> {
    let rd = |p: &str| read_json(Path::new(p));
    let (frozen, old, new) = (rd(a.frozen)?, rd(a.old)?, rd(a.new)?);
    let control_old = a.control_old.map(rd).transpose()?;
    let control_new = a.control_new.map(rd).transpose()?;
    let doc = revision::capability_delta(&revision::DeltaInput {
        frozen: &frozen,
        frozen_sha256: a.frozen_sha256,
        old: &old,
        new: &new,
        control_old: control_old.as_ref(),
        control_new: control_new.as_ref(),
    })
    .map_err(|e| anyhow!("{e}"))?;
    revision::canonical(&doc).map_err(|e| anyhow!("{e}"))
}
