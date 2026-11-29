//! Exact RFC 3339 formatting and parsing on top of the `time` crate.
//!
//! RealityTrace used to depend on `chrono` (RUSTSEC-2026-0543: unmaintained).
//! Envelope timestamps sit in hashed ledger entries, so the replacement must
//! reproduce chrono's bytes exactly; `time`'s own defaults differ. Every
//! timestamp format and parse goes through this module.
//!
//! | function              | chrono equivalent                       | example                       |
//! |-----------------------|-----------------------------------------|-------------------------------|
//! | [`to_rfc3339_micros_z`] | `to_rfc3339_opts(Micros, true)`       | `2024-01-02T03:04:05.500000Z` |
//! | [`parse_rfc3339`]     | `DateTime::parse_from_rfc3339`          |                               |
//!
//! Years outside `0..=9999` are written with an explicit sign (`+10000`,
//! `-0001`), as chrono does; the fraction is truncated, never rounded.
//!
//! # Leap seconds
//!
//! chrono kept `23:59:60`; `time` cannot represent it. [`parse_rfc3339`] still
//! accepts a `:60` second for comparisons and folds it into the last nanosecond
//! of second 59, which orders it after every earlier instant and before the next
//! second (as chrono did).
//! [`parse_rfc3339_exact`], used wherever the parsed value is stored or
//! formatted, rejects it with [`ParseError::LeapSecond`] instead of silently
//! emitting different bytes.

use std::fmt;
use time::{Date, Month, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

/// chrono's `NaiveDate` range: `-262143-01-01 ..= +262142-12-31`.
const MIN_YEAR: i32 = -262_143;
const MAX_YEAR: i32 = 262_142;

/// Why a timestamp failed to parse. The `Display` text of every variant but
/// [`ParseError::LeapSecond`] is identical to chrono's `ParseError`, because
/// those messages reach users through policy and CLI errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// A field is outside its range (month 13, hour 24, offset +24:00, ...).
    OutOfRange,
    /// Fields that cannot describe one instant.
    Impossible,
    /// Too little information to build an instant.
    NotEnough,
    /// An unexpected character.
    Invalid,
    /// The input ended early.
    TooShort,
    /// Characters remain after a complete timestamp.
    TooLong,
    /// A `:60` leap second, which `time` cannot represent.
    LeapSecond,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OutOfRange => "input is out of range",
            Self::Impossible => "no possible date and time matching input",
            Self::NotEnough => "input is not enough for unique date and time",
            Self::Invalid => "input contains invalid characters",
            Self::TooShort => "premature end of input",
            Self::TooLong => "trailing input",
            Self::LeapSecond => "leap seconds (:60) are not representable",
        })
    }
}

impl std::error::Error for ParseError {}

type PResult<T> = Result<T, ParseError>;

// ---------------------------------------------------------------------------
// Clock
// ---------------------------------------------------------------------------

/// The current instant in UTC.
pub fn now() -> OffsetDateTime {
    OffsetDateTime::now_utc()
}

/// `Utc::now().to_rfc3339_opts(SecondsFormat::Micros, true)`
pub fn now_micros_z() -> String {
    to_rfc3339_micros_z(now())
}

fn year_in_range(year: i32) -> bool {
    (MIN_YEAR..=MAX_YEAR).contains(&year)
}

// ---------------------------------------------------------------------------
// Formatting
// ---------------------------------------------------------------------------

/// `to_rfc3339_opts(SecondsFormat::Micros, true)`: always six fraction digits
/// (truncated), `Z` offset.
///
/// A value whose UTC form falls outside `time`'s range (a hand-built instant
/// within a day of year +/-999999; chrono could not hold one either) is
/// clamped to that range instead of panicking.
pub fn to_rfc3339_micros_z(dt: OffsetDateTime) -> String {
    let dt = dt.checked_to_offset(UtcOffset::UTC).unwrap_or_else(|| {
        if dt.year() > 0 {
            PrimitiveDateTime::MAX.assume_utc()
        } else {
            PrimitiveDateTime::MIN.assume_utc()
        }
    });
    let year = dt.year();
    let mut out = String::with_capacity(27);
    if (0..=9999).contains(&year) {
        out.push_str(&format!("{year:04}"));
    } else {
        out.push_str(&format!("{year:+05}"));
    }
    out.push_str(&format!(
        "-{:02}-{:02}T{:02}:{:02}:{:02}.{:06}Z",
        u8::from(dt.month()),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second(),
        dt.nanosecond() / 1_000
    ));
    out
}

// ---------------------------------------------------------------------------
// Scanning (a port of chrono's `format::scan`, enough for RFC 3339)
// ---------------------------------------------------------------------------

/// Non-negative number of `min..=max` digits; more than `max` digits are left
/// in the remainder.
fn number(s: &str, min: usize, max: usize) -> PResult<(&str, i64)> {
    let bytes = s.as_bytes();
    if bytes.len() < min {
        return Err(ParseError::TooShort);
    }
    let mut n = 0i64;
    for (i, &c) in bytes.iter().take(max).enumerate() {
        if !c.is_ascii_digit() {
            if i < min {
                return Err(ParseError::Invalid);
            }
            return Ok((&s[i..], n));
        }
        n = n
            .checked_mul(10)
            .and_then(|n| n.checked_add(i64::from(c - b'0')))
            .ok_or(ParseError::OutOfRange)?;
    }
    Ok((&s[max.min(bytes.len())..], n))
}

/// Fractional seconds (at least one digit) as nanoseconds; digits past the
/// ninth are skipped.
fn nanosecond(s: &str) -> PResult<(&str, u32)> {
    let orig = s.len();
    let (s, v) = number(s, 1, 9)?;
    let consumed = orig - s.len();
    let v = u32::try_from(v).map_err(|_| ParseError::OutOfRange)?;
    let v = v * 10u32.pow(9 - consumed as u32);
    Ok((s.trim_start_matches(|c: char| c.is_ascii_digit()), v))
}

fn char(s: &str, c1: u8) -> PResult<&str> {
    match s.as_bytes().first() {
        Some(&c) if c == c1 => Ok(&s[1..]),
        Some(_) => Err(ParseError::Invalid),
        None => Err(ParseError::TooShort),
    }
}

fn colon(s: &str) -> PResult<&str> {
    char(s, b':')
}

/// `Z`/`z` or `+hh<sep>mm` (also `-` and U+2212). Returns seconds east.
fn timezone_offset(mut s: &str, consume_colon: fn(&str) -> PResult<&str>) -> PResult<(&str, i32)> {
    if let Some(&b'Z' | &b'z') = s.as_bytes().first() {
        return Ok((&s[1..], 0));
    }
    let digits = |s: &str| -> PResult<(u8, u8)> {
        let b = s.as_bytes();
        if b.len() < 2 {
            Err(ParseError::TooShort)
        } else {
            Ok((b[0], b[1]))
        }
    };
    let negative = match s.chars().next() {
        Some('+') => {
            s = &s[1..];
            false
        }
        Some('-') => {
            s = &s[1..];
            true
        }
        Some('\u{2212}') => {
            s = &s['\u{2212}'.len_utf8()..];
            true
        }
        Some(_) => return Err(ParseError::Invalid),
        None => return Err(ParseError::TooShort),
    };
    let hours = match digits(s)? {
        (h1 @ b'0'..=b'9', h2 @ b'0'..=b'9') => i32::from((h1 - b'0') * 10 + (h2 - b'0')),
        _ => return Err(ParseError::Invalid),
    };
    s = &s[2..];
    s = consume_colon(s)?;
    let minutes = if let Ok(ds) = digits(s) {
        match ds {
            (m1 @ b'0'..=b'5', m2 @ b'0'..=b'9') => i32::from((m1 - b'0') * 10 + (m2 - b'0')),
            (b'6'..=b'9', b'0'..=b'9') => return Err(ParseError::OutOfRange),
            _ => return Err(ParseError::Invalid),
        }
    } else {
        return Err(ParseError::TooShort);
    };
    s = match s.len() {
        len if len >= 2 => &s[2..],
        0 => s,
        _ => return Err(ParseError::TooShort),
    };
    let seconds = hours * 3600 + minutes * 60;
    Ok((s, if negative { -seconds } else { seconds }))
}

// ---------------------------------------------------------------------------
// Building an instant
// ---------------------------------------------------------------------------

struct Fields {
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    /// 0..=60
    second: u32,
    nano: u32,
    offset_secs: i32,
}

/// Returns the instant (carrying its offset) and whether the input was a
/// `:60` leap second (folded into the last nanosecond of second 59).
fn build(f: &Fields) -> PResult<(OffsetDateTime, bool)> {
    if !year_in_range(f.year) {
        return Err(ParseError::OutOfRange);
    }
    let month = u8::try_from(f.month)
        .ok()
        .and_then(|m| Month::try_from(m).ok())
        .ok_or(ParseError::OutOfRange)?;
    let date =
        Date::from_calendar_date(f.year, month, f.day as u8).map_err(|_| ParseError::OutOfRange)?;
    let leap = f.second == 60;
    // A leap second sorts after every fraction of second 59 and before the next
    // second, as in chrono; the closest `time` value is the last nanosecond of
    // second 59.
    let (second, nano) = if leap {
        (59, 999_999_999)
    } else {
        (f.second, f.nano)
    };
    let time = Time::from_hms_nano(f.hour as u8, f.minute as u8, second as u8, nano)
        .map_err(|_| ParseError::OutOfRange)?;
    // chrono rejects offsets of a day or more; `time` allows up to 25:59:59
    if f.offset_secs.abs() >= 86_400 {
        return Err(ParseError::OutOfRange);
    }
    let offset =
        UtcOffset::from_whole_seconds(f.offset_secs).map_err(|_| ParseError::OutOfRange)?;
    let dt = PrimitiveDateTime::new(date, time).assume_offset(offset);
    // the UTC instant must also fit chrono's range
    dt.checked_to_offset(UtcOffset::UTC)
        .filter(|u| year_in_range(u.year()))
        .ok_or(ParseError::Impossible)?;
    Ok((dt, leap))
}

// ---------------------------------------------------------------------------
// Parsing
// ---------------------------------------------------------------------------

fn digit(bytes: &[u8], index: usize) -> PResult<u32> {
    if bytes[index].is_ascii_digit() {
        Ok(u32::from(bytes[index] - b'0'))
    } else {
        Err(ParseError::Invalid)
    }
}

fn parse_strict_fields(mut s: &str) -> PResult<Fields> {
    let bytes = s.as_bytes();
    if bytes.len() < 19 {
        return Err(ParseError::TooShort);
    }
    let year =
        digit(bytes, 0)? * 1000 + digit(bytes, 1)? * 100 + digit(bytes, 2)? * 10 + digit(bytes, 3)?;
    if bytes.get(4) != Some(&b'-') {
        return Err(ParseError::Invalid);
    }
    let month = digit(bytes, 5)? * 10 + digit(bytes, 6)?;
    if bytes.get(7) != Some(&b'-') {
        return Err(ParseError::Invalid);
    }
    let day = digit(bytes, 8)? * 10 + digit(bytes, 9)?;
    // the date must exist before the rest is looked at (chrono's order)
    let month_enum = u8::try_from(month)
        .ok()
        .and_then(|m| Month::try_from(m).ok())
        .ok_or(ParseError::OutOfRange)?;
    Date::from_calendar_date(year as i32, month_enum, day as u8)
        .map_err(|_| ParseError::OutOfRange)?;
    if !matches!(bytes.get(10), Some(&b't' | &b'T' | &b' ')) {
        return Err(ParseError::Invalid);
    }
    let hour = digit(bytes, 11)? * 10 + digit(bytes, 12)?;
    if bytes.get(13) != Some(&b':') {
        return Err(ParseError::Invalid);
    }
    let minute = digit(bytes, 14)? * 10 + digit(bytes, 15)?;
    if bytes.get(16) != Some(&b':') {
        return Err(ParseError::Invalid);
    }
    let second = digit(bytes, 17)? * 10 + digit(bytes, 18)?;
    let nano = if bytes.get(19) == Some(&b'.') {
        let (rest, nano) = nanosecond(&s[20..])?;
        s = rest;
        nano
    } else {
        s = &s[19..];
        0
    };
    if hour >= 24 || minute >= 60 || second > 60 {
        return Err(ParseError::OutOfRange);
    }
    let (rest, offset_secs) = timezone_offset(s, colon)?;
    if !rest.is_empty() {
        return Err(ParseError::TooLong);
    }
    Ok(Fields {
        year: year as i32,
        month,
        day,
        hour,
        minute,
        second,
        nano,
        offset_secs,
    })
}

/// `DateTime::parse_from_rfc3339`: strict RFC 3339 (`T`, `t` or a space between
/// date and time, `Z`/`z`/`±hh:mm`, any number of fraction digits). The result
/// keeps the input's offset; instants compare and order correctly regardless.
///
/// A `:60` leap second is accepted and folded into the last nanosecond of second 59 (see the
/// module docs); use [`parse_rfc3339_exact`] where the value will be stored.
pub fn parse_rfc3339(s: &str) -> Result<OffsetDateTime, ParseError> {
    build(&parse_strict_fields(s)?).map(|(dt, _)| dt)
}

/// [`parse_rfc3339`], but rejects a leap second with [`ParseError::LeapSecond`].
pub fn parse_rfc3339_exact(s: &str) -> Result<OffsetDateTime, ParseError> {
    match build(&parse_strict_fields(s)?)? {
        (_, true) => Err(ParseError::LeapSecond),
        (dt, false) => Ok(dt),
    }
}
