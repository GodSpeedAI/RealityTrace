//! Golden tests that pin the exact timestamp bytes RealityTrace writes into
//! envelopes and the exact inputs it accepts, recorded from the `chrono`
//! implementation (RUSTSEC-2026-0543 migration). They must keep passing,
//! unedited, on any replacement. They drive the real binary, so they do not
//! name the underlying time library.
//!
//! Corpus: `sxr-core/tests/fixtures/timestamp_golden/` (recorded from chrono
//! 0.4.45). Leap-second inputs (`:60`) are excluded from byte checks; that edge
//! has its own documented-divergence test in `sxr-core`.
#![cfg(unix)]

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn corpus(name: &str) -> Vec<Value> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../sxr-core/tests/fixtures/timestamp_golden")
        .join(format!("{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

struct Home {
    _root: tempfile::TempDir,
    root: PathBuf,
    repo: PathBuf,
    df: PathBuf,
}

impl Home {
    fn new() -> Self {
        let td = tempfile::tempdir().unwrap();
        let root = td.path().to_path_buf();
        std::fs::create_dir_all(root.join("data")).unwrap();
        std::fs::create_dir_all(root.join("state")).unwrap();
        let repo = root.join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        std::fs::write(repo.join("README"), "fixture\n").unwrap();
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
                    .current_dir(&repo)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        let df = root.join("df.sh");
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../sxr-df/tests/fixtures/env-valid-basic.json");
        std::fs::write(
            &df,
            format!(
                "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo \"domainforge {}\"; exit 0; fi\ncat \"{}\"\nexit 0\n",
                sxr_df::PINNED_DOMAINFORGE_VERSION,
                fixture.canonicalize().unwrap().display()
            ),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&df, std::fs::Permissions::from_mode(0o755)).unwrap();
        Home {
            _root: td,
            root,
            repo,
            df,
        }
    }

    fn run(&self, args: &[&str], clock: Option<&str>) -> Output {
        let mut c = Command::new(env!("CARGO_BIN_EXE_realitytrace"));
        c.args(args)
            .env("XDG_DATA_HOME", self.root.join("data"))
            .env("XDG_STATE_HOME", self.root.join("state"))
            .env("REALITYTRACE_DOMAINFORGE_BIN", &self.df)
            .env("SXR_DOMAINFORGE_BIN", &self.df)
            .env_remove("SXR_DAEMON_SOCKET")
            .env_remove("SXR_TEST_FIXED_CLOCK");
        if let Some(clock) = clock {
            c.env("SXR_TEST_FIXED_CLOCK", clock);
        }
        c.output().unwrap()
    }

    fn enroll(&self, clock: Option<&str>) -> Output {
        self.run(&["repo", "enroll", self.repo.to_str().unwrap()], clock)
    }

    fn export(&self, repo_id: &str) -> Vec<Value> {
        let out = self.run(&["ledger", "export", "--repo", repo_id], None);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }
}

/// chrono `Micros` + `Z` from chrono's AutoSi UTC text: the fraction is
/// truncated (never rounded) or zero-padded to exactly six digits.
fn micros_of(autosi_z: &str) -> String {
    let body = autosi_z.strip_suffix('Z').unwrap();
    let (head, frac) = match body.split_once('.') {
        Some((h, f)) => (h, f),
        None => (body, ""),
    };
    let mut f = frac.to_string();
    f.truncate(6);
    while f.len() < 6 {
        f.push('0');
    }
    format!("{head}.{f}Z")
}

fn is_leap(text: &str) -> bool {
    text.contains(":60")
}

fn assert_micros_z_shape(text: &str) {
    let b = text.as_bytes();
    assert!(
        text.len() == 27 && b[26] == b'Z' && b[19] == b'.',
        "not Micros+Z: {text}"
    );
    assert!(text[20..26].bytes().all(|c| c.is_ascii_digit()), "{text}");
    assert_eq!(
        (b[4], b[7], b[10], b[13], b[16]),
        (b'-', b'-', b'T', b':', b':'),
        "{text}"
    );
}

#[test]
fn fixed_clock_envelope_created_at_is_micros_z_for_accepted_inputs() {
    let mut checked = 0;
    // every fractional-second shape and offset kind, sampled from the corpus
    let accepted: Vec<Value> = corpus("parse_corpus")
        .into_iter()
        .filter(|e| {
            e["strict"]
                .get("ok")
                .is_some_and(|ok| !is_leap(ok["utc"].as_str().unwrap()))
        })
        .collect();
    assert!(accepted.len() > 100);
    for e in accepted.iter().step_by(4) {
        let input = e["input"].as_str().unwrap();
        let utc = e["strict"]["ok"]["utc"].as_str().unwrap();
        // Enrolling again returns the first record, so each clock gets its own home.
        let home = Home::new();
        let out = home.enroll(Some(input));
        assert!(
            out.status.success(),
            "{input:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let repo_id = serde_json::from_slice::<Value>(&out.stdout).unwrap()["repo_id"]
            .as_str()
            .unwrap()
            .to_string();
        let rows = home.export(&repo_id);
        assert_eq!(
            rows[0]["payload"]["created_at"].as_str().unwrap(),
            micros_of(utc),
            "created_at for {input:?}"
        );
        checked += 1;
    }
    assert!(checked >= 25, "checked {checked}");
}

#[test]
fn fixed_clock_with_unrecognised_text_aborts_with_the_fixture_message() {
    let home = Home::new();
    let rejected: Vec<Value> = corpus("parse_corpus")
        .into_iter()
        .filter(|e| e["strict"].get("err").is_some())
        .collect();
    let mut checked = 0;
    for e in rejected.iter().step_by(60) {
        let input = e["input"].as_str().unwrap();
        if input.is_empty() {
            continue; // an empty value means "no fixed clock"
        }
        let out = home.enroll(Some(input));
        assert!(!out.status.success(), "{input:?} must abort");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains("SXR_TEST_FIXED_CLOCK RFC 3339 (fixture setup)"),
            "{input:?}: {err}"
        );
        checked += 1;
    }
    assert!(checked >= 20, "checked {checked}");
}

#[test]
fn until_selector_accepts_exactly_what_strict_rfc3339_accepts() {
    let home = Home::new();
    let out = home.enroll(None);
    let repo_id = serde_json::from_slice::<Value>(&out.stdout).unwrap()["repo_id"]
        .as_str()
        .unwrap()
        .to_string();
    let derive = |until: &str| -> String {
        let out = home.run(
            &[
                "observed",
                "derive",
                "--repo",
                &repo_id,
                "--world",
                "w",
                "--scope",
                "case:c",
                "--episode",
                "e",
                "--kind",
                "evaluated",
                "--until",
                until,
            ],
            None,
        );
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    let (mut ok, mut bad) = (0, 0);
    for (i, e) in corpus("parse_corpus").iter().enumerate() {
        let input = e["input"].as_str().unwrap();
        if input.is_empty() || input.starts_with('-') || input.chars().all(|c| c.is_ascii_digit()) {
            continue; // option-like or an append ordinal: not a timestamp selector
        }
        if e["strict"].get("ok").is_some() {
            if i % 3 == 0 {
                assert!(
                    !derive(input).contains("is not an RFC 3339 timestamp"),
                    "{input:?} must be accepted as a timestamp"
                );
                ok += 1;
            }
        } else if i % 25 == 0 && input.contains(['-', ':']) {
            assert!(
                derive(input).contains(&format!(
                    "BAD_SELECTOR: --until {input:?} is not an RFC 3339 timestamp"
                )),
                "{input:?} must be rejected"
            );
            bad += 1;
        }
    }
    assert!(ok >= 30 && bad >= 20, "ok={ok} bad={bad}");
}

#[test]
fn wall_clock_timestamps_are_micros_z() {
    let home = Home::new();
    let out = home.enroll(None);
    let enrolled: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_micros_z_shape(
        enrolled["identity_evidence"]["first_seen_at"]
            .as_str()
            .unwrap(),
    );
    let rows = home.export(enrolled["repo_id"].as_str().unwrap());
    assert_micros_z_shape(rows[0]["payload"]["created_at"].as_str().unwrap());
    // committed_at is not exported; read it from the ledger itself
    let repo_id = enrolled["repo_id"].as_str().unwrap();
    let db = home
        .root
        .join("data/sxr/repos")
        .join(repo_id)
        .join("ledger.db");
    let ledger =
        sxr_ledger::ledger::Ledger::open(&db, repo_id, sxr_ledger::ledger::LedgerConfig::default())
            .unwrap();
    assert_micros_z_shape(&ledger.read_all().unwrap()[0].committed_at);
}

#[test]
fn micros_z_is_truncated_not_rounded() {
    let home = Home::new();
    let out = home.enroll(Some("2026-01-02T03:04:05.9999999Z"));
    let id = serde_json::from_slice::<Value>(&out.stdout).unwrap()["repo_id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        home.export(&id)[0]["payload"]["created_at"],
        "2026-01-02T03:04:05.999999Z"
    );
}
