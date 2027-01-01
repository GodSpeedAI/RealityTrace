//! Qualification of an observation (convergent governed execution #213).
//!
//! A measurement is only usable as evidence when the observation carries the
//! immutable references it is bound to, and when the identity of its producer
//! was established at the authenticated observation boundary rather than merely
//! claimed. This module is the pure half: it reads the references an emitter
//! supplied and returns the qualification and limitation facts that the CLI
//! records on the `observation.recorded` row (read back through the existing
//! `ledger export` / `observed derive` read path).
//!
//! Design (`Qualify the observation`): bind each observation to the admitted
//! operation, run or attempt, the approved criterion, the instrument identity
//! and the measured material. Keep the *claimed* source name separate from the
//! identity established at the boundary. A missing or unverifiable reference,
//! or a merely-claimed source identity, leaves the observation UNQUALIFIED with
//! its limitation recorded — never silently repaired. RealityTrace issues no
//! verdict: qualification here is a fact about the observation, not a claim
//! that a criterion is satisfied.
//!
//! The references are supplied by the emitter as a sibling extension on the
//! ingest envelope (`extensions["sxr.observation_references"]`). They are not
//! part of the vendored CEP interaction-event schema, which is closed and
//! pinned by digest: the carrier is RealityTrace's own, so no CEP contract is
//! changed.
//!
//! Limitation (signed scope): the CEP-0008 §16.5 emitter signature covers
//! only the canonical `godspeed.interaction_event` extension, not this
//! sibling references extension. A verified event signature therefore
//! establishes the producer standing for the event but does NOT by itself
//! authenticate the references. WP-33 (#215) supplies the separate
//! authenticated binding (`sxr.observation_references_binding`, same key,
//! scope `sxr.observation_references_binding.v1`; see `crate::trusted`):
//! `references_authenticated` may be passed as true only when that verifier
//! confirmed the binding. On the legacy `UnsignedOnly` path (no trust
//! configured) it stays `false`, and such observations stay unqualified with
//! an `unverified_references` limitation even from a verified emitter.

use crate::ingest::SignatureStatus;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Sibling extension key on the ingest envelope carrying the measurement's
/// immutable references. Absent: the observation is unqualified.
pub const REFERENCES_KEY: &str = "sxr.observation_references";
/// Extension key under which the computed qualification is recorded on the
/// `observation.recorded` row.
pub const QUALIFICATION_NOTE_KEY: &str = "sxr.observation_qualification";

/// References every qualified measurement must carry: the pinned expectation,
/// the criterion, the run, the instrument, the admitted invocation and the
/// attempt.
pub const REQUIRED_REFERENCES: [&str; 6] = [
    "expectation",
    "criterion",
    "run",
    "instrument",
    "invocation",
    "attempt",
];
/// References a qualified measurement carries *when one exists*: the
/// execution-bound containment showing and the measured file's content
/// digest. Their absence is not itself a limitation (SEA-Forge owns the "no
/// showing" exclusion); a present but malformed reference is.
pub const OPTIONAL_REFERENCES: [&str; 2] = ["showing", MEASURED_CONTENT_SHA256];

/// SHA-256 of the measured file's bytes, as 64 lowercase hex characters
/// (SEA-Forge#293). Recorded only when the emitter supplied it.
const MEASURED_CONTENT_SHA256: &str = "measured_content_sha256";

fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// A reference string is well-formed when it is non-empty and carries no
/// whitespace or control characters. References are ids (`run:…`,
/// `interaction:…`), never free text.
fn well_formed(s: &str) -> bool {
    !s.is_empty() && !s.chars().any(char::is_whitespace) && !s.chars().any(char::is_control)
}

/// The qualification of one observation, computed at the authenticated
/// observation boundary and recorded on its `observation.recorded` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Qualification {
    /// True only when every required reference is present and well-formed,
    /// the producer identity was established (an authenticated emitter), and
    /// the references themselves were authenticated.
    pub qualified: bool,
    /// The source name the emitter *claimed*, kept separate from the identity
    /// the boundary established.
    pub claimed_source: Option<String>,
    /// The producer standing the boundary established: `verified`, `unsigned`
    /// or `unverified`. The claimed source name never determines this.
    pub producer_standing: &'static str,
    /// Why the observation is not qualified. Empty exactly when `qualified`.
    pub limitations: Vec<String>,
    /// The references as recorded, every required key present (`null` when the
    /// emitter supplied none) plus `showing`, and `measured_content_sha256`
    /// when supplied.
    pub references: Value,
}

impl Qualification {
    pub fn to_json(&self) -> Value {
        json!({
            "qualified": self.qualified,
            "claimed_source": self.claimed_source,
            "producer_standing": self.producer_standing,
            "limitations": self.limitations,
            "references": self.references,
        })
    }

    /// The recorded qualification note, as an independent reader reads it back
    /// from the observation row. An absent note (a row recorded before
    /// qualification existed) is explicitly unavailable: unqualified,
    /// `unsigned`, with a `qualification_unavailable` limitation. Historical
    /// authentication is never inferred from its absence.
    pub fn from_json(v: &Value) -> Self {
        if !v.is_object() || v.get("qualified").is_none() {
            return Self {
                qualified: false,
                claimed_source: v["claimed_source"].as_str().map(str::to_owned),
                producer_standing: "unsigned",
                limitations: vec!["qualification_unavailable".into()],
                references: v.get("references").cloned().unwrap_or(Value::Null),
            };
        }
        Self {
            qualified: v["qualified"].as_bool().unwrap_or(false),
            claimed_source: v["claimed_source"].as_str().map(str::to_owned),
            producer_standing: match v["producer_standing"].as_str() {
                Some("verified") => "verified",
                Some("unverified") => "unverified",
                _ => "unsigned",
            },
            limitations: v["limitations"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            references: v.get("references").cloned().unwrap_or(Value::Null),
        }
    }
}

/// The producer standing a signature status establishes. A name the emitter
/// merely claimed never yields standing.
pub fn producer_standing(signature: &SignatureStatus) -> &'static str {
    match signature {
        SignatureStatus::Verified => "verified",
        SignatureStatus::Unsigned => "unsigned",
        SignatureStatus::Unverified(_) => "unverified",
    }
}

/// Compute the qualification of one observation. `references` is the emitter's
/// declared references extension (or `None` when absent); `event` is the
/// interaction event whose claimed `source` is read separately from the
/// boundary-established producer standing. `references_authenticated` must be
/// true only when the references extension itself was authenticated (its
/// values covered by the signature or another authenticated binding) -- a
/// verified event signature alone does not cover the sibling extension, so
/// it must not be passed as authentication for the references.
pub fn qualify(
    references: Option<&Value>,
    event: &Value,
    signature: &SignatureStatus,
    references_authenticated: bool,
) -> Qualification {
    let mut limitations: Vec<String> = Vec::new();

    // Every required reference present and well-formed; `showing` optional.
    // Absent and present-but-malformed are distinct: a present non-string
    // (e.g. `42`) is malformed, never silently treated as absent.
    let mut recorded: BTreeMap<&str, Value> = BTreeMap::new();
    for name in REQUIRED_REFERENCES.iter().chain(OPTIONAL_REFERENCES.iter()) {
        match references.and_then(|r| r.get(*name)) {
            Some(value) => match value.as_str() {
                Some(s)
                    if well_formed(s) && (*name != MEASURED_CONTENT_SHA256 || is_sha256_hex(s)) =>
                {
                    recorded.insert(name, json!(s));
                }
                _ => {
                    limitations.push(format!("malformed_reference:{name}"));
                    recorded.insert(name, Value::Null);
                }
            },
            None => {
                if REQUIRED_REFERENCES.contains(name) {
                    limitations.push(format!("missing_reference:{name}"));
                }
                // An absent digest adds no key, so earlier notes keep their shape.
                if *name != MEASURED_CONTENT_SHA256 {
                    recorded.insert(name, Value::Null);
                }
            }
        }
    }
    if references.is_some_and(|r| !r.is_object()) {
        // A references extension of the wrong type satisfies no reference: every required key
        // above reported `missing_reference`, and the extension as a whole is malformed.
        limitations.push("malformed_references".into());
    }

    // The claimed source name, kept separate from the established identity.
    let claimed_source = event["source"]["system"].as_str().map(str::to_owned);
    if !claimed_source.as_deref().is_some_and(well_formed) {
        limitations.push("malformed_source_identity".into());
    }

    // Producer standing: the authenticated emitter, not the claimed name. An
    // unsigned event is a merely-claimed identity: it never counts as verified.
    let standing = producer_standing(signature);
    if standing != "verified" {
        limitations.push("unverified_source_identity".into());
    }

    // The references are authenticated only when authentication explicitly
    // covers them (the WP-33 same-key binding). The event signature's scope
    // (`godspeed.interaction_event` alone) does not, so a verified emitter
    // with uncovered references is still unqualified.
    if !references_authenticated {
        limitations.push("unverified_references".into());
    }

    Qualification {
        qualified: limitations.is_empty(),
        claimed_source,
        producer_standing: standing,
        limitations,
        references: Value::Object(recorded.into_iter().map(|(k, v)| (k.into(), v)).collect()),
    }
}

/// Whether an observation's references extension names every required
/// reference with a well-formed value (independent of producer standing).
pub fn references_complete(references: &Value) -> bool {
    REQUIRED_REFERENCES.iter().all(|name| {
        references
            .get(*name)
            .and_then(Value::as_str)
            .is_some_and(well_formed)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(source: &str) -> Value {
        json!({"source": {"system": source, "record_id": "r1"}})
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

    #[test]
    fn a_complete_authenticated_reference_set_from_a_verified_producer_is_qualified() {
        let q = qualify(
            Some(&refs()),
            &event("cognate-runtime"),
            &SignatureStatus::Verified,
            true,
        );
        assert!(q.qualified, "{q:?}");
        assert!(q.limitations.is_empty(), "{q:?}");
        assert_eq!(q.claimed_source.as_deref(), Some("cognate-runtime"));
        assert_eq!(q.producer_standing, "verified");
        assert_eq!(q.references["criterion"], json!("crit:config-parses"));
        assert_eq!(q.references["showing"], json!("showing:op-2"));
        // The recorded note round-trips for an independent reader.
        assert_eq!(Qualification::from_json(&q.to_json()), q);
    }

    #[test]
    fn a_missing_reference_leaves_the_observation_unqualified_with_its_limitation() {
        let mut r = refs();
        r.as_object_mut().unwrap().remove("instrument");
        let q = qualify(
            Some(&r),
            &event("cognate-runtime"),
            &SignatureStatus::Verified,
            true,
        );
        assert!(!q.qualified);
        assert!(
            q.limitations
                .contains(&"missing_reference:instrument".into()),
            "{q:?}"
        );
        assert_eq!(q.references["instrument"], Value::Null);
        // Every other reference still travels: an independent reader can match.
        assert_eq!(q.references["criterion"], json!("crit:config-parses"));
    }

    #[test]
    fn a_malformed_reference_leaves_the_observation_unqualified() {
        let mut r = refs();
        r["attempt"] = json!("not an id");
        let q = qualify(
            Some(&r),
            &event("cognate-runtime"),
            &SignatureStatus::Verified,
            true,
        );
        assert!(!q.qualified);
        assert!(
            q.limitations
                .contains(&"malformed_reference:attempt".into()),
            "{q:?}"
        );
    }

    #[test]
    fn an_absent_references_extension_is_unqualified() {
        let q = qualify(
            None,
            &event("cognate-runtime"),
            &SignatureStatus::Verified,
            true,
        );
        assert!(!q.qualified);
        assert!(
            q.limitations
                .contains(&"missing_reference:expectation".into()),
            "{q:?}"
        );
        assert_eq!(q.references["showing"], Value::Null);
    }

    #[test]
    fn a_references_extension_of_the_wrong_type_is_malformed() {
        let q = qualify(
            Some(&json!("not-an-object")),
            &event("cognate-runtime"),
            &SignatureStatus::Verified,
            true,
        );
        assert!(!q.qualified);
        assert!(
            q.limitations.contains(&"malformed_references".into()),
            "{q:?}"
        );
        assert!(
            q.limitations
                .contains(&"missing_reference:criterion".into()),
            "{q:?}"
        );
    }

    #[test]
    fn a_merely_claimed_source_identity_stays_unqualified() {
        // A claimed name with no authenticated emitter is not standing.
        for standing in [
            SignatureStatus::Unsigned,
            SignatureStatus::Unverified("no verifier".into()),
        ] {
            let q = qualify(Some(&refs()), &event("cognate-runtime"), &standing, false);
            assert!(!q.qualified, "{q:?}");
            assert!(
                q.limitations.contains(&"unverified_source_identity".into()),
                "{q:?}"
            );
            assert_eq!(q.claimed_source.as_deref(), Some("cognate-runtime"));
            assert_ne!(q.producer_standing, "verified");
        }
    }

    #[test]
    fn a_malformed_source_identity_stays_unqualified() {
        let q = qualify(
            Some(&refs()),
            &json!({"source": {"system": "  "}}),
            &SignatureStatus::Verified,
            true,
        );
        assert!(!q.qualified);
        assert!(
            q.limitations.contains(&"malformed_source_identity".into()),
            "{q:?}"
        );
    }

    #[test]
    fn an_absent_qualification_note_is_explicitly_unavailable() {
        // Rows recorded before qualification existed carry no note; a reader
        // must not infer historical authentication from their absence.
        for absent in [Value::Null, json!({})] {
            let q = Qualification::from_json(&absent);
            assert!(!q.qualified, "{q:?}");
            assert_eq!(q.producer_standing, "unsigned", "{q:?}");
            assert_eq!(q.claimed_source, None, "{q:?}");
            assert!(
                q.limitations.contains(&"qualification_unavailable".into()),
                "{q:?}"
            );
        }
    }

    #[test]
    fn a_present_non_string_showing_is_malformed_not_absent() {
        let mut r = refs();
        r["showing"] = json!(42);
        let q = qualify(
            Some(&r),
            &event("cognate-runtime"),
            &SignatureStatus::Verified,
            true,
        );
        assert!(!q.qualified, "{q:?}");
        assert!(
            q.limitations
                .contains(&"malformed_reference:showing".into()),
            "{q:?}"
        );
        // A present non-string required reference is malformed, not missing.
        let mut r = refs();
        r["criterion"] = json!(42);
        let q = qualify(
            Some(&r),
            &event("cognate-runtime"),
            &SignatureStatus::Verified,
            true,
        );
        assert!(
            q.limitations
                .contains(&"malformed_reference:criterion".into()),
            "{q:?}"
        );
        assert!(
            !q.limitations
                .contains(&"missing_reference:criterion".into()),
            "{q:?}"
        );
        // An absent showing stays optional.
        let mut r = refs();
        r.as_object_mut().unwrap().remove("showing");
        let q = qualify(
            Some(&r),
            &event("cognate-runtime"),
            &SignatureStatus::Verified,
            true,
        );
        assert!(
            !q.limitations
                .contains(&"malformed_reference:showing".into()),
            "{q:?}"
        );
    }

    #[test]
    fn a_measured_content_digest_is_recorded_only_as_a_sha256() {
        // SEA-Forge#293: SEA-Forge registers an artifact under this value.
        let digest = "ca3d163bab055381827226140568f3bef7eaac187cebd76878e0b63e9e442356";
        let qualify_with = |value: Value| {
            let mut r = refs();
            r["measured_content_sha256"] = value;
            qualify(
                Some(&r),
                &event("cognate-runtime"),
                &SignatureStatus::Verified,
                true,
            )
        };
        let q = qualify_with(json!(digest));
        assert!(q.qualified, "{q:?}");
        assert_eq!(q.references["measured_content_sha256"], json!(digest));

        for bad in [
            json!("rev-1"),
            json!(digest.to_uppercase()),
            json!(&digest[1..]),
            json!(42),
        ] {
            let q = qualify_with(bad);
            assert!(!q.qualified, "{q:?}");
            assert!(
                q.limitations
                    .contains(&"malformed_reference:measured_content_sha256".into()),
                "{q:?}"
            );
            assert_eq!(q.references["measured_content_sha256"], Value::Null);
        }

        // Absent stays qualified, and the recorded note is unchanged from before.
        let q = qualify(
            Some(&refs()),
            &event("cognate-runtime"),
            &SignatureStatus::Verified,
            true,
        );
        assert!(q.qualified, "{q:?}");
        assert!(q.references.get("measured_content_sha256").is_none());
    }

    #[test]
    fn a_verified_event_signature_alone_does_not_authenticate_references() {
        // The event signature covers only `godspeed.interaction_event`; the
        // sibling references extension is outside that signed scope, so
        // well-formed but uncovered reference strings must not qualify
        // solely because the emitter signature verified.
        let uncovered = json!({
            "expectation": "question:does-not-exist",
            "criterion": "crit:does-not-exist",
            "run": "run:does-not-exist",
            "instrument": "instrument:does-not-exist",
            "invocation": "inv:does-not-exist",
            "attempt": "attempt:does-not-exist",
            "showing": "showing:does-not-exist"
        });
        let q = qualify(
            Some(&uncovered),
            &event("cognate-runtime"),
            &SignatureStatus::Verified,
            false,
        );
        assert!(!q.qualified, "{q:?}");
        assert!(
            q.limitations.contains(&"unverified_references".into()),
            "{q:?}"
        );
        assert_eq!(q.producer_standing, "verified", "{q:?}");
    }

    #[test]
    fn references_complete_ignores_showing_but_requires_the_six() {
        assert!(references_complete(&refs()));
        let mut r = refs();
        r.as_object_mut().unwrap().remove("showing");
        assert!(references_complete(&r), "showing is optional");
        let mut r = refs();
        r.as_object_mut().unwrap().remove("run");
        assert!(!references_complete(&r));
    }
}
