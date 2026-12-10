//! WP-33 (SEA-Forge#215): the pure Ed25519 emitter verifier.
//!
//! The emitter signature is Ed25519 (`alg` fixed to `"ed25519"`; `sig` is the
//! standard-base64 64-byte signature) over the canonical bytes of the
//! interaction event with the whole top-level `emitter` removed
//! (CEP-0008 §16.5 domain, via [`crate::canon`]). References ride outside the
//! vendored CEP schema, so they are authenticated by a separate sxr-owned
//! sibling binding, `extensions["sxr.observation_references_binding"]`
//! (`{key_id, alg, sig}`, same closed shape), signed by the **same key** over
//! canonical `{"event": <ext-emitter>, "references": <raw refs>,
//! "scope": "sxr.observation_references_binding.v1"}`. The binding key_id must
//! equal the event signature key_id, and the event content is inside the
//! binding payload, so references cannot be transplanted across emitters or
//! events.
//!
//! This module is pure (no I/O): the CLI parses the operator-provisioned trust
//! file and hands the verifier the trusted-key map. Unknown/untrusted keys,
//! alg mismatches, bad signatures and canonicalisation-refused values all
//! degrade to `Ok(Unverified(..))` — the event is still ingested as an
//! unqualified observation, never rejected and never qualified. Signing exists
//! only in tests (fixed seed); production paths verify only.
//!
//! Weak-key posture (fail-closed, both halves): verification is strict
//! ([`VerifyingKey::verify_strict`], which rejects small-order `R`/`A`), and
//! trust entries with weak/small-order public keys (e.g. the identity point,
//! under which `R`=identity, `S`=0 "verifies" for any message) are rejected
//! at load. A verifier constructed directly with a weak key still refuses it
//! at check time.

use crate::canon;
use crate::ingest::{SignatureCheck, SignatureOutcome, SignatureStatus};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use ed25519_dalek::{Signature, VerifyingKey};
use serde_json::{Value, json};
use std::collections::HashMap;

/// Sibling extension key carrying the references binding
/// (`{key_id, alg, sig}`, same closed shape as `emitter.signature`).
pub const REFERENCES_BINDING_KEY: &str = "sxr.observation_references_binding";
/// Domain-separation scope inside the binding payload.
pub const BINDING_SCOPE: &str = "sxr.observation_references_binding.v1";
/// The one pinned signature algorithm (WP-33): `sig` fields naming anything
/// else are unverified.
pub const PINNED_ALG: &str = "ed25519";

/// The event with the whole top-level `emitter` removed: the exact value
/// whose canonical bytes the emitter signature covers (CEP profile reading,
/// resolving the vendored-schema text conflict in its favour).
pub fn event_without_emitter(event: &Value) -> Value {
    let mut stripped = event.clone();
    if let Some(obj) = stripped.as_object_mut() {
        obj.remove("emitter");
    }
    stripped
}

/// The binding payload an emitter signs to authenticate `references` for the
/// (already emitter-stripped) `stripped_event`.
pub fn binding_payload(stripped_event: &Value, references: &Value) -> Value {
    json!({
        "event": stripped_event,
        "references": references,
        "scope": BINDING_SCOPE,
    })
}

/// One trusted emitter key, as provisioned in the trust file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedEmitter {
    pub key_id: String,
    pub alg: String,
    /// Standard-base64 decoding target: the raw 32-byte Ed25519 public key.
    pub public_key: [u8; 32],
    /// When pinned, the key may only mint observations claiming this
    /// `source.system`; a mismatch is unverified.
    pub source_system: Option<String>,
}

impl TrustedEmitter {
    /// Validate one trust entry. `public_key_b64` must be standard base64 of
    /// exactly 32 bytes forming a valid, non-weak Ed25519 public key, and
    /// `alg` must be the pinned algorithm. Weak/small-order keys (e.g. the
    /// identity point) are rejected: under such a key a forged signature
    /// (`R`=identity, `S`=0) would verify for any message.
    pub fn new(
        key_id: &str,
        alg: &str,
        public_key_b64: &str,
        source_system: Option<&str>,
    ) -> Result<Self, String> {
        if key_id.is_empty() {
            return Err("key_id must be a non-empty string".into());
        }
        if alg != PINNED_ALG {
            return Err(format!("alg {alg:?} is not the pinned {PINNED_ALG:?}"));
        }
        let decoded = B64
            .decode(public_key_b64)
            .map_err(|e| format!("public_key is not standard base64: {e}"))?;
        let public_key: [u8; 32] = decoded
            .as_slice()
            .try_into()
            .map_err(|_| format!("public_key must decode to 32 bytes, got {}", decoded.len()))?;
        let verifying_key = VerifyingKey::from_bytes(&public_key)
            .map_err(|e| format!("public_key is not a valid Ed25519 key: {e}"))?;
        if verifying_key.is_weak() {
            return Err("public_key is a weak/small-order Ed25519 point".into());
        }
        if source_system.is_some_and(str::is_empty) {
            return Err("source_system pin must be non-empty when present".into());
        }
        Ok(Self {
            key_id: key_id.to_owned(),
            alg: alg.to_owned(),
            public_key,
            source_system: source_system.map(str::to_owned),
        })
    }
}

/// Pure verifier over a trusted-key map (`key_id` → entry). No I/O.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrustedKeyVerifier {
    emitters: HashMap<String, TrustedEmitter>,
}

impl TrustedKeyVerifier {
    /// Build from validated entries (a later duplicate key_id replaces an
    /// earlier one; the trust-file parser rejects duplicates outright).
    pub fn new(emitters: impl IntoIterator<Item = TrustedEmitter>) -> Self {
        Self {
            emitters: emitters
                .into_iter()
                .map(|e| (e.key_id.clone(), e))
                .collect(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.emitters.is_empty()
    }

    pub fn len(&self) -> usize {
        self.emitters.len()
    }

    /// Parse the operator-provisioned trust file
    /// `{"emitters": [{"key_id", "alg", "public_key", "source_system"?}]}`.
    /// Any malformation (missing/duplicate key_id, wrong alg, bad or
    /// wrong-length public key) is an `Err` the CLI surfaces as a hard
    /// pre-ingest error — configured-but-malformed trust is never silently
    /// treated as unconfigured.
    pub fn from_trusted_json(v: &Value) -> Result<Self, String> {
        let entries = v
            .get("emitters")
            .and_then(Value::as_array)
            .ok_or("trust file must be an object with an \"emitters\" array")?;
        let mut emitters: HashMap<String, TrustedEmitter> = HashMap::new();
        for (i, entry) in entries.iter().enumerate() {
            let field = |name: &str| -> Result<&str, String> {
                entry
                    .get(name)
                    .and_then(Value::as_str)
                    .ok_or_else(|| format!("emitters[{i}].{name} must be a string"))
            };
            let source_system = match entry.get("source_system") {
                None | Some(Value::Null) => None,
                Some(Value::String(s)) => Some(s.as_str()),
                Some(_) => {
                    return Err(format!("emitters[{i}].source_system must be a string"));
                }
            };
            let trusted = TrustedEmitter::new(
                field("key_id")?,
                field("alg")?,
                field("public_key")?,
                source_system,
            )
            .map_err(|e| format!("emitters[{i}]: {e}"))?;
            if emitters.insert(trusted.key_id.clone(), trusted).is_some() {
                return Err(format!("emitters[{i}]: duplicate key_id"));
            }
        }
        Ok(Self { emitters })
    }
}

fn verify_b64(key: &VerifyingKey, sig_b64: &str, message: &[u8]) -> bool {
    let Ok(decoded) = B64.decode(sig_b64) else {
        return false;
    };
    let Ok(sig_bytes) = <[u8; 64]>::try_from(decoded.as_slice()) else {
        return false;
    };
    // Strict verification: rejects small-order R/A and non-canonical inputs
    // that the plain equation check would accept (e.g. R=identity, S=0 under
    // a weak key verifies for any message non-strictly).
    key.verify_strict(message, &Signature::from_bytes(&sig_bytes))
        .is_ok()
}

fn unverified(reason: String) -> SignatureOutcome {
    SignatureOutcome {
        status: SignatureStatus::Unverified(reason),
        references_authenticated: false,
    }
}

impl SignatureCheck for TrustedKeyVerifier {
    /// Never errs: every crypto/config-of-the-event failure is
    /// `Ok(Unverified(..))` with unauthenticated references. The event is
    /// ingested and recorded with its limitations; it is never qualified.
    fn check(
        &self,
        event: &Value,
        references: Option<&Value>,
        binding: Option<&Value>,
    ) -> Result<SignatureOutcome, String> {
        let sig = &event["emitter"]["signature"];
        if !sig.is_object() {
            return Ok(SignatureOutcome {
                status: SignatureStatus::Unsigned,
                references_authenticated: false,
            });
        }
        let (Some(key_id), Some(alg), Some(sig_b64)) = (
            sig["key_id"].as_str(),
            sig["alg"].as_str(),
            sig["sig"].as_str(),
        ) else {
            return Ok(unverified("malformed emitter.signature".into()));
        };
        if alg != PINNED_ALG {
            return Ok(unverified(format!("unsupported alg {alg:?}")));
        }
        let Some(trusted) = self.emitters.get(key_id) else {
            return Ok(unverified(format!("untrusted key_id {key_id:?}")));
        };
        if trusted.alg != alg {
            return Ok(unverified(format!(
                "alg mismatch for key_id {key_id:?}: trust entry pins {:?}",
                trusted.alg
            )));
        }
        if let Some(pin) = &trusted.source_system
            && event["source"]["system"].as_str() != Some(pin.as_str())
        {
            return Ok(unverified(format!(
                "source_system pin mismatch for key_id {key_id:?}"
            )));
        }
        let Ok(verifying_key) = VerifyingKey::from_bytes(&trusted.public_key) else {
            return Ok(unverified(format!("invalid public key for {key_id:?}")));
        };
        // Defense in depth for verifiers constructed without load-time
        // validation (public fields): a weak key can never establish standing.
        if verifying_key.is_weak() {
            return Ok(unverified(format!("weak public key for {key_id:?}")));
        }
        let stripped = event_without_emitter(event);
        let Ok(event_bytes) = canon::canonical(&stripped) else {
            return Ok(unverified("event is outside the canonical domain".into()));
        };
        if !verify_b64(&verifying_key, sig_b64, event_bytes.as_bytes()) {
            return Ok(unverified("event signature does not verify".into()));
        }
        // The event verified. References are authenticated only by a binding
        // from the SAME key over the raw references value.
        let references_authenticated = match (references, binding) {
            (Some(refs), Some(b)) => {
                let fields = (b["key_id"].as_str(), b["alg"].as_str(), b["sig"].as_str());
                match fields {
                    (Some(bkey), Some(balg), Some(bsig))
                        if bkey == key_id && balg == PINNED_ALG =>
                    {
                        canon::canonical(&binding_payload(&stripped, refs))
                            .is_ok_and(|m| verify_b64(&verifying_key, bsig, m.as_bytes()))
                    }
                    _ => false,
                }
            }
            _ => false,
        };
        Ok(SignatureOutcome {
            status: SignatureStatus::Verified,
            references_authenticated,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binding_payload_carries_the_v1_scope_and_both_values() {
        let p = binding_payload(&json!({"a": 1}), &json!({"run": "run:1"}));
        assert_eq!(p["scope"], json!(BINDING_SCOPE));
        assert_eq!(p["event"], json!({"a": 1}));
        assert_eq!(p["references"], json!({"run": "run:1"}));
    }

    #[test]
    fn event_without_emitter_removes_only_the_top_level_emitter() {
        let e = json!({"emitter": {"signature": {}}, "inner": {"emitter": 1}});
        assert_eq!(event_without_emitter(&e), json!({"inner": {"emitter": 1}}));
        // A non-object event passes through untouched.
        assert_eq!(event_without_emitter(&json!("x")), json!("x"));
    }
}
