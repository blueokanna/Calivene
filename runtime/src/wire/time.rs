use tzcraft::{CivilDateTime, Date, Duration, Error, Result, Ticks};

const DART_EPOCH_DAYS: i64 = 100_000_000;
const SECONDS_PER_DAY: i64 = 86_400;

/// Units of the signed 64-bit time field. SSE always uses microseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeUnit {
    Microseconds,
    Milliseconds,
}

impl TimeUnit {
    /// CST inputs and DCO outputs use milliseconds on the web.
    pub const CST_DCO: Self = if cfg!(target_family = "wasm") {
        Self::Milliseconds
    } else {
        Self::Microseconds
    };

    const fn per_second(self) -> i64 {
        match self {
            Self::Microseconds => 1_000_000,
            Self::Milliseconds => 1_000,
        }
    }

    const fn per_day(self) -> i64 {
        SECONDS_PER_DAY * self.per_second()
    }

    const fn nanos_per_unit(self) -> i64 {
        1_000_000_000 / self.per_second()
    }

    /// Splits even pre-epoch timestamps into whole seconds and nonnegative nanoseconds.
    pub const fn split_timestamp(self, value: i64) -> (i64, u32) {
        let scale = self.per_second();
        let nanos = value.rem_euclid(scale) * self.nanos_per_unit();
        (value.div_euclid(scale), nanos as u32)
    }

    /// Floors an instant to wire precision and checks Dart's inclusive ±100,000,000-day range.
    pub fn encode_ticks(self, ticks: Ticks) -> Result<i64> {
        let value = match self {
            Self::Microseconds => ticks.timestamp_micros()?,
            Self::Milliseconds => ticks.timestamp_millis()?,
        };
        self.check_timestamp(value)
    }

    /// Treats civil fields as UTC, without consulting a local time zone.
    pub fn encode_civil(self, civil: CivilDateTime) -> Result<i64> {
        self.encode_ticks(civil.to_ticks_utc()?)
    }

    /// Converts a date at UTC midnight.
    pub fn encode_date(self, date: Date) -> Result<i64> {
        let days = i64::from(date.days_since_epoch());
        if !(-DART_EPOCH_DAYS..=DART_EPOCH_DAYS).contains(&days) {
            return Err(Error::out_of_range("Dart DateTime"));
        }
        Ok(days * self.per_day())
    }

    /// Truncates a signed span toward zero. The calendar range applies only to instants.
    pub fn encode_duration(self, duration: Duration) -> Result<i64> {
        match self {
            Self::Microseconds => duration.num_microseconds(),
            Self::Milliseconds => duration.num_milliseconds(),
        }
    }

    /// Decodes a UTC instant and rejects values outside Dart's calendar range.
    pub fn decode_ticks(self, value: i64) -> Result<Ticks> {
        let units = self.check_timestamp(value)?;
        Ok(Ticks::from_unix_nanos(self.to_nanos(units)))
    }

    /// Decodes calendar fields on the UTC timeline.
    pub fn decode_civil(self, value: i64) -> Result<CivilDateTime> {
        self.decode_ticks(value)?.to_civil_utc()
    }

    /// Takes the UTC calendar date, flooring pre-epoch values to the prior day.
    pub fn decode_date(self, value: i64) -> Result<Date> {
        let days = self.check_timestamp(value)?.div_euclid(self.per_day());
        Ok(Date::from_days_since_epoch(days as i32))
    }

    /// Decodes a signed span. Every wire integer fits Tzcraft's nanosecond span.
    pub const fn decode_duration(self, value: i64) -> Duration {
        Duration::from_nanos(self.to_nanos(value))
    }

    const fn to_nanos(self, value: i64) -> i128 {
        value as i128 * self.nanos_per_unit() as i128
    }

    fn check_timestamp(self, value: i64) -> Result<i64> {
        let limit = DART_EPOCH_DAYS * self.per_day();
        if (-limit..=limit).contains(&value) {
            Ok(value)
        } else {
            Err(Error::out_of_range("Dart DateTime"))
        }
    }
}

/// Reads the platform wall clock as a Tzcraft instant.
/// Browser clocks have millisecond precision. Bare-metal callers provide their own clock.
#[cfg(feature = "wall-clock")]
pub fn utc_now() -> Result<Ticks> {
    #[cfg(not(target_family = "wasm"))]
    {
        Ticks::now()
    }
    #[cfg(target_family = "wasm")]
    {
        let value = js_sys::Date::now();
        let millis = value as i64;
        if millis as f64 != value {
            return Err(Error::invalid("invalid platform clock reading"));
        }
        TimeUnit::Milliseconds.decode_ticks(millis)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pre_epoch_instants_floor_but_spans_truncate() {
        for (unit, nanos) in [
            (TimeUnit::Microseconds, 1_000),
            (TimeUnit::Milliseconds, 1_000_000),
        ] {
            assert_eq!(unit.encode_ticks(Ticks::from_unix_nanos(-1)), Ok(-1));
            assert_eq!(unit.encode_duration(Duration::nanoseconds(-1)), Ok(0));
            for value in [i64::MIN, -1_000_001, -1, 0, 1, i64::MAX] {
                let (s, ns) = unit.split_timestamp(value);
                let ticks = Ticks::from_timestamp(s, ns).unwrap();
                assert_eq!(ticks.as_unix_nanos(), i128::from(value) * nanos);
                assert_eq!(
                    unit.decode_duration(value).as_nanos(),
                    i128::from(value) * nanos
                );
                assert_eq!(unit.encode_duration(unit.decode_duration(value)), Ok(value));
            }
            let previous_day = Date::from_ymd(1969, 12, 31).unwrap();
            assert_eq!(unit.decode_date(-1), Ok(previous_day));
            assert_eq!(unit.decode_civil(-1).unwrap().date(), previous_day);
            assert_eq!(unit.decode_ticks(-1), Ok(Ticks::from_unix_nanos(-nanos)));
        }
    }

    #[test]
    fn checks_calendar_limits_at_wire_precision() {
        for (unit, limit) in [
            (TimeUnit::Microseconds, 8_640_000_000_000_000_000),
            (TimeUnit::Milliseconds, 8_640_000_000_000_000),
        ] {
            for sign in [-1, 1] {
                let date = Date::from_days_since_epoch(sign * 100_000_000);
                assert_eq!(unit.encode_date(date), Ok(i64::from(sign) * limit));
                let edge = i64::from(sign) * limit;
                assert_eq!(unit.decode_date(edge), Ok(date));
                assert_eq!(unit.decode_civil(edge).unwrap().date(), date);
                let outside = i64::from(sign) * (limit + 1);
                assert!(unit.decode_ticks(outside).is_err());
                assert!(unit.decode_civil(outside).is_err());
                assert!(unit.decode_date(outside).is_err());
                assert!(
                    unit.encode_date(Date::from_days_since_epoch(sign * 100_000_001))
                        .is_err()
                );
                let (s, ns) = unit.split_timestamp(i64::from(sign) * (limit + 1));
                assert!(
                    unit.encode_ticks(Ticks::from_timestamp(s, ns).unwrap())
                        .is_err()
                );
            }
            assert!(unit.encode_ticks(Ticks::MIN).is_err());
            assert!(
                unit.encode_duration(Duration::from_nanos(i128::MAX))
                    .is_err()
            );
        }
        assert_eq!(
            TimeUnit::Microseconds.encode_duration(Duration::microseconds(i64::MIN)),
            Ok(i64::MIN)
        );
    }
}
