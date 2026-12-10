# WP-33 (#215): authenticated observation references — implementation report

Branch `ticket/wp33-authenticated-references`, base `origin/main` (`ff7ac06`).
Design: exploration §2 Option B, adopted in DECISION-LOG Q53 (SEA-Forge).

## What changed

- `alg` fixed to `"ed25519"`; `sig` = standard-base64 64-byte Ed25519 over
  `canon::canonical` bytes directly (no digest pre-hash).
- Event signed bytes = canonical(extension with whole top-level `emitter`
  removed).
- References authenticated by sibling
  `extensions["sxr.observation_references_binding"] = {key_id, alg, sig}`,
  signed by the same key over canonical
  `{"event": <ext-emitter>, "references": <raw refs>, "scope": "sxr.observation_references_binding.v1"}`.
  Binding key_id must equal the event signature key_id.
- `SignatureCheck` seam widened to
  `check(event, references, binding) -> Result<SignatureOutcome, String>`;
  `SignatureOutcome { status, references_authenticated }`; `Accepted` gains
  `references_authenticated`. Pure verifier `sxr_observed::trusted`
  (`TrustedKeyVerifier`, no I/O) against a trusted-key map; unknown/untrusted/
  bad-sig/canon-refused ⇒ `Ok(Unverified)`, never `Err`, event still ingested
  unqualified.
- CLI `--trusted-emitters <path>` on `observed ingest`, else env
  `REALITYTRACE_TRUSTED_EMITTERS` (alias `SXR_TRUSTED_EMITTERS`).
  Configured-but-missing/malformed trust = hard error before any append.
  Unconfigured = legacy `UnsignedOnly`, byte-identical. CLI passes
  `acc.references_authenticated` to `qualify()` (logic unchanged).
- No changes to CEP schema/profile, `contracts/DIGESTS`, `qualify()` logic,
  `derive`, or SEA.

## Trust file format (exact)

```json
{"emitters": [{"key_id": "wl:cognate-workbench/1", "alg": "ed25519",
               "public_key": "<standard-base64 32-byte Ed25519 public key>",
               "source_system": "cognate-workbench"}]}
```

`source_system` optional; when present it pins `event.source.system`
(mismatch ⇒ unverified). Duplicate key_id, wrong alg, bad/short public key =
parse error. The file is operator-provisioned and must never live inside the
enrolled repo.

## Golden vectors (for the TS producer lane, #215)

Pinned as literals in `sxr-observed/tests/wp33.rs`
(`golden_vectors_match_the_pinned_literals`), fixed seed = bytes `0x01..=0x20`:

- public key hex `79b5562e8fe654f94078b112e8a98ba7901f853ae695bed7e0e3910bad049664`
  (base64 `ebVWLo/mVPlAeLES6KmLp5AfhTrmlb7X4OORC60ElmQ=`)
- event canonical hex starts `7b226163746f72223a...` (full string pinned in test)
- event sig hex `f90dd59095a929795a9245c23ddf8182e1cab4f8278b2cdd432f48cb873f07511bf4567598690fff629b94dd36f468e7484bb6746cb40aa0129474d590a95005`
  (base64 `+Q3VkJWpKXlakkXCPd+BguHKtPgniyzdQy9Iy4c/B1Eb9FZ1mGkP/2KblN029GjnSEu2dGy0CqASlHTVkKlQBQ==`)
- binding sig hex `632e4e429b9c5a742f88206beacdc739c603eae9b2cf7852a69569642460c4ee57e09d5bc8849f65c1b154b72f5bd240c105b1b938ceb1279681a46ae7accb0f`
  (base64 `Yy5OQpucWnQviCBr6s3HOcYD6umyz3hSppVpZCRgxO5X4J1byISfZcGxVLcvW9JAwQWxuTjOsSeWgaRq56zLDw==`)

Vectors were computed independently (Python `cryptography`, RFC 8032) and
match the Rust `ed25519-dalek` signer byte-exactly.

## Dependencies

`ed25519-dalek 3` (workspace, `default-features = false`, `features = ["alloc"]`;
verify-only in production paths, fixed-seed signing in tests only) and
`base64 0.22.1` (already in the lock graph, promoted to direct). Lock adds
dalek's transitive graph (curve25519-dalek 5, ed25519 3, signature 3, sha2 0.11
alongside workspace sha2 0.10.9); no existing locked crate removed/changed.

## Verification

- TDD red-first: `sxr-observed/tests/wp33.rs` written before implementation
  (17 compile errors), then green.
- `cargo test --workspace --all-targets`: exit 0, 349 passed, 0 failed,
  3 ignored (pre-existing real-binary tests). Includes 12 new `wp33` observed
  tests and 5 new CLI tests in `sxr-cli/tests/observed.rs` (7 total there).
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
  `cargo fmt --all`: clean.
- Remote (rb.sh): job `20261210-144938-48f445` succeeded, 18 passed/0 failed
  (`wp33` + `observed` suites as of submission; env-var CLI test added after,
  verified locally).

## Post-review fix (CodeRabbit thread, PR #27)

Weak-key forgery closed, fail-closed both halves: `verify_b64` now uses
`verify_strict` (rejects small-order `R`/`A`), trust-entry load rejects
`VerifyingKey::is_weak()` public keys (identity point etc.) via the existing
hard-error path, and `check()` re-refuses weak keys for directly-constructed
verifiers. Red-first tests in `wp33.rs`:
`weak_public_keys_are_rejected_at_trust_load`,
`forged_signature_under_a_weak_key_does_not_verify_even_when_constructed_directly`
(forged `R`=identity, `S`=0 verified under the old code; now unverified).
Golden-vector signatures still verify (14/14 wp33 tests).

## Deferred / out of scope

- Revocation retroactivity: removing a key from the trust file affects only
  future ingests; recorded rows are immutable and replay returns the stored
  qualification. Retroactive unqualification is SEA-side reliance
  revalidation (#223), not WP-33 sxr scope.
- Producer signing (TS JCS + Ed25519, host key custody) is the #215 Workbench
  lane; WP-33 publishes the canonical spec + golden vectors it must match.
