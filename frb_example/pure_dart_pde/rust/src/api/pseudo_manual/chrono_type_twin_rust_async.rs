// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `chrono_type.rs` by frb_internal
// Please do not modify manually, but modify the origin and re-run frb_internal generator

// AUTO-GENERATED FROM frb_example/pure_dart, DO NOT EDIT

use flutter_rust_bridge::tzcraft;

pub async fn datetime_utc_twin_rust_async(d: tzcraft::Ticks) -> tzcraft::Ticks {
    let civil = d.to_civil_utc().unwrap();
    assert_sample_date(civil.date());
    assert_sample_time(civil.time());
    d
}

pub async fn datetime_local_twin_rust_async(d: tzcraft::Ticks) -> tzcraft::Ticks {
    d
}

pub async fn naivedate_twin_rust_async(d: tzcraft::Date) -> tzcraft::Date {
    assert_sample_date(d);
    d
}

pub async fn naivedatetime_twin_rust_async(d: tzcraft::CivilDateTime) -> tzcraft::CivilDateTime {
    assert_sample_date(d.date());
    assert_sample_time(d.time());
    d
}

pub async fn optional_empty_datetime_utc_twin_rust_async(
    d: Option<tzcraft::Ticks>,
) -> Option<tzcraft::Ticks> {
    assert_eq!(d, None);
    d
}

pub async fn duration_twin_rust_async(d: tzcraft::Duration) -> tzcraft::Duration {
    assert_eq!(d.num_hours().unwrap(), 4);
    d
}

pub async fn handle_timestamps_twin_rust_async(
    timestamps: Vec<tzcraft::CivilDateTime>,
    epoch: tzcraft::CivilDateTime,
) -> Vec<tzcraft::Duration> {
    let epoch = epoch.to_ticks_utc().unwrap();
    timestamps
        .into_iter()
        .map(|ts| epoch.duration_since(ts.to_ticks_utc().unwrap()))
        .collect()
}

pub async fn handle_durations_twin_rust_async(
    durations: Vec<tzcraft::Duration>,
    since: tzcraft::Ticks,
) -> Vec<tzcraft::Ticks> {
    durations
        .into_iter()
        .map(|duration| since.checked_sub(duration).unwrap())
        .collect()
}

pub struct TestChronoTwinRustAsync {
    pub dt: Option<tzcraft::Ticks>,
    pub dt2: Option<tzcraft::CivilDateTime>,
    pub da: Option<tzcraft::Date>,
    pub du: Option<tzcraft::Duration>,
}

pub async fn test_chrono_twin_rust_async() -> TestChronoTwinRustAsync {
    test_time(1631297333, 1631297333)
}

pub async fn test_precise_chrono_twin_rust_async() -> TestChronoTwinRustAsync {
    test_time(1014466435, -5362715015)
}

pub struct FeatureChronoTwinRustAsync {
    pub utc: tzcraft::Ticks,
    pub local: tzcraft::Ticks,
    pub duration: tzcraft::Duration,
    pub naive_date: tzcraft::Date,
    pub naive_date_time: tzcraft::CivilDateTime,
}

pub async fn how_long_does_it_take_twin_rust_async(
    mine: FeatureChronoTwinRustAsync,
) -> anyhow::Result<tzcraft::Duration> {
    #[cfg(not(target_family = "wasm"))]
    let now = tzcraft::Ticks::from_timestamp_nanos(
        std::time::UNIX_EPOCH.elapsed()?.as_nanos().try_into()?,
    );
    #[cfg(target_family = "wasm")]
    let now = tzcraft::Ticks::from_timestamp_millis(
        flutter_rust_bridge::for_generated::js_sys::Date::now() as i64,
    )
    .unwrap();
    assert_eq!(mine.duration.num_hours().unwrap(), 4);
    assert_sample_date(mine.naive_date);
    assert_sample_date(mine.naive_date_time.date());
    assert_sample_time(mine.naive_date_time.time());
    Ok(now.duration_since(mine.utc))
}

fn assert_sample_date(date: tzcraft::Date) {
    assert_eq!(date, tzcraft::Date::from_ymd(2022, 9, 10).unwrap());
}

fn assert_sample_time(time: tzcraft::TimeOfDay) {
    assert_eq!((time.hour(), time.minute(), time.second()), (20, 48, 53));
    assert_eq!(time.nanosecond(), 123_000_000);
}

fn test_time(utc_seconds: i64, civil_seconds: i64) -> TestChronoTwinRustAsync {
    let civil = tzcraft::CivilDateTime::from_timestamp(civil_seconds, 0).unwrap();
    TestChronoTwinRustAsync {
        dt: Some(tzcraft::Ticks::from_timestamp(utc_seconds, 0).unwrap()),
        dt2: Some(civil),
        da: Some(civil.date()),
        du: Some(tzcraft::Duration::hours(4)),
    }
}
