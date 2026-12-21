// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `enumeration.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

use crate::api::pseudo_manual::misc_example_twin_sse::WeekdaysTwinSse;
use log::info;

pub enum EnumSimpleTwinSse {
    A,
    B,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn func_enum_simple_twin_sse(arg: EnumSimpleTwinSse) -> EnumSimpleTwinSse {
    arg
}

pub enum EnumWithItemMixedTwinSse {
    A,
    B(Vec<u8>),
    C { c_field: String },
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn func_enum_with_item_mixed_twin_sse(
    arg: EnumWithItemMixedTwinSse,
) -> EnumWithItemMixedTwinSse {
    arg
}

pub enum EnumWithItemTupleTwinSse {
    A(Vec<u8>),
    B(i32),
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn func_enum_with_item_tuple_twin_sse(
    arg: EnumWithItemTupleTwinSse,
) -> EnumWithItemTupleTwinSse {
    arg
}

pub enum EnumWithItemStructTwinSse {
    A { a_field: Vec<u8> },
    B { b_field: Vec<i32> },
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn func_enum_with_item_struct_twin_sse(
    arg: EnumWithItemStructTwinSse,
) -> EnumWithItemStructTwinSse {
    arg
}

// #1674
pub enum EnumWithDiscriminantTwinSse {
    OneHundred = 100,
    Fifty = 50,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn func_enum_with_discriminant_twin_sse(
    arg: EnumWithDiscriminantTwinSse,
) -> EnumWithDiscriminantTwinSse {
    arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene:"))]
#[derive(Debug)]
pub struct NoteTwinSse {
    #[cfg_attr(
        calivene_expand,
        allow(reason = r#"calivene: default = "WeekdaysTwinSse.Sunday""#)
    )]
    pub day: Box<WeekdaysTwinSse>,
    pub body: String,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn print_note_twin_sse(note: NoteTwinSse) -> Vec<u8> {
    info!("{:#?}", note);
    vec![1, 2, 3]
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn handle_return_enum_twin_sse(input: String) -> Option<WeekdaysTwinSse> {
    match input.as_str() {
        "Monday" => Some(WeekdaysTwinSse::Monday),
        "Tuesday" => Some(WeekdaysTwinSse::Tuesday),
        "Wednesday" => Some(WeekdaysTwinSse::Wednesday),
        "Thursday" => Some(WeekdaysTwinSse::Thursday),
        "Friday" => Some(WeekdaysTwinSse::Friday),
        "Saturday" => Some(WeekdaysTwinSse::Saturday),
        "Sunday" => Some(WeekdaysTwinSse::Sunday),
        _ => None,
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn handle_enum_parameter_twin_sse(weekday: WeekdaysTwinSse) -> WeekdaysTwinSse {
    info!("The weekday is {:?}", weekday);
    weekday
}

#[derive(Debug, Clone)]
pub enum SpeedTwinSse {
    Unknown,
    GPS(f64),
}

#[derive(Debug, Clone)]
pub enum DistanceTwinSse {
    Unknown,
    Map(f64),
}

#[derive(Debug, Clone)]
pub enum MeasureTwinSse {
    Speed(Box<SpeedTwinSse>),
    Distance(Box<DistanceTwinSse>),
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn multiply_by_ten_twin_sse(measure: MeasureTwinSse) -> Option<MeasureTwinSse> {
    match measure {
        MeasureTwinSse::Speed(b) => match *b {
            SpeedTwinSse::GPS(v) => {
                Some(MeasureTwinSse::Speed(Box::new(SpeedTwinSse::GPS(v * 10.))))
            }
            SpeedTwinSse::Unknown => None,
        },
        MeasureTwinSse::Distance(b) => match *b {
            DistanceTwinSse::Map(v) => Some(MeasureTwinSse::Distance(Box::new(
                DistanceTwinSse::Map(v * 10.),
            ))),
            DistanceTwinSse::Unknown => None,
        },
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene:"))]
#[derive(Debug)]
pub enum KitchenSinkTwinSse {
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
            allow(reason = r#"calivene: default = "KitchenSinkTwinSse.empty()""#)
        )]
        Box<KitchenSinkTwinSse>,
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
            allow(reason = r#"calivene: default = "WeekdaysTwinSse.Sunday""#)
        )]
        WeekdaysTwinSse,
    ),
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn handle_enum_struct_twin_sse(val: KitchenSinkTwinSse) -> KitchenSinkTwinSse {
    use KitchenSinkTwinSse::*;
    use WeekdaysTwinSse::*;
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
        Nested(val, _nested) => Nested(inc(val), Box::new(KitchenSinkTwinSse::Empty)),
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
