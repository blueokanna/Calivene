// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `enumeration.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

use crate::api::pseudo_manual::misc_example_twin_sync_sse::WeekdaysTwinSyncSse;
use log::info;

pub enum EnumSimpleTwinSyncSse {
    A,
    B,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_enum_simple_twin_sync_sse(arg: EnumSimpleTwinSyncSse) -> EnumSimpleTwinSyncSse {
    arg
}

pub enum EnumWithItemMixedTwinSyncSse {
    A,
    B(Vec<u8>),
    C { c_field: String },
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_enum_with_item_mixed_twin_sync_sse(
    arg: EnumWithItemMixedTwinSyncSse,
) -> EnumWithItemMixedTwinSyncSse {
    arg
}

pub enum EnumWithItemTupleTwinSyncSse {
    A(Vec<u8>),
    B(i32),
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_enum_with_item_tuple_twin_sync_sse(
    arg: EnumWithItemTupleTwinSyncSse,
) -> EnumWithItemTupleTwinSyncSse {
    arg
}

pub enum EnumWithItemStructTwinSyncSse {
    A { a_field: Vec<u8> },
    B { b_field: Vec<i32> },
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_enum_with_item_struct_twin_sync_sse(
    arg: EnumWithItemStructTwinSyncSse,
) -> EnumWithItemStructTwinSyncSse {
    arg
}

// #1674
pub enum EnumWithDiscriminantTwinSyncSse {
    OneHundred = 100,
    Fifty = 50,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_enum_with_discriminant_twin_sync_sse(
    arg: EnumWithDiscriminantTwinSyncSse,
) -> EnumWithDiscriminantTwinSyncSse {
    arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene:"))]
#[derive(Debug)]
pub struct NoteTwinSyncSse {
    #[cfg_attr(
        calivene_expand,
        allow(reason = r#"calivene: default = "WeekdaysTwinSyncSse.Sunday""#)
    )]
    pub day: Box<WeekdaysTwinSyncSse>,
    pub body: String,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn print_note_twin_sync_sse(note: NoteTwinSyncSse) -> Vec<u8> {
    info!("{:#?}", note);
    vec![1, 2, 3]
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_return_enum_twin_sync_sse(input: String) -> Option<WeekdaysTwinSyncSse> {
    match input.as_str() {
        "Monday" => Some(WeekdaysTwinSyncSse::Monday),
        "Tuesday" => Some(WeekdaysTwinSyncSse::Tuesday),
        "Wednesday" => Some(WeekdaysTwinSyncSse::Wednesday),
        "Thursday" => Some(WeekdaysTwinSyncSse::Thursday),
        "Friday" => Some(WeekdaysTwinSyncSse::Friday),
        "Saturday" => Some(WeekdaysTwinSyncSse::Saturday),
        "Sunday" => Some(WeekdaysTwinSyncSse::Sunday),
        _ => None,
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_enum_parameter_twin_sync_sse(weekday: WeekdaysTwinSyncSse) -> WeekdaysTwinSyncSse {
    info!("The weekday is {:?}", weekday);
    weekday
}

#[derive(Debug, Clone)]
pub enum SpeedTwinSyncSse {
    Unknown,
    GPS(f64),
}

#[derive(Debug, Clone)]
pub enum DistanceTwinSyncSse {
    Unknown,
    Map(f64),
}

#[derive(Debug, Clone)]
pub enum MeasureTwinSyncSse {
    Speed(Box<SpeedTwinSyncSse>),
    Distance(Box<DistanceTwinSyncSse>),
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn multiply_by_ten_twin_sync_sse(measure: MeasureTwinSyncSse) -> Option<MeasureTwinSyncSse> {
    match measure {
        MeasureTwinSyncSse::Speed(b) => match *b {
            SpeedTwinSyncSse::GPS(v) => Some(MeasureTwinSyncSse::Speed(Box::new(
                SpeedTwinSyncSse::GPS(v * 10.),
            ))),
            SpeedTwinSyncSse::Unknown => None,
        },
        MeasureTwinSyncSse::Distance(b) => match *b {
            DistanceTwinSyncSse::Map(v) => Some(MeasureTwinSyncSse::Distance(Box::new(
                DistanceTwinSyncSse::Map(v * 10.),
            ))),
            DistanceTwinSyncSse::Unknown => None,
        },
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene:"))]
#[derive(Debug)]
pub enum KitchenSinkTwinSyncSse {
    /// Comment on variant
    Empty,
    #[cfg_attr(calivene_expand, allow(reason = "calivene: unimpl_variant_attr"))]
    Primitives {
        /// Dart field comment
        #[cfg_attr(calivene_expand, allow(reason = "calivene: default = -1"))]
        int32: i32,
        float64: f64,
        boolean: bool,
    },
    Nested(
        i32,
        #[cfg_attr(
            calivene_expand,
            allow(reason = r#"calivene: default = "KitchenSinkTwinSyncSse.empty()""#)
        )]
        Box<KitchenSinkTwinSyncSse>,
    ),
    Optional(
        /// Comment on anonymous field
        #[cfg_attr(calivene_expand, allow(reason = "calivene: default = -1"))]
        Option<i32>,
        Option<i32>,
    ),
    Buffer(Vec<u8>),
    Enums(
        #[cfg_attr(
            calivene_expand,
            allow(reason = r#"calivene: default = "WeekdaysTwinSyncSse.Sunday""#)
        )]
        WeekdaysTwinSyncSse,
    ),
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_enum_struct_twin_sync_sse(val: KitchenSinkTwinSyncSse) -> KitchenSinkTwinSyncSse {
    use KitchenSinkTwinSyncSse::*;
    use WeekdaysTwinSyncSse::*;
    let inc = |x| x + 1;
    match val {
        Primitives {
            int32,
            float64,
            boolean,
        } => Primitives {
            int32: int32 + 1,
            float64: float64 + 1.,
            boolean: !boolean,
        },
        Nested(val, _nested) => Nested(inc(val), Box::new(KitchenSinkTwinSyncSse::Empty)),
        Optional(a, b) => Optional(a.map(inc), b.map(inc)),
        Buffer(mut buf) => {
            buf.push(1);
            Buffer(buf)
        }
        Enums(day) => Enums(match day {
            Monday => Tuesday,
            Tuesday => Wednesday,
            Wednesday => Thursday,
            Thursday => Friday,
            Friday => Saturday,
            Saturday => Sunday,
            Sunday => Monday,
        }),
        _ => val,
    }
}
