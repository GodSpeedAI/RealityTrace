use crate::types::SettlementStatus;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Evidence direction vocabulary (§5.5.1 derivation rule for direction).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceDirection {
    Supports,
    Contradicts,
    Unknown,
}

impl EvidenceDirection {
    pub fn as_str(self) -> &'static str {
        match self {
            EvidenceDirection::Supports => "supports",
            EvidenceDirection::Contradicts => "contradicts",
            EvidenceDirection::Unknown => "unknown",
        }
    }
}

/// Threshold evaluation kinds — a small closed set with defined semantics.
/// The full evaluation profile (CEP-0007 §13) is carried in `spec`; Slice 1
/// implements the deterministic core used by `settlement register`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThresholdKind {
    /// Settled only when every qualifying evidence supports and none is
    /// unknown or contradicts; otherwise partially_settled.
    AllEvidenceSupports,
    /// Failed when any evidence contradicts; settled when all support.
    AnyEvidenceContradicts,
    /// No qualifying evidence at all: unsettled.
    RequiresEvidence,
}

impl ThresholdKind {
    /// The kind a declaration names. A declaration with no `kind` gets the
    /// strictest one; an unrecognised name is refused, never reinterpreted.
    pub fn from_declaration(spec: &Value) -> Result<Self, String> {
        let Some(kind) = spec.get("kind") else {
            return Ok(ThresholdKind::AllEvidenceSupports);
        };
        match kind.as_str() {
            Some("AllEvidenceSupports" | "all_evidence_supports") => Ok(Self::AllEvidenceSupports),
            Some("AnyEvidenceContradicts" | "any_evidence_contradicts") => {
                Ok(Self::AnyEvidenceContradicts)
            }
            Some("RequiresEvidence" | "requires_evidence") => Ok(Self::RequiresEvidence),
            _ => Err(format!("unknown threshold kind {kind}")),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ThresholdKind::AllEvidenceSupports => "all_evidence_supports",
            ThresholdKind::AnyEvidenceContradicts => "any_evidence_contradicts",
            ThresholdKind::RequiresEvidence => "requires_evidence",
        }
    }
}

/// A declared Threshold (§5.5.1, CEP-0007 §13.2): declared BEFORE any
/// observation and evaluated only against strictly earlier evidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThresholdSpec {
    pub threshold_id: String,
    pub question_id: String,
    pub kind: ThresholdKind,
    pub spec: Value,
}

/// Deterministic threshold evaluation over evidence directions.
///
/// Contradicting evidence never yields `settled`, under any kind: it gives
/// `failed` (`AnyEvidenceContradicts`), `partially_settled` when something also
/// supports, or `unsettled` when nothing does.
pub fn evaluate(kind: ThresholdKind, directions: &[EvidenceDirection]) -> SettlementStatus {
    let supported = directions.contains(&EvidenceDirection::Supports);
    let contradicted = directions.contains(&EvidenceDirection::Contradicts);
    let all_support = supported && directions.iter().all(|d| *d == EvidenceDirection::Supports);
    let short_of_settled = if supported {
        SettlementStatus::PartiallySettled
    } else {
        SettlementStatus::Unsettled
    };
    match kind {
        ThresholdKind::AnyEvidenceContradicts if contradicted => SettlementStatus::Failed,
        _ if contradicted => short_of_settled,
        ThresholdKind::RequiresEvidence if !directions.is_empty() => SettlementStatus::Settled,
        _ if all_support => SettlementStatus::Settled,
        _ => short_of_settled,
    }
}

/// AC-SETTLEMENT-002 core rule: a validation-failed model settles the validity
/// question as failed or blocked; positive acceptance is rejected. This is the
/// question-agnostic guard used by `settlement register` when the snapshot's
/// model_validation_status is `invalid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettlementAuthorization {
    Allowed,
    RejectedPositiveAcceptance,
}

/// Guard: given the snapshot's model status and the threshold kind, may a
/// positive (settled) outcome be produced? Negative outcomes (failed/blocked)
/// are always lawful for the invalidity question (§14.4).
pub fn authorize_settlement(
    model_validation_status: &str,
    semantics_version: &str,
    _threshold: &ThresholdKind,
    requested: SettlementStatus,
) -> Result<SettlementAuthorization, String> {
    if requested == SettlementStatus::Settled || requested == SettlementStatus::PartiallySettled {
        if semantics_version == "v1-legacy" {
            return Err(
                "positive acceptance rejected: legacy snapshot semantics are untrusted (AC-SETTLEMENT-002)".into(),
            );
        }
        if model_validation_status == "invalid" {
            return Err(
                "positive acceptance requires valid declared semantics (AC-SETTLEMENT-002)".into(),
            );
        }
    }
    if model_validation_status == "valid" || model_validation_status == "invalid" {
        Ok(SettlementAuthorization::Allowed)
    } else {
        Err(format!(
            "unknown model_validation_status {model_validation_status:?}"
        ))
    }
}
