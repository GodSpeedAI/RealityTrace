# Timestamps

RealityTrace uses the [`time`](https://crates.io/crates/time) crate (0.3) for instants. It replaced `chrono` because chrono is unmaintained (RUSTSEC-2026-0543); no new crate entered the lockfile (`time` was already present).

Public instants are `time::OffsetDateTime`, always UTC when RealityTrace creates them (`ClockPort::now_utc`, `EnvelopeParts::created_at`, `RecordContext::created_at`).

## Why a `timefmt` module

Envelope timestamps are hashed into ledger entries, so their bytes must not change. `time`'s defaults differ from chrono's, so every format and parse goes through `sxr_core::timefmt`:

| Function | Output | Used by |
|---|---|---|
| `to_rfc3339_micros_z` | `2024-01-02T03:04:05.500000Z` (six digits, truncated, never rounded) | envelope `created_at`, ledger `committed_at`, outbox, generation, verifier `started_at`/`ended_at`, enrollment |
| `parse_rfc3339` | strict RFC 3339 (`T`, `t` or space; `Z`/`z`/`±hh:mm`) | `--until` selector, agent-event `ts`, observed-window comparisons |
| `parse_rfc3339_exact` | the same, rejecting leap seconds | `SXR_TEST_FIXED_CLOCK` |

Years outside 0 to 9999 are written with a sign (`+10000`, `-0001`).

`sxr-cli/tests/timestamp_golden.rs` and the corpora in `sxr-core/tests/fixtures/timestamp_golden/` were recorded from chrono 0.4.45 before the swap and pin the expected bytes and parse results for the recorded cases (a sample: the parser accepts arbitrarily long fractions, so no corpus is exhaustive).

## Behaviour change: leap seconds

chrono kept `23:59:60` and wrote `:60` back out; `time` cannot represent it.

- Comparison-only parsing (`--until`, agent-event validation) accepts `:60` and orders it after every fraction of second 59 and before the next second (as chrono did).
- A stored or formatted value (`SXR_TEST_FIXED_CLOCK`) rejects `:60`, so it can never emit different bytes.

Timestamps RealityTrace generates never contain a leap second.
