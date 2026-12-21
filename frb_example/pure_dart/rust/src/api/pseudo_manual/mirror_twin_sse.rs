// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `mirror.rs` by frb_internal
// Please do not modify manually, but modify the origin and re-run frb_internal generator

// Mirroring example:
// The goal of mirroring is to use external objects without needing to convert them with an intermediate type
// In this case, the struct ApplicationSettings is defined in another crate (called external-lib)

// To use an external type with mirroring, it MUST be imported publicly (aka. re-export)
use crate::auxiliary::sample_types::{MyEnum, MyStruct};
use crate::frb_generated::StreamSink;
pub use frb_example_pure_dart_example_external_lib::{
    ApplicationEnv, ApplicationEnvVar, ApplicationMessage, ApplicationMode, ApplicationSettings,
    HashMapValue, ListOfNestedRawStringMirrored, NestedRawStringMirrored, Numbers,
    RawStringEnumMirrored, RawStringMirrored, Sequences, StructWithHashMap,
};
use std::collections::{HashMap, HashSet};

// To mirror an external struct, you need to define a placeholder type with the same definition
#[cfg_attr(frb_expand, allow(reason = "frb: mirror(ApplicationSettings)"))]
pub struct _ApplicationSettingsTwinSse {
    pub name: String,
    pub version: String,
    pub mode: ApplicationMode,
    pub env: Box<ApplicationEnv>,
    pub env_optional: Option<ApplicationEnv>,
}

#[cfg_attr(frb_expand, allow(reason = "frb: mirror(ApplicationMode)"))]
pub enum _ApplicationModeTwinSse {
    Standalone,
    Embedded,
}

#[cfg_attr(frb_expand, allow(reason = "frb: mirror(ApplicationEnvVar)"))]
pub struct _ApplicationEnvVarTwinSse(pub String, pub bool);

#[cfg_attr(frb_expand, allow(reason = "frb: mirror(ApplicationEnv)"))]
pub struct _ApplicationEnvTwinSse {
    pub vars: Vec<ApplicationEnvVar>,
}

#[cfg_attr(frb_expand, allow(reason = "frb: mirror(HashMapValue)"))]
pub struct _HashMapValue {
    pub inner: String,
}

#[cfg_attr(frb_expand, allow(reason = "frb: mirror(StructWithHashMap)"))]
pub struct _StructWithHashMap {
    pub map: HashMap<String, HashMapValue>,
}

// This function can directly return an object of the external type ApplicationSettings because it has a mirror
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn get_app_settings_twin_sse() -> ApplicationSettings {
    frb_example_pure_dart_example_external_lib::get_app_settings()
}

// This function can return a Result, that includes an object of the external type ApplicationSettings because it has a mirror
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn get_fallible_app_settings_twin_sse() -> anyhow::Result<ApplicationSettings> {
    Ok(frb_example_pure_dart_example_external_lib::get_app_settings())
}

// Similarly, receiving an object from Dart works. Please note that the mirror definition must match entirely and the original struct must have all its fields public.
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn is_app_embedded_twin_sse(app_settings: ApplicationSettings) -> bool {
    // info!("env: {:?}", app_settings.env.vars);
    matches!(app_settings.mode, ApplicationMode::Embedded)
}

// use a stream of a mirrored type
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn app_settings_stream_twin_sse(sink: StreamSink<ApplicationSettings, calivene::SseCodec>) {
    let app_settings = frb_example_pure_dart_example_external_lib::get_app_settings();
    sink.add(app_settings).unwrap();
}

// use a stream of a vec of mirrored type
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn app_settings_vec_stream_twin_sse(
    sink: StreamSink<Vec<ApplicationSettings>, calivene::SseCodec>,
) {
    let app_settings = vec![
        frb_example_pure_dart_example_external_lib::get_app_settings(),
        frb_example_pure_dart_example_external_lib::get_app_settings(),
    ];
    sink.add(app_settings).unwrap();
}

pub struct MirrorStructTwinSse {
    pub a: ApplicationSettings,
    pub b: MyStruct,
    pub c: Vec<MyEnum>,
    pub d: Vec<ApplicationSettings>,
}

// use a Struct consisting of mirror types as argument to a Stream
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn mirror_struct_stream_twin_sse(sink: StreamSink<MirrorStructTwinSse, calivene::SseCodec>) {
    let val = MirrorStructTwinSse {
        a: frb_example_pure_dart_example_external_lib::get_app_settings(),
        b: MyStruct { content: true },
        c: vec![MyEnum::True, MyEnum::False],
        d: vec![
            frb_example_pure_dart_example_external_lib::get_app_settings(),
            frb_example_pure_dart_example_external_lib::get_app_settings(),
        ],
    };
    sink.add(val).unwrap();
}

// usa a tuple of Mirror types for a StreamSink
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn mirror_tuple_stream_twin_sse(
    sink: StreamSink<(ApplicationSettings, RawStringEnumMirrored), calivene::SseCodec>,
) {
    let tuple = (
        frb_example_pure_dart_example_external_lib::get_app_settings(),
        RawStringEnumMirrored::Raw(RawStringMirrored {
            value: String::from("test"),
            r#type: "".to_string(),
        }),
    );
    sink.add(tuple).unwrap();
}

#[cfg_attr(frb_expand, allow(reason = "frb: mirror(ApplicationMessage)"))]
pub enum _ApplicationMessageTwinSse {
    DisplayMessage(String),
    RenderPixel { x: i32, y: i32 },
    Exit,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn get_message_twin_sse() -> ApplicationMessage {
    frb_example_pure_dart_example_external_lib::poll_messages()[1].clone()
}

#[cfg_attr(frb_expand, allow(reason = "frb: mirror(Numbers, Sequences)"))]
pub struct _NumbersTwinSse(pub Vec<i32>);

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn repeat_number_twin_sse(num: i32, times: usize) -> Numbers {
    frb_example_pure_dart_example_external_lib::repeat_number(num, times)
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn repeat_sequence_twin_sse(seq: i32, times: usize) -> Sequences {
    frb_example_pure_dart_example_external_lib::repeat_sequences(seq, times)
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn first_number_twin_sse(nums: Numbers) -> Option<i32> {
    nums.0.first().copied()
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn first_sequence_twin_sse(seqs: Sequences) -> Option<i32> {
    seqs.0.first().copied()
}

#[cfg_attr(frb_expand, allow(reason = "frb: mirror(RawStringMirrored)"))]
pub struct _RawStringMirroredTwinSse {
    pub r#value: String,
    pub r#type: String,
}

#[cfg_attr(frb_expand, allow(reason = "frb: mirror(NestedRawStringMirrored)"))]
pub struct _NestedRawStringMirroredTwinSse {
    pub raw: RawStringMirrored,
}

#[cfg_attr(frb_expand, allow(reason = "frb: mirror(RawStringEnumMirrored)"))]
pub enum _RawStringEnumMirroredTwinSse {
    Raw(RawStringMirrored),
    Nested(NestedRawStringMirrored),
    ListOfNested(ListOfNestedRawStringMirrored),
}

#[cfg_attr(
    frb_expand,
    allow(reason = "frb: mirror(ListOfNestedRawStringMirrored)")
)]
pub struct _ListOfRawNestedStringMirroredTwinSse {
    pub raw: Vec<NestedRawStringMirrored>,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn test_raw_string_mirrored_twin_sse() -> RawStringMirrored {
    RawStringMirrored {
        r#value: "test".to_owned(),
        r#type: "".to_string(),
    }
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn test_nested_raw_string_mirrored_twin_sse() -> NestedRawStringMirrored {
    NestedRawStringMirrored {
        raw: RawStringMirrored {
            r#value: "test".to_owned(),
            r#type: "".to_string(),
        },
    }
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn test_raw_string_enum_mirrored_twin_sse(nested: bool) -> RawStringEnumMirrored {
    if nested {
        RawStringEnumMirrored::Nested(NestedRawStringMirrored {
            raw: RawStringMirrored {
                r#value: "test".to_owned(),
                r#type: "".to_string(),
            },
        })
    } else {
        RawStringEnumMirrored::Raw(RawStringMirrored {
            r#value: "test".to_owned(),
            r#type: "".to_string(),
        })
    }
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn test_list_of_raw_nested_string_mirrored_twin_sse() -> ListOfNestedRawStringMirrored {
    ListOfNestedRawStringMirrored {
        raw: vec![NestedRawStringMirrored {
            raw: RawStringMirrored {
                r#value: "test".to_owned(),
                r#type: "".to_string(),
            },
        }],
    }
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn test_fallible_of_raw_string_mirrored_twin_sse() -> anyhow::Result<Vec<RawStringMirrored>> {
    Ok(vec![RawStringMirrored {
        r#value: "test".to_owned(),
        r#type: "".to_string(),
    }])
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn test_list_of_nested_enums_mirrored_twin_sse() -> Vec<RawStringEnumMirrored> {
    vec![
        RawStringEnumMirrored::Nested(NestedRawStringMirrored {
            raw: RawStringMirrored {
                r#value: "test".to_owned(),
                r#type: "".to_string(),
            },
        }),
        RawStringEnumMirrored::Raw(RawStringMirrored {
            r#value: "test".to_owned(),
            r#type: "".to_string(),
        }),
    ]
}

// TODO rm (use the auto-generated sync code)
// #[cfg_attr(frb_expand, allow(reason = "frb: serialize"))] pub fn sync_return_mirror_twin_sse() -> SyncReturn<ApplicationSettings> {
//     SyncReturn(frb_example_pure_dart_example_external_lib::get_app_settings())
// }

pub struct AnotherTwinSse {
    pub a: String,
}

pub struct ContainsMirroredSubStructTwinSse {
    pub test: RawStringMirrored,
    pub test2: AnotherTwinSse,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn test_contains_mirrored_sub_struct_twin_sse() -> ContainsMirroredSubStructTwinSse {
    ContainsMirroredSubStructTwinSse {
        test: RawStringMirrored {
            r#value: "test".to_owned(),
            r#type: "".to_string(),
        },
        test2: AnotherTwinSse {
            a: "test".to_owned(),
        },
    }
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn test_hashmap_with_mirrored_value_twin_sse() -> StructWithHashMap {
    StructWithHashMap {
        map: {
            [(
                "key".to_owned(),
                HashMapValue {
                    inner: "value".to_owned(),
                },
            )]
            .into()
        },
    }
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn mirror_enum_stream_twin_sse(sink: StreamSink<ApplicationMode, calivene::SseCodec>) {
    sink.add(ApplicationMode::Embedded).unwrap();
    sink.add(ApplicationMode::Standalone).unwrap();
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn mirror_option_enum_stream_twin_sse(
    sink: StreamSink<Option<ApplicationMode>, calivene::SseCodec>,
) {
    sink.add(Some(ApplicationMode::Embedded)).unwrap();
    sink.add(None).unwrap();
    sink.add(Some(ApplicationMode::Standalone)).unwrap();
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn mirror_vec_enum_stream_twin_sse(sink: StreamSink<Vec<ApplicationMode>, calivene::SseCodec>) {
    sink.add(vec![ApplicationMode::Embedded]).unwrap();
    sink.add(vec![ApplicationMode::Standalone]).unwrap();
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn mirror_map_enum_stream_twin_sse(
    sink: StreamSink<HashMap<u8, ApplicationMode>, calivene::SseCodec>,
) {
    sink.add(HashMap::from([
        (0, ApplicationMode::Embedded),
        (1, ApplicationMode::Standalone),
    ]))
    .unwrap();
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn mirror_set_enum_stream_twin_sse(
    sink: StreamSink<HashSet<ApplicationMode>, calivene::SseCodec>,
) {
    sink.add(HashSet::from([
        ApplicationMode::Embedded,
        ApplicationMode::Standalone,
    ]))
    .unwrap();
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn mirror_array_enum_stream_twin_sse(
    sink: StreamSink<[ApplicationMode; 2], calivene::SseCodec>,
) {
    sink.add([ApplicationMode::Embedded, ApplicationMode::Standalone])
        .unwrap();
}
