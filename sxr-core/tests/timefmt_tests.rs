//! `timefmt` against the corpora recorded from chrono 0.4.45 (see
//! `sxr-cli/tests/timestamp_golden.rs`), plus the one documented divergence:
//! leap seconds, which `time` cannot represent.

use serde_json::Value;
use sxr_core::timefmt::{self, ParseError};
use time::{Duration, OffsetDateTime, UtcOffset};

fn corpus(name: &str) -> Vec<Value> {
    let p = format!(
        "{}/tests/fixtures/timestamp_golden/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

/// chrono's `Micros` + `Z` derived from its AutoSi UTC text (truncate / pad).
fn micros_of(autosi_z: &str) -> String {
    let body = autosi_z.strip_suffix('Z').unwrap();
    let (head, frac) = body.split_once('.').unwrap_or((body, ""));
    let mut f = frac.to_string();
    f.truncate(6);
    while f.len() < 6 {
        f.push('0');
    }
    format!("{head}.{f}Z")
}

#[test]
fn micros_z_matches_every_recorded_instant() {
    let mut n = 0;
    for e in corpus("format_corpus") {
        if e.get("unrepresentable").is_some() {
            continue;
        }
        let secs = e["epoch_secs"].as_i64().unwrap();
        let nanos = e["nanos"].as_i64().unwrap();
        let dt = OffsetDateTime::from_unix_timestamp(secs).unwrap() + Duration::nanoseconds(nanos);
        assert_eq!(
            timefmt::to_rfc3339_micros_z(dt),
            e["micros_z"].as_str().unwrap()
        );
        n += 1;
    }
    assert!(n >= 100);
}

#[test]
fn strict_parse_matches_every_recorded_input() {
    let mut leap = 0;
    for e in corpus("parse_corpus") {
        let input = e["input"].as_str().unwrap();
        let strict = timefmt::parse_rfc3339(input);
        match e["strict"].get("ok") {
            Some(ok) => {
                let utc = ok["utc"].as_str().unwrap();
                let dt = strict.unwrap_or_else(|er| panic!("{input:?}: {er}"));
                assert_eq!(
                    i64::from(dt.offset().whole_seconds()),
                    ok["offset_secs"].as_i64().unwrap()
                );
                if utc.contains(":60") {
                    leap += 1;
                    assert_eq!(
                        timefmt::parse_rfc3339_exact(input),
                        Err(ParseError::LeapSecond)
                    );
                } else {
                    assert_eq!(
                        timefmt::to_rfc3339_micros_z(dt),
                        micros_of(utc),
                        "{input:?}"
                    );
                    assert_eq!(timefmt::parse_rfc3339_exact(input).unwrap(), dt);
                }
            }
            None => assert_eq!(
                strict.unwrap_err().to_string(),
                e["strict"]["err"].as_str().unwrap(),
                "{input:?}"
            ),
        }
    }
    assert!(leap > 0);
}

/// DOCUMENTED DIVERGENCE: chrono kept `23:59:60` and wrote `:60` back out.
/// Comparison parsing keeps chrono's ordering (after every fraction of second
/// 59, before the next second); anything stored or formatted rejects it
/// instead of emitting different bytes.
#[test]
fn leap_second_orders_like_chrono_and_is_rejected_for_storage() {
    let p = |s: &str| timefmt::parse_rfc3339(s).unwrap();
    let leap = p("2016-12-31T23:59:60.5Z");
    assert!(leap > p("2016-12-31T23:59:59Z"));
    assert!(leap > p("2016-12-31T23:59:59.999Z"));
    // chrono excluded a row committed at the next second from `--until <leap>`
    assert!(leap < p("2017-01-01T00:00:00Z"));
    assert_eq!(
        timefmt::parse_rfc3339_exact("2016-12-31T23:59:60Z"),
        Err(ParseError::LeapSecond)
    );
}

#[test]
fn out_of_range_instants_format_without_panicking() {
    use time::{PrimitiveDateTime, UtcOffset as O};
    let dt = PrimitiveDateTime::MAX.assume_offset(O::from_hms(-1, 0, 0).unwrap());
    assert!(timefmt::to_rfc3339_micros_z(dt).ends_with("Z"));
}

#[test]
fn non_utc_input_formats_as_utc_and_now_is_utc() {
    let dt = timefmt::parse_rfc3339("2024-01-02T03:04:05.5+05:30").unwrap();
    assert_eq!(
        timefmt::to_rfc3339_micros_z(dt),
        "2024-01-01T21:34:05.500000Z"
    );
    assert_eq!(timefmt::now().offset(), UtcOffset::UTC);
    let m = timefmt::now_micros_z();
    assert!(m.ends_with('Z') && m.len() == 27, "{m}");
}
