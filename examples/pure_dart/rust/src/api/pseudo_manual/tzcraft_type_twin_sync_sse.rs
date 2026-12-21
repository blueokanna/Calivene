// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `tzcraft_type.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

use calivene::tzcraft;

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn datetime_utc_twin_sync_sse(d: tzcraft::Ticks) -> tzcraft::Ticks {
    let civil = d.to_civil_utc().unwrap();
    assert_sample_date(civil.date());
    assert_sample_time(civil.time());
    d
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn datetime_local_twin_sync_sse(d: tzcraft::Ticks) -> tzcraft::Ticks {
    d
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn naivedate_twin_sync_sse(d: tzcraft::Date) -> tzcraft::Date {
    assert_sample_date(d);
    d
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn naivedatetime_twin_sync_sse(d: tzcraft::CivilDateTime) -> tzcraft::CivilDateTime {
    assert_sample_date(d.date());
    assert_sample_time(d.time());
    d
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn optional_empty_datetime_utc_twin_sync_sse(
    d: Option<tzcraft::Ticks>,
) -> Option<tzcraft::Ticks> {
    assert_eq!(d, None);
    d
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn duration_twin_sync_sse(d: tzcraft::Duration) -> tzcraft::Duration {
    assert_eq!(d.num_hours().unwrap(), 4);
    d
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_timestamps_twin_sync_sse(
    timestamps: Vec<tzcraft::CivilDateTime>,
    epoch: tzcraft::CivilDateTime,
) -> Vec<tzcraft::Duration> {
    let epoch = epoch.to_ticks_utc().unwrap();
    timestamps
        .into_iter()
        .map(|ts| epoch.duration_since(ts.to_ticks_utc().unwrap()))
        .collect()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_durations_twin_sync_sse(
    durations: Vec<tzcraft::Duration>,
    since: tzcraft::Ticks,
) -> Vec<tzcraft::Ticks> {
    durations
        .into_iter()
        .map(|duration| since.checked_sub(duration).unwrap())
        .collect()
}

pub struct TestTzcraftTwinSyncSse {
    pub dt: Option<tzcraft::Ticks>,
    pub dt2: Option<tzcraft::CivilDateTime>,
    pub da: Option<tzcraft::Date>,
    pub du: Option<tzcraft::Duration>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn test_tzcraft_twin_sync_sse() -> TestTzcraftTwinSyncSse {
    test_time(1631297333, 1631297333)
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn test_precise_tzcraft_twin_sync_sse() -> TestTzcraftTwinSyncSse {
    test_time(1014466435, -5362715015)
}

pub struct FeatureTzcraftTwinSyncSse {
    pub utc: tzcraft::Ticks,
    pub local: tzcraft::Ticks,
    pub duration: tzcraft::Duration,
    pub naive_date: tzcraft::Date,
    pub naive_date_time: tzcraft::CivilDateTime,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn how_long_does_it_take_twin_sync_sse(
    mine: FeatureTzcraftTwinSyncSse,
) -> anyhow::Result<tzcraft::Duration> {
    #[cfg(not(target_family = "wasm"))]
    let now = tzcraft::Ticks::from_timestamp_nanos(
        std::time::UNIX_EPOCH.elapsed()?.as_nanos().try_into()?,
    );
    #[cfg(target_family = "wasm")]
    let now =
        tzcraft::Ticks::from_timestamp_millis(calivene::for_generated::js_sys::Date::now() as i64)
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

fn test_time(utc_seconds: i64, civil_seconds: i64) -> TestTzcraftTwinSyncSse {
    let civil = tzcraft::CivilDateTime::from_timestamp(civil_seconds, 0).unwrap();
    TestTzcraftTwinSyncSse {
        dt: Some(tzcraft::Ticks::from_timestamp(utc_seconds, 0).unwrap()),
        dt2: Some(civil),
        da: Some(civil.date()),
        du: Some(tzcraft::Duration::hours(4)),
    }
}
