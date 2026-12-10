//! WP-33 (SEA-Forge#215): authenticated observation references.
//!
//! The emitter signature is Ed25519 (`alg == "ed25519"`, standard-base64
//! 64-byte signature) over the canonical bytes of the interaction event with
//! the whole top-level `emitter` removed. References are authenticated by a
//! separate sxr-owned sibling binding
//! `extensions["sxr.observation_references_binding"] = {key_id, alg, sig}`
//! signed by the SAME key over canonical
//! `{"event": <ext-emitter>, "references": <raw refs>,
//!   "scope": "sxr.observation_references_binding.v1"}`.
//!
//! Golden vectors below pin the canonical bytes and signatures byte-exactly
//! (fixed test seed, RFC 8032 deterministic Ed25519) so the future TS
//! producer lane can match them.

use base64::{Engine, engine::general_purpose::STANDARD as B64};
use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};
use sxr_core::LedgerRow;
use sxr_ledger::ledger::{Ledger, LedgerConfig, PendingEntry};
use sxr_observed::canon;
use sxr_observed::ingest::{
    EXTENSION_KEY, EventValidator, EvidenceIndex, SignatureCheck, SignatureStatus, classify,
};
use sxr_observed::qualification::{REFERENCES_KEY, qualify};
use sxr_observed::trusted::{
    BINDING_SCOPE, PINNED_ALG, REFERENCES_BINDING_KEY, TrustedEmitter, TrustedKeyVerifier,
    binding_payload, event_without_emitter,
};

const WORLD: &str =
    "world:sop@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const EPISODE: &str =
    "episode:case1:step1:1@sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const KEY_A: &str = "concept:6ba7b810-9dad-51d1-80b4-00c04fd430c8";
const KEY_ID: &str = "wl:wp33-test/1";
const OTHER_KEY_ID: &str = "wl:wp33-other/1";

/// Fixed test seed (bytes 0x01..=0x20). Test-only key: signing happens in
/// tests only, never in production paths.
const SEED: [u8; 32] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32,
];
const OTHER_SEED: [u8; 32] = [42; 32];

// ---- golden vectors (computed independently, RFC 8032) ----

const GOLDEN_PUBLIC_KEY_B64: &str = "ebVWLo/mVPlAeLES6KmLp5AfhTrmlb7X4OORC60ElmQ=";
const GOLDEN_PUBLIC_KEY_HEX: &str =
    "79b5562e8fe654f94078b112e8a98ba7901f853ae695bed7e0e3910bad049664";
const GOLDEN_EVENT_CANONICAL: &str = "{\"actor\":{\"principal\":\"p1\",\"role\":\"clerk\"},\"authority\":{\"decision_id\":\"not_required\"},\"context\":{\"case_id\":\"case1\",\"episode_ref\":\"episode:case1:step1:1@sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\",\"plan_item_id\":\"step1\"},\"correlation\":{\"case_id\":\"case1\"},\"declaration_key\":\"concept:6ba7b810-9dad-51d1-80b4-00c04fd430c8\",\"executor_provenance\":\"program\",\"expectation_refs\":[\"question:q1\"],\"kind\":\"evaluated\",\"operation\":\"approve\",\"outcome\":{\"status\":\"succeeded\"},\"resource\":\"invoice-1\",\"semantic_ref\":\"sop::Step\",\"source\":{\"record_id\":\"r1\",\"recorded_at\":\"2026-11-14T10:00:00Z\",\"sequence\":1,\"system\":\"sea-forge\"},\"world_ref\":\"world:sop@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"}";
const GOLDEN_EVENT_SIG_B64: &str =
    "+Q3VkJWpKXlakkXCPd+BguHKtPgniyzdQy9Iy4c/B1Eb9FZ1mGkP/2KblN029GjnSEu2dGy0CqASlHTVkKlQBQ==";
const GOLDEN_EVENT_SIG_HEX: &str = "f90dd59095a929795a9245c23ddf8182e1cab4f8278b2cdd432f48cb873f07511bf4567598690fff629b94dd36f468e7484bb6746cb40aa0129474d590a95005";
const GOLDEN_BINDING_CANONICAL: &str = "{\"event\":{\"actor\":{\"principal\":\"p1\",\"role\":\"clerk\"},\"authority\":{\"decision_id\":\"not_required\"},\"context\":{\"case_id\":\"case1\",\"episode_ref\":\"episode:case1:step1:1@sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\",\"plan_item_id\":\"step1\"},\"correlation\":{\"case_id\":\"case1\"},\"declaration_key\":\"concept:6ba7b810-9dad-51d1-80b4-00c04fd430c8\",\"executor_provenance\":\"program\",\"expectation_refs\":[\"question:q1\"],\"kind\":\"evaluated\",\"operation\":\"approve\",\"outcome\":{\"status\":\"succeeded\"},\"resource\":\"invoice-1\",\"semantic_ref\":\"sop::Step\",\"source\":{\"record_id\":\"r1\",\"recorded_at\":\"2026-11-14T10:00:00Z\",\"sequence\":1,\"system\":\"sea-forge\"},\"world_ref\":\"world:sop@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"},\"references\":{\"attempt\":\"attempt:op-2\",\"criterion\":\"crit:config-parses\",\"expectation\":\"question:q1\",\"instrument\":\"instrument:json-check\",\"invocation\":\"inv:op-2\",\"run\":\"run:42\",\"showing\":\"showing:op-2\"},\"scope\":\"sxr.observation_references_binding.v1\"}";
const GOLDEN_BINDING_SIG_B64: &str =
    "Yy5OQpucWnQviCBr6s3HOcYD6umyz3hSppVpZCRgxO5X4J1byISfZcGxVLcvW9JAwQWxuTjOsSeWgaRq56zLDw==";
const GOLDEN_BINDING_SIG_HEX: &str = "632e4e429b9c5a742f88206beacdc739c603eae9b2cf7852a69569642460c4ee57e09d5bc8849f65c1b154b72f5bd240c105b1b938ceb1279681a46ae7accb0f";

fn event(record_id: &str, seq: u64) -> Value {
    json!({
        "world_ref": WORLD, "semantic_ref": "sop::Step", "declaration_key": KEY_A,
        "actor": {"principal": "p1", "role": "clerk"},
        "operation": "approve", "resource": "invoice-1",
        "context": {"case_id": "case1", "plan_item_id": "step1", "episode_ref": EPISODE},
        "correlation": {"case_id": "case1"},
        "authority": {"decision_id": "not_required"},
        "outcome": {"status": "succeeded"},
        "source": {"system": "sea-forge", "record_id": record_id, "sequence": seq,
                   "recorded_at": "2026-11-14T10:00:00Z"},
        "executor_provenance": "program", "kind": "evaluated", "expectation_refs": ["question:q1"]
    })
}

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

fn hex_of(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn signer(seed: [u8; 32]) -> SigningKey {
    SigningKey::from_bytes(&seed)
}

fn sign_b64(seed: [u8; 32], canonical_bytes: &str) -> String {
    B64.encode(signer(seed).sign(canonical_bytes.as_bytes()).to_bytes())
}

fn public_key_b64(seed: [u8; 32]) -> String {
    B64.encode(signer(seed).verifying_key().to_bytes())
}

/// The unsigned event plus `emitter.signature` from the golden key.
fn signed_event() -> Value {
    let ext = event("r1", 1);
    let sig = sign_b64(SEED, &canon::canonical(&ext).unwrap());
    let mut ext = ext;
    ext["emitter"] = json!({"signature": {"key_id": KEY_ID, "alg": PINNED_ALG, "sig": sig}});
    ext
}

/// A binding over `ext` (emitter still present or not: the payload uses the
/// emitter-stripped event) and `refs`, signed by `seed` under `key_id`.
fn binding(ext: &Value, refs: &Value, seed: [u8; 32], key_id: &str) -> Value {
    let payload = binding_payload(&event_without_emitter(ext), refs);
    let sig = sign_b64(seed, &canon::canonical(&payload).unwrap());
    json!({"key_id": key_id, "alg": PINNED_ALG, "sig": sig})
}

fn envelope(ext: &Value, refs: Option<&Value>, binding: Option<&Value>) -> Value {
    let mut extensions = json!({EXTENSION_KEY: ext});
    if let Some(r) = refs {
        extensions[REFERENCES_KEY] = r.clone();
    }
    if let Some(b) = binding {
        extensions[REFERENCES_BINDING_KEY] = b.clone();
    }
    json!({"envelope_kind": "execution_trace", "extensions": extensions})
}

fn trust_json() -> Value {
    json!({"emitters": [{
        "key_id": KEY_ID, "alg": PINNED_ALG,
        "public_key": public_key_b64(SEED), "source_system": "sea-forge"
    }]})
}

fn verifier() -> TrustedKeyVerifier {
    TrustedKeyVerifier::from_trusted_json(&trust_json()).unwrap()
}

struct Fixture {
    dir: tempfile::TempDir,
    n: u32,
}

impl Fixture {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
            n: 0,
        }
    }
    fn path(&self) -> std::path::PathBuf {
        self.dir.path().join("ledger.db")
    }
    fn append(&mut self, kind: &str, payload: String) {
        let mut l = Ledger::open(&self.path(), "led1", LedgerConfig::default()).unwrap();
        self.n += 1;
        l.append(&PendingEntry {
            record_kind: kind.into(),
            idempotency_key: Some(format!("k{}", self.n)),
            subject_refs: vec![],
            payload,
            entry_ulid: None,
            committed_at: Some(format!("2026-11-14T10:00:{:02}Z", self.n)),
        })
        .unwrap();
    }
    fn rows(&self) -> Vec<LedgerRow> {
        let c = rusqlite::Connection::open(self.path()).unwrap();
        let mut stmt = c
            .prepare(
                "SELECT ledger_id, append_ordinal, entry_ulid, record_kind, record_version,
                        idempotency_key, subject_refs, canonicalization, hash_algorithm,
                        payload, payload_hash, previous_entry_hash, entry_hash,
                        committed_at, writer_identity_ref FROM ledger ORDER BY append_ordinal",
            )
            .unwrap();
        stmt.query_map([], |r| {
            Ok(LedgerRow {
                ledger_id: r.get(0)?,
                append_ordinal: r.get::<_, i64>(1)? as u64,
                entry_ulid: r.get(2)?,
                record_kind: r.get(3)?,
                record_version: r.get(4)?,
                idempotency_key: r.get(5)?,
                subject_refs: serde_json::from_str(&r.get::<_, String>(6)?).unwrap(),
                canonicalization: r.get(7)?,
                hash_algorithm: r.get(8)?,
                payload: r.get(9)?,
                payload_hash: r.get(10)?,
                previous_entry_hash: r.get(11)?,
                entry_hash: r.get(12)?,
                committed_at: r.get(13)?,
                writer_identity_ref: r.get(14)?,
            })
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
    }
    fn index_with_r1(&mut self) -> EvidenceIndex {
        self.append(
            "evidence.recorded",
            json!({"evidence": [{"evidence_id": "evidence:recorded:r1"}]}).to_string(),
        );
        EvidenceIndex::from_rows(&self.rows())
    }
}

fn classify_signed(env: &Value, v: &TrustedKeyVerifier) -> sxr_observed::ingest::Accepted {
    let mut f = Fixture::new();
    let idx = f.index_with_r1();
    classify(&EventValidator::new(), env, &idx, v).unwrap()
}

#[test]
fn golden_vectors_match_the_pinned_literals() {
    let ext = event("r1", 1);
    // The whole top-level `emitter` is removed for the signed bytes.
    let signed = signed_event();
    assert_eq!(event_without_emitter(&signed), ext);
    assert_eq!(
        canon::canonical(&event_without_emitter(&signed)).unwrap(),
        GOLDEN_EVENT_CANONICAL
    );
    assert_eq!(
        signed["emitter"]["signature"]["sig"].as_str().unwrap(),
        GOLDEN_EVENT_SIG_B64
    );
    assert_eq!(
        hex_of(&B64.decode(GOLDEN_EVENT_SIG_B64).unwrap()),
        GOLDEN_EVENT_SIG_HEX
    );
    // Binding payload and signature.
    let payload = binding_payload(&ext, &refs());
    assert_eq!(payload["scope"], json!(BINDING_SCOPE));
    assert_eq!(
        canon::canonical(&payload).unwrap(),
        GOLDEN_BINDING_CANONICAL
    );
    let b = binding(&ext, &refs(), SEED, KEY_ID);
    assert_eq!(b["sig"].as_str().unwrap(), GOLDEN_BINDING_SIG_B64);
    assert_eq!(
        hex_of(&B64.decode(GOLDEN_BINDING_SIG_B64).unwrap()),
        GOLDEN_BINDING_SIG_HEX
    );
    // The fixed-seed public key.
    assert_eq!(public_key_b64(SEED), GOLDEN_PUBLIC_KEY_B64);
    assert_eq!(
        hex_of(&signer(SEED).verifying_key().to_bytes()),
        GOLDEN_PUBLIC_KEY_HEX
    );
}

#[test]
fn signed_trusted_with_binding_is_verified_authenticated_and_qualified() {
    let ext = signed_event();
    let r = refs();
    let b = binding(&ext, &r, SEED, KEY_ID);
    let acc = classify_signed(&envelope(&ext, Some(&r), Some(&b)), &verifier());
    assert_eq!(acc.signature, SignatureStatus::Verified);
    assert!(acc.references_authenticated);
    let q = qualify(
        Some(&r),
        &acc.event,
        &acc.signature,
        acc.references_authenticated,
    );
    assert!(q.qualified, "{q:?}");
    assert_eq!(q.producer_standing, "verified");
    assert!(q.limitations.is_empty(), "{q:?}");
}

#[test]
fn tampered_references_stay_verified_but_unauthenticated() {
    let ext = signed_event();
    let b = binding(&ext, &refs(), SEED, KEY_ID);
    let mut tampered = refs();
    tampered["criterion"] = json!("crit:other");
    let acc = classify_signed(&envelope(&ext, Some(&tampered), Some(&b)), &verifier());
    assert_eq!(acc.signature, SignatureStatus::Verified);
    assert!(!acc.references_authenticated);
    let q = qualify(
        Some(&tampered),
        &acc.event,
        &acc.signature,
        acc.references_authenticated,
    );
    assert!(!q.qualified, "{q:?}");
    assert_eq!(q.producer_standing, "verified");
    assert_eq!(q.limitations, vec!["unverified_references".to_string()]);
}

#[test]
fn tampered_event_field_is_unverified_and_event_still_ingested() {
    let mut ext = signed_event();
    let r = refs();
    let b = binding(&ext, &r, SEED, KEY_ID);
    ext["outcome"] = json!({"status": "failed"});
    let acc = classify_signed(&envelope(&ext, Some(&r), Some(&b)), &verifier());
    assert_eq!(acc.signature.as_str(), "unverified");
    assert!(!acc.references_authenticated);
}

#[test]
fn untrusted_unknown_key_is_accepted_unverified_never_rejected() {
    let ext = signed_event();
    let r = refs();
    let b = binding(&ext, &r, SEED, KEY_ID);
    let empty = TrustedKeyVerifier::from_trusted_json(&json!({"emitters": []})).unwrap();
    let acc = classify_signed(&envelope(&ext, Some(&r), Some(&b)), &empty);
    assert_eq!(acc.signature.as_str(), "unverified");
    assert!(!acc.references_authenticated);
    let q = qualify(
        Some(&r),
        &acc.event,
        &acc.signature,
        acc.references_authenticated,
    );
    assert!(!q.qualified);
    assert!(
        q.limitations.contains(&"unverified_source_identity".into()),
        "{q:?}"
    );
    assert!(
        q.limitations.contains(&"unverified_references".into()),
        "{q:?}"
    );
}

#[test]
fn binding_signed_by_a_different_trusted_key_does_not_authenticate() {
    let ext = signed_event();
    let r = refs();
    // Both keys trusted; the binding is by the OTHER key.
    let mut tj = trust_json();
    tj["emitters"]
        .as_array_mut()
        .unwrap()
        .push(json!({"key_id": OTHER_KEY_ID, "alg": PINNED_ALG,
                     "public_key": public_key_b64(OTHER_SEED)}));
    let v = TrustedKeyVerifier::from_trusted_json(&tj).unwrap();
    let b = binding(&ext, &r, OTHER_SEED, OTHER_KEY_ID);
    let acc = classify_signed(&envelope(&ext, Some(&r), Some(&b)), &v);
    assert_eq!(acc.signature, SignatureStatus::Verified);
    assert!(!acc.references_authenticated);
    // Same key, but the binding key_id differs from the event key_id.
    let b2 = binding(&ext, &r, SEED, OTHER_KEY_ID);
    let acc2 = classify_signed(&envelope(&ext, Some(&r), Some(&b2)), &v);
    assert_eq!(acc2.signature, SignatureStatus::Verified);
    assert!(!acc2.references_authenticated);
}

#[test]
fn binding_absent_does_not_authenticate_references() {
    let ext = signed_event();
    let r = refs();
    let acc = classify_signed(&envelope(&ext, Some(&r), None), &verifier());
    assert_eq!(acc.signature, SignatureStatus::Verified);
    assert!(!acc.references_authenticated);
}

#[test]
fn source_system_pin_mismatch_is_unverified() {
    let ext = signed_event();
    let r = refs();
    let b = binding(&ext, &r, SEED, KEY_ID);
    let mut tj = trust_json();
    tj["emitters"][0]["source_system"] = json!("someone-else");
    let v = TrustedKeyVerifier::from_trusted_json(&tj).unwrap();
    let acc = classify_signed(&envelope(&ext, Some(&r), Some(&b)), &v);
    assert_eq!(acc.signature.as_str(), "unverified");
    assert!(!acc.references_authenticated);
}

#[test]
fn wrong_alg_is_unverified_on_the_event_and_rejected_in_the_trust_file() {
    let mut ext = signed_event();
    ext["emitter"]["signature"]["alg"] = json!("eddsa");
    let r = refs();
    let b = binding(&ext, &r, SEED, KEY_ID);
    let acc = classify_signed(&envelope(&ext, Some(&r), Some(&b)), &verifier());
    assert_eq!(acc.signature.as_str(), "unverified");
    assert!(!acc.references_authenticated);

    let mut tj = trust_json();
    tj["emitters"][0]["alg"] = json!("eddsa");
    assert!(TrustedKeyVerifier::from_trusted_json(&tj).is_err());
}

#[test]
fn unsigned_event_with_a_valid_binding_never_authenticates() {
    let ext = event("r1", 1); // no emitter at all
    let r = refs();
    let b = binding(&ext, &r, SEED, KEY_ID);
    let acc = classify_signed(&envelope(&ext, Some(&r), Some(&b)), &verifier());
    assert_eq!(acc.signature, SignatureStatus::Unsigned);
    assert!(!acc.references_authenticated);
}

#[test]
fn canonicalisation_refused_references_are_unverified_never_rejected() {
    let ext = signed_event();
    let mut r = refs();
    r["run"] = json!(1.5); // outside the I-JSON domain: canonicalisation refused
    // Direct hook call: the binding over a refused value cannot verify, and
    // the hook never returns Err.
    let outcome = verifier()
        .check(
            &ext,
            Some(&r),
            Some(&json!({"key_id": KEY_ID, "alg": PINNED_ALG, "sig": "AAAA"})),
        )
        .unwrap();
    assert_eq!(outcome.status, SignatureStatus::Verified);
    assert!(!outcome.references_authenticated);
}

/// The identity-point encoding: a weak (small-order) Ed25519 public key.
const IDENTITY_POINT_KEY: [u8; 32] = {
    let mut k = [0u8; 32];
    k[0] = 1;
    k
};

#[test]
fn weak_public_keys_are_rejected_at_trust_load() {
    // Identity point: with R=identity and S=0 a signature "verifies" for any
    // message under non-strict verification, so this key must never load.
    let identity_b64 = B64.encode(IDENTITY_POINT_KEY);
    assert!(
        TrustedEmitter::new(KEY_ID, PINNED_ALG, &identity_b64, None).is_err(),
        "identity-point key must be rejected"
    );
    let tj = json!({"emitters": [{"key_id": KEY_ID, "alg": PINNED_ALG,
                                   "public_key": identity_b64}]});
    assert!(
        TrustedKeyVerifier::from_trusted_json(&tj).is_err(),
        "identity-point trust entry must be rejected: {tj}"
    );
    // The all-zero encoding is another small-order point.
    let zero_b64 = B64.encode([0u8; 32]);
    assert!(
        TrustedEmitter::new(KEY_ID, PINNED_ALG, &zero_b64, None).is_err(),
        "all-zero (small-order) key must be rejected"
    );
}

#[test]
fn forged_signature_under_a_weak_key_does_not_verify_even_when_constructed_directly() {
    // Bypass load-time validation by constructing the entry directly (public
    // fields): strict verification must still refuse the forgery.
    let weak = TrustedKeyVerifier::new([TrustedEmitter {
        key_id: KEY_ID.to_owned(),
        alg: PINNED_ALG.to_owned(),
        public_key: IDENTITY_POINT_KEY,
        source_system: None,
    }]);
    // Forged signature: R = identity encoding, S = 0. Under the identity
    // public key this satisfies the equation for ANY message.
    let mut forged = [0u8; 64];
    forged[0] = 1;
    let forged_b64 = B64.encode(forged);
    let mut ext = event("r1", 1);
    ext["emitter"] = json!({"signature": {"key_id": KEY_ID, "alg": PINNED_ALG, "sig": forged_b64}});
    let r = refs();
    let b = json!({"key_id": KEY_ID, "alg": PINNED_ALG, "sig": forged_b64});
    let acc = classify_signed(&envelope(&ext, Some(&r), Some(&b)), &weak);
    assert_eq!(
        acc.signature.as_str(),
        "unverified",
        "forgery must not verify"
    );
    assert!(!acc.references_authenticated);
}

#[test]
fn malformed_trust_entries_are_rejected_by_the_parser() {
    for bad in [
        json!({"emitters": [{"key_id": KEY_ID, "alg": PINNED_ALG, "public_key": "not base64!!"}]}),
        json!({"emitters": [{"key_id": KEY_ID, "alg": PINNED_ALG, "public_key": B64.encode([1u8; 31])}]}),
        json!({"emitters": [{"alg": PINNED_ALG, "public_key": public_key_b64(SEED)}]}),
        json!({"emitters": [{"key_id": KEY_ID, "public_key": public_key_b64(SEED)}]}),
        json!({"emitters": "nope"}),
        json!({}),
        json!({"emitters": [
            {"key_id": KEY_ID, "alg": PINNED_ALG, "public_key": public_key_b64(SEED)},
            {"key_id": KEY_ID, "alg": PINNED_ALG, "public_key": public_key_b64(OTHER_SEED)}
        ]}),
    ] {
        assert!(
            TrustedKeyVerifier::from_trusted_json(&bad).is_err(),
            "must reject: {bad}"
        );
    }
}
