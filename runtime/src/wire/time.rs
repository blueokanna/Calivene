use tzcraft::{CivilDateTime, Date, Duration, Error, Result, Ticks};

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

    /// Splits even pre-epoch timestamps into whole seconds and nonnegative nanoseconds.
    pub const fn split_timestamp(self, value: i64) -> (i64, u32) {
        let scale = self.per_second();
        let nanos = value.rem_euclid(scale) * (1_000_000_000 / scale);
        (value.div_euclid(scale), nanos as u32)
    }

    /// Floors an instant to wire precision and checks Dart's inclusive ±100,000,000-day range.
    pub fn encode_ticks(self, ticks: Ticks) -> Result<i64> {
        let value = match self {
            Self::Microseconds => ticks.timestamp_micros()?,
            Self::Milliseconds => ticks.timestamp_millis()?,
        };
        let limit = 100_000_000 * 86_400 * self.per_second();
        if !(-limit..=limit).contains(&value) {
            return Err(Error::out_of_range("Dart DateTime"));
        }
        Ok(value)
    }

    /// Treats civil fields as UTC, without consulting a local time zone.
    pub fn encode_civil(self, civil: CivilDateTime) -> Result<i64> {
        self.encode_ticks(civil.to_ticks_utc()?)
    }

    /// Converts a date at UTC midnight.
    pub fn encode_date(self, date: Date) -> Result<i64> {
        self.encode_civil(date.and_hms(0, 0, 0)?)
    }

    /// Truncates a signed span toward zero. The calendar range applies only to instants.
    pub fn encode_duration(self, duration: Duration) -> Result<i64> {
        match self {
            Self::Microseconds => duration.num_microseconds(),
            Self::Milliseconds => duration.num_milliseconds(),
        }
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
            }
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
