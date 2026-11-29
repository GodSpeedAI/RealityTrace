use time::OffsetDateTime;

/// ClockPort per spec §7.1: injectable so parity tests and deterministic
/// envelopes can pin time.
pub trait ClockPort: Send + Sync {
    fn now_utc(&self) -> OffsetDateTime;
}

/// System clock — the default adapter.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl ClockPort for SystemClock {
    fn now_utc(&self) -> OffsetDateTime {
        crate::timefmt::now()
    }
}

/// Fixed clock for tests and daemon-parity fixtures.
#[derive(Debug, Clone, Copy)]
pub struct FixedClock(pub OffsetDateTime);

impl ClockPort for FixedClock {
    fn now_utc(&self) -> OffsetDateTime {
        self.0
    }
}

/// RFC 3339 UTC with microsecond precision, matching the envelope convention
/// used by the DomainForge producer (Slice 0B).
pub fn rfc3339_micros(dt: OffsetDateTime) -> String {
    crate::timefmt::to_rfc3339_micros_z(dt)
}
