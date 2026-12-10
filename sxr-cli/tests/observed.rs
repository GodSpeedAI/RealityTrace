//! WP-16 CLI end to end: `observed ingest` records accepted and rejected
//! events, `observed derive` is read-only, byte-identical, window-bounded and
//! refuses a tampered ledger with CHAIN_VERIFY_FAILED.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use sxr_ledger::ledger::{Ledger, LedgerConfig, PendingEntry};

const WORLD: &str =
    "world:sop@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const EPISODE: &str =
    "episode:case1:step1:1@sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const KEY: &str = "concept:6ba7b810-9dad-51d1-80b4-00c04fd430c8";

fn sxr(xdg: &Path, args: &[&str]) -> Output {
    Command::new(PathBuf::from(env!("CARGO_BIN_EXE_realitytrace")))
        .args(args)
        .env("XDG_DATA_HOME", xdg.join("data"))
        .env("XDG_STATE_HOME", xdg.join("state"))
        .env_remove("SXR_DAEMON_SOCKET")
        .output()
        .expect("run realitytrace")
}

fn git_repo(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("README"), "fixture\n").unwrap();
    for args in [
        vec!["init", "-q"],
        vec!["add", "-A"],
        vec![
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "commit",
            "-qm",
            "init",
        ],
    ] {
        assert!(
            Command::new("git")
                .args(&args)
                .current_dir(dir)
                .status()
                .unwrap()
                .success()
        );
    }
}

fn ext(record_id: &str, seq: u64) -> Value {
    json!({
        "world_ref": WORLD, "semantic_ref": "sop::Step", "declaration_key": KEY,
        "actor": {"principal": "p1", "role": "clerk"}, "operation": "approve", "resource": "invoice-1",
        "context": {"case_id": "case1", "plan_item_id": "step1", "episode_ref": EPISODE},
        "correlation": {"case_id": "case1"}, "authority": {"decision_id": "not_required"},
        "outcome": {"status": "succeeded"},
        "source": {"system": "sea-forge", "record_id": record_id, "sequence": seq, "recorded_at": "2026-11-14T10:00:00Z"},
        "executor_provenance": "program", "kind": "evaluated", "expectation_refs": ["question:q1"]
    })
}

fn line(e: &Value) -> String {
    json!({"envelope_kind": "execution_trace", "extensions": {"godspeed.interaction_event": e}})
        .to_string()
}

/// The measurement references an emitter supplies alongside the interaction event.
fn refs() -> Value {
    json!({
        "expectation": "question:q1",
        "criterion": "crit:config-parses",
        "run": "run:42",
        "instrument": "instrument:json-check",
        "invocation": "inv:op-2",
        "attempt": "attempt:op-2",
        "showing": "showing:op-2"
    })
}

/// An envelope carrying the interaction event plus the measurement references.
fn line_with_refs(e: &Value, refs: &Value) -> String {
    json!({"envelope_kind": "execution_trace",
        "extensions": {"godspeed.interaction_event": e, "sxr.observation_references": refs}})
    .to_string()
}

fn derive(xdg: &Path, repo_id: &str, extra: &[&str]) -> Output {
    let mut a = vec![
        "observed",
        "derive",
        "--repo",
        repo_id,
        "--world",
        WORLD,
        "--scope",
        "case:case1",
        "--episode",
        EPISODE,
        "--kind",
        "evaluated",
    ];
    a.extend_from_slice(extra);
    sxr(xdg, &a)
}

#[test]
fn ingest_records_rejections_and_derive_is_deterministic_bounded_and_tamper_evident() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    git_repo(&repo);
    let enrolled = sxr(
        tmp.path(),
        &["repo", "enroll", repo.to_str().unwrap(), "--json"],
    );
    assert!(enrolled.status.success());
    let repo_id = serde_json::from_slice::<Value>(&enrolled.stdout).unwrap()["repo_id"]
        .as_str()
        .unwrap()
        .to_string();
    let db = tmp
        .path()
        .join("data/sxr/repos")
        .join(&repo_id)
        .join("ledger.db");

    // Evidence records exist in the ledger for r1 and r2 only.
    {
        let mut l = Ledger::open(&db, &repo_id, LedgerConfig::default()).unwrap();
        for r in ["r1", "r2"] {
            l.append(&PendingEntry {
                record_kind: "evidence.recorded".into(),
                idempotency_key: Some(format!("ev-{r}")),
                subject_refs: vec![],
                payload: json!({"evidence": [{"evidence_id": format!("evidence:recorded:{r}")}]})
                    .to_string(),
                entry_ulid: None,
                committed_at: None,
            })
            .unwrap();
        }
    }
    let mut no_world = ext("r1", 9);
    no_world.as_object_mut().unwrap().remove("world_ref");
    let input = [
        line(&ext("r1", 1)),
        line(&no_world),
        line(&ext("r3", 3)),
        line(&ext("r2", 2)),
    ]
    .join("\n");
    let f = tmp.path().join("events.ndjson");
    std::fs::write(&f, input).unwrap();
    let ing = sxr(
        tmp.path(),
        &[
            "observed",
            "ingest",
            "--repo",
            &repo_id,
            "--file",
            f.to_str().unwrap(),
        ],
    );
    assert_eq!(
        ing.status.code(),
        Some(4),
        "{}",
        String::from_utf8_lossy(&ing.stderr)
    );
    let out: Value = serde_json::from_slice(&ing.stdout).unwrap();
    let results = out["ingest"]["results"].as_array().unwrap();
    let status: Vec<(&str, &str)> = results
        .iter()
        .map(|r| {
            (
                r["status"].as_str().unwrap(),
                r["code"].as_str().unwrap_or("-"),
            )
        })
        .collect();
    assert_eq!(
        status,
        [
            ("accepted", "-"),
            ("rejected", "INGEST_REJECTED_IDENTITY"),
            ("rejected", "INGEST_REJECTED_EVIDENCE"),
            ("accepted", "-")
        ]
    );
    assert_eq!(results[0]["signature_status"], "unsigned");

    // Re-delivery is a ledger no-op.
    let again = sxr(
        tmp.path(),
        &[
            "observed",
            "ingest",
            "--repo",
            &repo_id,
            "--file",
            f.to_str().unwrap(),
        ],
    );
    let n_rows = |db: &Path| {
        Ledger::open(db, &repo_id, LedgerConfig::default())
            .unwrap()
            .count()
            .unwrap()
    };
    let rows_after_first = n_rows(&db);
    assert_eq!(again.status.code(), Some(4));
    assert_eq!(n_rows(&db), rows_after_first, "re-delivery must not append");

    // Derive: twice identical; rejected counted, never an observation; read-only.
    let a = derive(tmp.path(), &repo_id, &["--independent-system", "sea-forge"]);
    assert!(a.status.success(), "{}", String::from_utf8_lossy(&a.stderr));
    let b = derive(tmp.path(), &repo_id, &["--independent-system", "sea-forge"]);
    assert_eq!(a.stdout, b.stdout);
    assert_eq!(n_rows(&db), rows_after_first, "derive must not write");
    let doc: Value = serde_json::from_slice(&a.stdout).unwrap();
    let rep = &doc["representation"];
    assert_eq!(rep["nodes"][0]["frequency"], 2);
    assert_eq!(rep["nodes"][0]["independent_occurrence_count"], 2);
    assert_eq!(rep["uncertainty"]["rejected_event_count"], 2);
    assert_eq!(rep["uncertainty"]["unverified_event_count"], 0);

    // --until excludes later records and changes the hash.
    let obs: Vec<u64> = Ledger::open(&db, &repo_id, LedgerConfig::default())
        .unwrap()
        .read_all()
        .unwrap()
        .iter()
        .filter(|r| r.record_kind == "observation.recorded")
        .map(|r| r.append_ordinal)
        .collect();
    assert_eq!(obs.len(), 2);
    let cut = derive(tmp.path(), &repo_id, &["--until", &obs[0].to_string()]);
    assert!(
        cut.status.success(),
        "{}",
        String::from_utf8_lossy(&cut.stderr)
    );
    let cut: Value = serde_json::from_slice(&cut.stdout).unwrap();
    assert_eq!(cut["window"]["last_ordinal"], obs[0]);
    assert_eq!(cut["representation"]["nodes"][0]["frequency"], 1);
    assert_ne!(cut["representation_id"], doc["representation_id"]);

    // --out writes the same bytes the stdout form prints.
    let o = tmp.path().join("rep.json");
    let plain = derive(tmp.path(), &repo_id, &[]);
    let w = derive(tmp.path(), &repo_id, &["--out", o.to_str().unwrap()]);
    assert!(w.status.success());
    assert_eq!(std::fs::read(&o).unwrap(), plain.stdout);

    // Tamper: delete one occurrence from the ledger copy.
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute_batch(&format!(
            "DELETE FROM ledger WHERE append_ordinal = {}",
            obs[0]
        ))
        .unwrap();
    let t = derive(tmp.path(), &repo_id, &[]);
    assert_eq!(t.status.code(), Some(5));
    assert!(
        String::from_utf8_lossy(&t.stderr).contains("CHAIN_VERIFY_FAILED"),
        "{}",
        String::from_utf8_lossy(&t.stderr)
    );
}

/// #213: an observation carries the measurement's immutable references, and its
/// qualification and limitation facts are recorded at the authenticated
/// observation boundary and readable through the existing read path. A missing
/// reference is exposed as unqualified; an unsigned (merely-claimed) producer
/// identity never counts as standing.
#[test]
fn observation_references_are_carried_and_qualified_or_limited() {
    use sxr_observed::qualification::QUALIFICATION_NOTE_KEY;

    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    git_repo(&repo);
    let enrolled = sxr(
        tmp.path(),
        &["repo", "enroll", repo.to_str().unwrap(), "--json"],
    );
    assert!(enrolled.status.success());
    let repo_id = serde_json::from_slice::<Value>(&enrolled.stdout).unwrap()["repo_id"]
        .as_str()
        .unwrap()
        .to_string();
    let db = tmp
        .path()
        .join("data/sxr/repos")
        .join(&repo_id)
        .join("ledger.db");
    {
        let mut l = Ledger::open(&db, &repo_id, LedgerConfig::default()).unwrap();
        for r in ["r1", "r2"] {
            l.append(&PendingEntry {
                record_kind: "evidence.recorded".into(),
                idempotency_key: Some(format!("ev-{r}")),
                subject_refs: vec![],
                payload: json!({"evidence": [{"evidence_id": format!("evidence:recorded:{r}")}]})
                    .to_string(),
                entry_ulid: None,
                committed_at: None,
            })
            .unwrap();
        }
    }

    // r1 carries every reference; r2 is missing the instrument reference.
    let mut incomplete = refs();
    incomplete.as_object_mut().unwrap().remove("instrument");
    let input = [
        line_with_refs(&ext("r1", 1), &refs()),
        line_with_refs(&ext("r2", 2), &incomplete),
    ]
    .join("\n");
    let f = tmp.path().join("events.ndjson");
    std::fs::write(&f, input).unwrap();
    let ing = sxr(
        tmp.path(),
        &[
            "observed",
            "ingest",
            "--repo",
            &repo_id,
            "--file",
            f.to_str().unwrap(),
        ],
    );
    assert!(
        ing.status.success(),
        "{}",
        String::from_utf8_lossy(&ing.stderr)
    );

    // The facts are recorded on the observation rows an independent reader reads
    // back through the existing ledger read path.
    let rows = Ledger::open(&db, &repo_id, LedgerConfig::default())
        .unwrap()
        .read_all()
        .unwrap();
    let note_of = |record_id: &str| -> Value {
        let row = rows
            .iter()
            .find(|r| {
                r.record_kind == "observation.recorded"
                    && r.payload.contains(&format!("sea-forge:{record_id}"))
                    && r.payload
                        .contains(&format!("\"record_id\":\"{record_id}\""))
            })
            .unwrap_or_else(|| panic!("no observation row for {record_id}"));
        serde_json::from_str::<Value>(&row.payload).unwrap()["extensions"][QUALIFICATION_NOTE_KEY]
            .clone()
    };
    let q1 = note_of("r1");
    assert_eq!(q1["qualified"], false, "{q1}");
    assert_eq!(q1["claimed_source"], "sea-forge");
    assert_eq!(q1["producer_standing"], "unsigned");
    assert_eq!(q1["references"]["criterion"], "crit:config-parses");
    assert_eq!(q1["references"]["attempt"], "attempt:op-2");
    assert_eq!(q1["references"]["showing"], "showing:op-2");
    assert_eq!(
        q1["limitations"],
        json!(["unverified_source_identity", "unverified_references"]),
        "{q1}"
    );

    let q2 = note_of("r2");
    assert_eq!(q2["references"]["instrument"], Value::Null, "{q2}");
    assert!(
        q2["limitations"]
            .as_array()
            .unwrap()
            .contains(&json!("missing_reference:instrument")),
        "{q2}"
    );

    // Derive exposes the same facts through its read path.
    let d = derive(tmp.path(), &repo_id, &[]);
    assert!(d.status.success(), "{}", String::from_utf8_lossy(&d.stderr));
    let doc: Value = serde_json::from_slice(&d.stdout).unwrap();
    let qs = doc["qualifications"].as_array().unwrap();
    assert_eq!(qs.len(), 2, "{doc}");
    let by_id = |id: &str| qs.iter().find(|q| q["occurrence_id"] == json!(id)).unwrap();
    assert_eq!(
        by_id("sea-forge:r1")["references"]["criterion"],
        "crit:config-parses"
    );
    assert_eq!(by_id("sea-forge:r1")["producer_standing"], "unsigned");
    assert!(
        by_id("sea-forge:r2")["limitations"]
            .as_array()
            .unwrap()
            .contains(&json!("missing_reference:instrument"))
    );

    // Replay of r2 carrying (conflicting) complete references: the ledger
    // returns the original row, so the result must report the stored
    // qualification -- not the newly computed one -- and append nothing.
    let replay_file = tmp.path().join("replay.ndjson");
    std::fs::write(&replay_file, line_with_refs(&ext("r2", 2), &refs())).unwrap();
    let replay = sxr(
        tmp.path(),
        &[
            "observed",
            "ingest",
            "--repo",
            &repo_id,
            "--file",
            replay_file.to_str().unwrap(),
        ],
    );
    assert!(
        replay.status.success(),
        "{}",
        String::from_utf8_lossy(&replay.stderr)
    );
    let replay_out: Value = serde_json::from_slice(&replay.stdout).unwrap();
    let replay_results = replay_out["ingest"]["results"].as_array().unwrap();
    assert_eq!(
        replay_results[0]["qualified"], q2["qualified"],
        "replay must return the stored qualification: {replay_out}"
    );
    assert_eq!(
        replay_results[0]["limitations"], q2["limitations"],
        "replay must return the stored limitations: {replay_out}"
    );
    let rows_after_replay = Ledger::open(&db, &repo_id, LedgerConfig::default())
        .unwrap()
        .read_all()
        .unwrap();
    assert_eq!(
        rows_after_replay
            .iter()
            .filter(|r| r.record_kind == "observation.recorded")
            .count(),
        2,
        "conflicting replay must not append a new observation row"
    );
    let stored_q2_row = rows_after_replay
        .iter()
        .find(|r| {
            r.record_kind == "observation.recorded" && r.payload.contains("\"record_id\":\"r2\"")
        })
        .unwrap();
    let stored_q2: Value =
        serde_json::from_str::<Value>(&stored_q2_row.payload).unwrap()["extensions"]
            [QUALIFICATION_NOTE_KEY]
            .clone();
    assert_eq!(stored_q2, q2, "the original row must be preserved");
}

// ------------------------------------------------------------ WP-33 (#215)

/// WP-33 fixed test seed (bytes 0x01..=0x20); signing in tests only.
const WP33_SEED: [u8; 32] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32,
];
const WP33_KEY_ID: &str = "wl:wp33-test/1";

fn wp33_sign(canonical_bytes: &str) -> String {
    use base64::{Engine, engine::general_purpose::STANDARD as B64};
    use ed25519_dalek::{Signer, SigningKey};
    B64.encode(
        SigningKey::from_bytes(&WP33_SEED)
            .sign(canonical_bytes.as_bytes())
            .to_bytes(),
    )
}

fn wp33_public_key_b64() -> String {
    use base64::{Engine, engine::general_purpose::STANDARD as B64};
    use ed25519_dalek::SigningKey;
    B64.encode(
        SigningKey::from_bytes(&WP33_SEED)
            .verifying_key()
            .to_bytes(),
    )
}

/// Envelope line: signed event + references + binding, all over the golden
/// WP-33 payloads. Pass tampered refs (with the original binding) to model a
/// post-signing modification.
fn wp33_line(record_id: &str, seq: u64, refs_value: &Value) -> String {
    use sxr_observed::trusted::{PINNED_ALG, binding_payload, event_without_emitter};
    let mut e = ext(record_id, seq);
    let sig = wp33_sign(&sxr_observed::canon::canonical(&e).unwrap());
    e["emitter"] = json!({"signature": {"key_id": WP33_KEY_ID, "alg": PINNED_ALG, "sig": sig}});
    let payload = binding_payload(&event_without_emitter(&e), &refs());
    let bsig = wp33_sign(&sxr_observed::canon::canonical(&payload).unwrap());
    let binding = json!({"key_id": WP33_KEY_ID, "alg": PINNED_ALG, "sig": bsig});
    json!({"envelope_kind": "execution_trace",
        "extensions": {"godspeed.interaction_event": e,
                       "sxr.observation_references": refs_value,
                       "sxr.observation_references_binding": binding}})
    .to_string()
}

fn wp33_trust_file(dir: &Path) -> PathBuf {
    let p = dir.join("trusted-emitters.json");
    std::fs::write(
        &p,
        json!({"emitters": [{"key_id": WP33_KEY_ID, "alg": "ed25519",
                              "public_key": wp33_public_key_b64(),
                              "source_system": "sea-forge"}]})
        .to_string(),
    )
    .unwrap();
    p
}

/// Enrolled repo with evidence rows for r1/r2; returns (tmpdir, repo_id, db).
fn wp33_repo() -> (tempfile::TempDir, String, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    git_repo(&repo);
    let enrolled = sxr(
        tmp.path(),
        &["repo", "enroll", repo.to_str().unwrap(), "--json"],
    );
    assert!(enrolled.status.success(), "enroll failed");
    let repo_id = serde_json::from_slice::<Value>(&enrolled.stdout).unwrap()["repo_id"]
        .as_str()
        .unwrap()
        .to_string();
    let db = tmp
        .path()
        .join("data/sxr/repos")
        .join(&repo_id)
        .join("ledger.db");
    {
        let mut l = Ledger::open(&db, &repo_id, LedgerConfig::default()).unwrap();
        for r in ["r1", "r2"] {
            l.append(&PendingEntry {
                record_kind: "evidence.recorded".into(),
                idempotency_key: Some(format!("ev-{r}")),
                subject_refs: vec![],
                payload: json!({"evidence": [{"evidence_id": format!("evidence:recorded:{r}")}]})
                    .to_string(),
                entry_ulid: None,
                committed_at: None,
            })
            .unwrap();
        }
    }
    (tmp, repo_id, db)
}

fn wp33_ingest(xdg: &Path, repo_id: &str, file: &Path, extra: &[&str]) -> Output {
    let mut args = vec![
        "observed",
        "ingest",
        "--repo",
        repo_id,
        "--file",
        file.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    sxr(xdg, &args)
}

fn wp33_observation_count(db: &Path, repo_id: &str) -> usize {
    Ledger::open(db, repo_id, LedgerConfig::default())
        .unwrap()
        .read_all()
        .unwrap()
        .iter()
        .filter(|r| r.record_kind == "observation.recorded")
        .count()
}

#[test]
fn wp33_signed_trusted_ingest_qualifies_the_observation() {
    use sxr_observed::qualification::QUALIFICATION_NOTE_KEY;
    let (tmp, repo_id, db) = wp33_repo();
    let trust = wp33_trust_file(tmp.path());
    let f = tmp.path().join("signed.ndjson");
    std::fs::write(&f, wp33_line("r1", 1, &refs())).unwrap();
    let ing = wp33_ingest(
        tmp.path(),
        &repo_id,
        &f,
        &["--trusted-emitters", trust.to_str().unwrap()],
    );
    assert!(
        ing.status.success(),
        "{}",
        String::from_utf8_lossy(&ing.stderr)
    );
    let out: Value = serde_json::from_slice(&ing.stdout).unwrap();
    let result = &out["ingest"]["results"].as_array().unwrap()[0];
    assert_eq!(result["signature_status"], "verified", "{out}");
    assert_eq!(result["qualified"], true, "{out}");
    assert_eq!(result["limitations"], json!([]), "{out}");
    // The recorded note is the SEA-acceptable shape.
    let rows = Ledger::open(&db, &repo_id, LedgerConfig::default())
        .unwrap()
        .read_all()
        .unwrap();
    let row = rows
        .iter()
        .find(|r| r.record_kind == "observation.recorded")
        .unwrap();
    let note = serde_json::from_str::<Value>(&row.payload).unwrap()["extensions"]
        [QUALIFICATION_NOTE_KEY]
        .clone();
    assert_eq!(note["qualified"], true, "{note}");
    assert_eq!(note["producer_standing"], "verified", "{note}");
    assert_eq!(note["limitations"], json!([]), "{note}");
}

#[test]
fn wp33_tampered_references_stay_verified_but_unqualified() {
    let (tmp, repo_id, _db) = wp33_repo();
    let trust = wp33_trust_file(tmp.path());
    let mut tampered = refs();
    tampered["criterion"] = json!("crit:forged");
    let f = tmp.path().join("tampered.ndjson");
    std::fs::write(&f, wp33_line("r1", 1, &tampered)).unwrap();
    let ing = wp33_ingest(
        tmp.path(),
        &repo_id,
        &f,
        &["--trusted-emitters", trust.to_str().unwrap()],
    );
    assert!(
        ing.status.success(),
        "{}",
        String::from_utf8_lossy(&ing.stderr)
    );
    let out: Value = serde_json::from_slice(&ing.stdout).unwrap();
    let result = &out["ingest"]["results"].as_array().unwrap()[0];
    assert_eq!(result["signature_status"], "verified", "{out}");
    assert_eq!(result["qualified"], false, "{out}");
    assert_eq!(
        result["limitations"],
        json!(["unverified_references"]),
        "{out}"
    );
}

#[test]
fn wp33_trusted_emitters_env_var_configures_the_verifier() {
    let (tmp, repo_id, _db) = wp33_repo();
    let trust = wp33_trust_file(tmp.path());
    let f = tmp.path().join("signed.ndjson");
    std::fs::write(&f, wp33_line("r1", 1, &refs())).unwrap();
    let ing = Command::new(PathBuf::from(env!("CARGO_BIN_EXE_realitytrace")))
        .args([
            "observed",
            "ingest",
            "--repo",
            &repo_id,
            "--file",
            f.to_str().unwrap(),
        ])
        .env("XDG_DATA_HOME", tmp.path().join("data"))
        .env("XDG_STATE_HOME", tmp.path().join("state"))
        .env_remove("SXR_DAEMON_SOCKET")
        .env("REALITYTRACE_TRUSTED_EMITTERS", &trust)
        .output()
        .expect("run realitytrace");
    assert!(
        ing.status.success(),
        "{}",
        String::from_utf8_lossy(&ing.stderr)
    );
    let out: Value = serde_json::from_slice(&ing.stdout).unwrap();
    let result = &out["ingest"]["results"].as_array().unwrap()[0];
    assert_eq!(result["signature_status"], "verified", "{out}");
    assert_eq!(result["qualified"], true, "{out}");
}

#[test]
fn wp33_malformed_trust_file_is_a_hard_error_before_any_append() {
    let (tmp, repo_id, db) = wp33_repo();
    let f = tmp.path().join("signed.ndjson");
    std::fs::write(&f, wp33_line("r1", 1, &refs())).unwrap();
    for bad_content in [
        "not json".to_string(),
        json!({"emitters": [{"key_id": WP33_KEY_ID, "alg": "ed25519", "public_key": "AAAA"}]})
            .to_string(),
    ] {
        let bad = tmp.path().join("bad-trust.json");
        std::fs::write(&bad, &bad_content).unwrap();
        let before = wp33_observation_count(&db, &repo_id);
        let ing = wp33_ingest(
            tmp.path(),
            &repo_id,
            &f,
            &["--trusted-emitters", bad.to_str().unwrap()],
        );
        assert!(
            !ing.status.success(),
            "malformed trust file must fail ingest: {bad_content}"
        );
        assert_eq!(
            wp33_observation_count(&db, &repo_id),
            before,
            "nothing may be appended on a trust-config error"
        );
    }
    // Configured but missing file: also a hard error, nothing appended.
    let missing = tmp.path().join("does-not-exist.json");
    let before = wp33_observation_count(&db, &repo_id);
    let ing = wp33_ingest(
        tmp.path(),
        &repo_id,
        &f,
        &["--trusted-emitters", missing.to_str().unwrap()],
    );
    assert!(!ing.status.success(), "missing trust file must fail");
    assert_eq!(wp33_observation_count(&db, &repo_id), before);
}

#[test]
fn wp33_replay_returns_the_stored_qualification() {
    let (tmp, repo_id, db) = wp33_repo();
    let trust = wp33_trust_file(tmp.path());
    let extra = ["--trusted-emitters", trust.to_str().unwrap()];
    let f = tmp.path().join("signed.ndjson");
    std::fs::write(&f, wp33_line("r1", 1, &refs())).unwrap();
    let first = wp33_ingest(tmp.path(), &repo_id, &f, &extra);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(wp33_observation_count(&db, &repo_id), 1);

    // Replay the same occurrence with tampered references: the stored
    // qualification stands and nothing is appended.
    let mut tampered = refs();
    tampered["criterion"] = json!("crit:forged");
    std::fs::write(&f, wp33_line("r1", 1, &tampered)).unwrap();
    let replay = wp33_ingest(tmp.path(), &repo_id, &f, &extra);
    assert!(
        replay.status.success(),
        "{}",
        String::from_utf8_lossy(&replay.stderr)
    );
    let out: Value = serde_json::from_slice(&replay.stdout).unwrap();
    let result = &out["ingest"]["results"].as_array().unwrap()[0];
    assert_eq!(
        result["qualified"], true,
        "stored qualification wins: {out}"
    );
    assert_eq!(result["limitations"], json!([]), "{out}");
    assert_eq!(
        wp33_observation_count(&db, &repo_id),
        1,
        "replay must not append"
    );
}

// ------------------------------------------------- evidence anchor (#215)

/// Enrolled repo with NO seeded evidence rows: the anchor command itself
/// must mint the row `observed ingest` resolves against.
fn anchor_repo() -> (tempfile::TempDir, String, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    git_repo(&repo);
    let enrolled = sxr(
        tmp.path(),
        &["repo", "enroll", repo.to_str().unwrap(), "--json"],
    );
    assert!(enrolled.status.success(), "enroll failed");
    let repo_id = serde_json::from_slice::<Value>(&enrolled.stdout).unwrap()["repo_id"]
        .as_str()
        .unwrap()
        .to_string();
    let db = tmp
        .path()
        .join("data/sxr/repos")
        .join(&repo_id)
        .join("ledger.db");
    (tmp, repo_id, db)
}

fn anchor_cmd(xdg: &Path, repo_id: &str, evidence_id: &str, extra: &[&str]) -> Output {
    let mut a = vec![
        "evidence",
        "anchor",
        "--repo",
        repo_id,
        "--evidence-id",
        evidence_id,
    ];
    a.extend_from_slice(extra);
    sxr(xdg, &a)
}

fn anchor_rows(db: &Path, repo_id: &str) -> Vec<sxr_core::LedgerRow> {
    Ledger::open(db, repo_id, LedgerConfig::default())
        .unwrap()
        .read_all()
        .unwrap()
        .into_iter()
        .filter(|r| r.record_kind == "evidence.recorded")
        .collect()
}

#[test]
fn evidence_anchor_mints_resolvable_row_and_unsigned_ingest_accepts() {
    let (tmp, repo_id, db) = anchor_repo();
    // Payload as a JSON file (the string form is exercised below).
    let payload_file = tmp.path().join("anchor-payload.json");
    std::fs::write(
        &payload_file,
        json!({"criterion": "crit:host", "run": "run:host"}).to_string(),
    )
    .unwrap();
    let out = anchor_cmd(
        tmp.path(),
        &repo_id,
        "evidence:recorded:host1",
        &[
            "--type",
            "host_measurement",
            "--payload",
            payload_file.to_str().unwrap(),
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["evidence_id"], "evidence:recorded:host1", "{v}");
    assert_eq!(v["evidence_type"], "host_measurement", "{v}");
    assert_eq!(v["record_kind"], "evidence.recorded", "{v}");
    assert_eq!(v["already_committed"], false, "{v}");
    assert!(
        v["ledger_position"]["append_ordinal"].as_u64().is_some(),
        "{v}"
    );

    // Exactly one evidence.recorded row, minted through the standard
    // envelope path, whose evidence[].evidence_id matches the seeded
    // shape EvidenceIndex reads.
    let rows = anchor_rows(&db, &repo_id);
    assert_eq!(rows.len(), 1);
    let payload: Value = serde_json::from_str(&rows[0].payload).unwrap();
    assert_eq!(payload["envelope_kind"], "evidence_packet", "{payload}");
    assert!(
        payload["envelope_id"]
            .as_str()
            .is_some_and(|s| !s.is_empty()),
        "{payload}"
    );
    let item = &payload["evidence"][0];
    assert_eq!(item["evidence_id"], "evidence:recorded:host1", "{item}");
    assert_eq!(item["evidence_type"], "host_measurement", "{item}");
    assert_eq!(
        payload["extensions"]["sxr.evidence_anchor"]["payload"],
        json!({"criterion": "crit:host", "run": "run:host"}),
        "{payload}"
    );

    // Unsigned observed ingest resolves source.record_id against the
    // anchored row (via the stripped `evidence:recorded:` prefix).
    let f = tmp.path().join("events.ndjson");
    std::fs::write(&f, line(&ext("host1", 1))).unwrap();
    let ing = sxr(
        tmp.path(),
        &[
            "observed",
            "ingest",
            "--repo",
            &repo_id,
            "--file",
            f.to_str().unwrap(),
        ],
    );
    assert!(
        ing.status.success(),
        "{}",
        String::from_utf8_lossy(&ing.stderr)
    );
    let out_v: Value = serde_json::from_slice(&ing.stdout).unwrap();
    let result = &out_v["ingest"]["results"].as_array().unwrap()[0];
    assert_eq!(result["status"], "accepted", "{out_v}");
    assert_eq!(result["signature_status"], "unsigned", "{out_v}");
}

#[test]
fn evidence_anchor_replay_is_idempotent_and_conflicting_payload_is_refused() {
    let (tmp, repo_id, db) = anchor_repo();
    // Payload as an inline JSON string; --evidence-type spelling.
    let extra = [
        "--evidence-type",
        "host_measurement",
        "--payload",
        "{\"criterion\":\"crit:host\"}",
    ];
    let first = anchor_cmd(tmp.path(), &repo_id, "evidence:recorded:host2", &extra);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let first_v: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(first_v["already_committed"], false, "{first_v}");
    let first_ordinal = first_v["ledger_position"]["append_ordinal"].clone();

    // Exact replay: accepted no-op reporting the existing row.
    let replay = anchor_cmd(tmp.path(), &repo_id, "evidence:recorded:host2", &extra);
    assert!(
        replay.status.success(),
        "{}",
        String::from_utf8_lossy(&replay.stderr)
    );
    let replay_v: Value = serde_json::from_slice(&replay.stdout).unwrap();
    assert_eq!(replay_v["already_committed"], true, "{replay_v}");
    assert_eq!(
        replay_v["ledger_position"]["append_ordinal"], first_ordinal,
        "{replay_v}"
    );
    assert_eq!(
        anchor_rows(&db, &repo_id).len(),
        1,
        "replay must not append"
    );

    // Same id, different payload: explicit refusal, nothing appended.
    for conflicting in [
        vec![
            "--evidence-type",
            "host_measurement",
            "--payload",
            "{\"criterion\":\"crit:other\"}",
        ],
        vec![
            "--evidence-type",
            "test_result",
            "--payload",
            "{\"criterion\":\"crit:host\"}",
        ],
        vec!["--evidence-type", "host_measurement"],
    ] {
        let out = anchor_cmd(
            tmp.path(),
            &repo_id,
            "evidence:recorded:host2",
            &conflicting,
        );
        assert_eq!(
            out.status.code(),
            Some(3),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("already anchored"),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            anchor_rows(&db, &repo_id).len(),
            1,
            "conflicting anchor must not append"
        );
    }
}

#[test]
fn evidence_anchor_refuses_invalid_ids_and_types() {
    let (tmp, repo_id, db) = anchor_repo();
    for bad_id in ["", " ", "a b", "a\tb", "evidence:", "evidence:recorded:"] {
        let out = anchor_cmd(tmp.path(), &repo_id, bad_id, &[]);
        assert!(
            !out.status.success(),
            "id {bad_id:?} must be refused: {}",
            String::from_utf8_lossy(&out.stdout)
        );
        assert_eq!(
            anchor_rows(&db, &repo_id).len(),
            0,
            "invalid id {bad_id:?} must not append"
        );
    }
    for bad_type in ["", " ", "a b"] {
        let out = anchor_cmd(
            tmp.path(),
            &repo_id,
            "evidence:recorded:host3",
            &["--type", bad_type],
        );
        assert!(!out.status.success(), "type {bad_type:?} must be refused");
        assert_eq!(anchor_rows(&db, &repo_id).len(), 0);
    }
    // Non-object payloads are refused too.
    for bad_payload in ["[1,2]", "\"str\"", "not-json-or-a-file"] {
        let out = anchor_cmd(
            tmp.path(),
            &repo_id,
            "evidence:recorded:host3",
            &["--payload", bad_payload],
        );
        assert!(
            !out.status.success(),
            "payload {bad_payload:?} must be refused"
        );
        assert_eq!(anchor_rows(&db, &repo_id).len(), 0);
    }
}

#[test]
fn evidence_anchor_in_unenrolled_repo_fails_like_siblings() {
    let (tmp, repo_id, db) = anchor_repo();
    let out = anchor_cmd(
        tmp.path(),
        "repo:does-not-exist",
        "evidence:recorded:host4",
        &[],
    );
    assert_eq!(
        out.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("not enrolled"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(anchor_rows(&db, &repo_id).len(), 0);
}

/// PR #29 CodeRabbit: exit codes must not be reclassified by substrings in
/// user-supplied text echoed into diagnostics. Anchor validation failures
/// are usage errors (exit 2) by construction, whatever the id/type/path
/// contains; conflict stays exit 3 and a valid token containing such a
/// substring still succeeds.
#[test]
fn evidence_anchor_validation_errors_classify_exit2_despite_message_substrings() {
    let (tmp, repo_id, db) = anchor_repo();
    let usage_cases: Vec<(&str, Vec<&str>)> = vec![
        // (evidence_id, extra args)
        ("not found", vec![]),
        ("CHAIN_VERIFY_FAILED x", vec![]),
        ("evidence:recorded:hostx", vec!["--type", "not found"]),
        (
            "evidence:recorded:hostx",
            vec!["--type", "CHAIN_VERIFY_FAILED x"],
        ),
        (
            "evidence:recorded:hostx",
            vec!["--evidence-type", "precondition failed"],
        ),
        // Payload-file errors are classified by their real cause: usage (2),
        // even when the echoed path contains a mapped substring.
        (
            "evidence:recorded:hostx",
            vec!["--payload", "not found.json"],
        ),
        (
            "evidence:recorded:hostx",
            vec!["--payload", "CHAIN_VERIFY_FAILED x.json"],
        ),
        (
            "evidence:recorded:hostx",
            vec!["--payload", "\"not found\""],
        ),
    ];
    for (evidence_id, extra) in &usage_cases {
        let out = anchor_cmd(tmp.path(), &repo_id, evidence_id, extra);
        assert_eq!(
            out.status.code(),
            Some(2),
            "id={evidence_id:?} extra={extra:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            anchor_rows(&db, &repo_id).len(),
            0,
            "usage error for id={evidence_id:?} extra={extra:?} must not append"
        );
    }

    // A *valid* single-token id containing a mapped substring succeeds.
    let ok = anchor_cmd(tmp.path(), &repo_id, "CHAIN_VERIFY_FAILED", &[]);
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    assert_eq!(anchor_rows(&db, &repo_id).len(), 1);

    // Conflicting re-anchor of that id is still a precondition (exit 3),
    // classified by its real cause, not by message text.
    let conflict = anchor_cmd(
        tmp.path(),
        &repo_id,
        "CHAIN_VERIFY_FAILED",
        &["--payload", "{\"criterion\":\"crit:other\"}"],
    );
    assert_eq!(
        conflict.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&conflict.stderr)
    );
    assert_eq!(anchor_rows(&db, &repo_id).len(), 1);
}

#[test]
fn evidence_anchor_enables_wp33_signed_trusted_qualified_ingest() {
    let (tmp, repo_id, _db) = anchor_repo();
    let anchored = anchor_cmd(tmp.path(), &repo_id, "evidence:recorded:hostsigned", &[]);
    assert!(
        anchored.status.success(),
        "{}",
        String::from_utf8_lossy(&anchored.stderr)
    );
    let trust = wp33_trust_file(tmp.path());
    let f = tmp.path().join("signed.ndjson");
    std::fs::write(&f, wp33_line("hostsigned", 1, &refs())).unwrap();
    let ing = wp33_ingest(
        tmp.path(),
        &repo_id,
        &f,
        &["--trusted-emitters", trust.to_str().unwrap()],
    );
    assert!(
        ing.status.success(),
        "{}",
        String::from_utf8_lossy(&ing.stderr)
    );
    let out: Value = serde_json::from_slice(&ing.stdout).unwrap();
    let result = &out["ingest"]["results"].as_array().unwrap()[0];
    assert_eq!(result["status"], "accepted", "{out}");
    assert_eq!(result["signature_status"], "verified", "{out}");
    assert_eq!(result["qualified"], true, "{out}");
    assert_eq!(result["limitations"], json!([]), "{out}");
}
