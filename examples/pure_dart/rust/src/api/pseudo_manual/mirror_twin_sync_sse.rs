// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `mirror.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// Mirroring example:
// The goal of mirroring is to use external objects without needing to convert them with an intermediate type
// In this case, the struct ApplicationSettings is defined in another crate (called external-lib)

// To use an external type with mirroring, it MUST be imported publicly (aka. re-export)
use crate::auxiliary::sample_types::{MyEnum, MyStruct};
use crate::calivene_generated::StreamSink;
pub use calivene_example_pure_dart_example_external_lib::{
    ApplicationEnv, ApplicationEnvVar, ApplicationMessage, ApplicationMode, ApplicationSettings,
    HashMapValue, ListOfNestedRawStringMirrored, NestedRawStringMirrored, Numbers,
    RawStringEnumMirrored, RawStringMirrored, Sequences, StructWithHashMap,
};
use std::collections::{HashMap, HashSet};

// To mirror an external struct, you need to define a placeholder type with the same definition
#[cfg_attr(
    calivene_expand,
    allow(reason = "calivene: mirror(ApplicationSettings)")
)]
pub struct _ApplicationSettingsTwinSyncSse {
    pub name: String,
    pub version: String,
    pub mode: ApplicationMode,
    pub env: Box<ApplicationEnv>,
    pub env_optional: Option<ApplicationEnv>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: mirror(ApplicationMode)"))]
pub enum _ApplicationModeTwinSyncSse {
    Standalone,
    Embedded,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: mirror(ApplicationEnvVar)"))]
pub struct _ApplicationEnvVarTwinSyncSse(pub String, pub bool);

#[cfg_attr(calivene_expand, allow(reason = "calivene: mirror(ApplicationEnv)"))]
pub struct _ApplicationEnvTwinSyncSse {
    pub vars: Vec<ApplicationEnvVar>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: mirror(HashMapValue)"))]
pub struct _HashMapValue {
    pub inner: String,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: mirror(StructWithHashMap)"))]
pub struct _StructWithHashMap {
    pub map: HashMap<String, HashMapValue>,
}

// This function can directly return an object of the external type ApplicationSettings because it has a mirror
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn get_app_settings_twin_sync_sse() -> ApplicationSettings {
    calivene_example_pure_dart_example_external_lib::get_app_settings()
}

// This function can return a Result, that includes an object of the external type ApplicationSettings because it has a mirror
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn get_fallible_app_settings_twin_sync_sse() -> anyhow::Result<ApplicationSettings> {
    Ok(calivene_example_pure_dart_example_external_lib::get_app_settings())
}

// Similarly, receiving an object from Dart works. Please note that the mirror definition must match entirely and the original struct must have all its fields public.
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn is_app_embedded_twin_sync_sse(app_settings: ApplicationSettings) -> bool {
    // info!("env: {:?}", app_settings.env.vars);
    matches!(app_settings.mode, ApplicationMode::Embedded)
}

// use a stream of a mirrored type
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn app_settings_stream_twin_sync_sse(
    sink: StreamSink<ApplicationSettings, calivene::SseCodec>,
) {
    let app_settings = calivene_example_pure_dart_example_external_lib::get_app_settings();
    sink.add(app_settings).unwrap();
}

// use a stream of a vec of mirrored type
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn app_settings_vec_stream_twin_sync_sse(
    sink: StreamSink<Vec<ApplicationSettings>, calivene::SseCodec>,
) {
    let app_settings = vec![
        calivene_example_pure_dart_example_external_lib::get_app_settings(),
        calivene_example_pure_dart_example_external_lib::get_app_settings(),
    ];
    sink.add(app_settings).unwrap();
}

pub struct MirrorStructTwinSyncSse {
    pub a: ApplicationSettings,
    pub b: MyStruct,
    pub c: Vec<MyEnum>,
    pub d: Vec<ApplicationSettings>,
}

// use a Struct consisting of mirror types as argument to a Stream
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn mirror_struct_stream_twin_sync_sse(
    sink: StreamSink<MirrorStructTwinSyncSse, calivene::SseCodec>,
) {
    let val = MirrorStructTwinSyncSse {
        a: calivene_example_pure_dart_example_external_lib::get_app_settings(),
        b: MyStruct { content: true },
        c: vec![MyEnum::True, MyEnum::False],
        d: vec![
            calivene_example_pure_dart_example_external_lib::get_app_settings(),
            calivene_example_pure_dart_example_external_lib::get_app_settings(),
        ],
    };
    sink.add(val).unwrap();
}

// usa a tuple of Mirror types for a StreamSink
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn mirror_tuple_stream_twin_sync_sse(
    sink: StreamSink<(ApplicationSettings, RawStringEnumMirrored), calivene::SseCodec>,
) {
    let tuple = (
        calivene_example_pure_dart_example_external_lib::get_app_settings(),
        RawStringEnumMirrored::Raw(RawStringMirrored {
            value: String::from("test"),
            r#type: "".to_string(),
        }),
    );
    sink.add(tuple).unwrap();
}

#[cfg_attr(
    calivene_expand,
    allow(reason = "calivene: mirror(ApplicationMessage)")
)]
pub enum _ApplicationMessageTwinSyncSse {
    DisplayMessage(String),
    RenderPixel { x: i32, y: i32 },
    Exit,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn get_message_twin_sync_sse() -> ApplicationMessage {
    calivene_example_pure_dart_example_external_lib::poll_messages()[1].clone()
}

#[cfg_attr(
    calivene_expand,
    allow(reason = "calivene: mirror(Numbers, Sequences)")
)]
pub struct _NumbersTwinSyncSse(pub Vec<i32>);

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn repeat_number_twin_sync_sse(num: i32, times: usize) -> Numbers {
    calivene_example_pure_dart_example_external_lib::repeat_number(num, times)
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn repeat_sequence_twin_sync_sse(seq: i32, times: usize) -> Sequences {
    calivene_example_pure_dart_example_external_lib::repeat_sequences(seq, times)
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn first_number_twin_sync_sse(nums: Numbers) -> Option<i32> {
    nums.0.first().copied()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn first_sequence_twin_sync_sse(seqs: Sequences) -> Option<i32> {
    seqs.0.first().copied()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: mirror(RawStringMirrored)"))]
pub struct _RawStringMirroredTwinSyncSse {
    pub r#value: String,
    pub r#type: String,
}

#[cfg_attr(
    calivene_expand,
    allow(reason = "calivene: mirror(NestedRawStringMirrored)")
)]
pub struct _NestedRawStringMirroredTwinSyncSse {
    pub raw: RawStringMirrored,
}

#[cfg_attr(
    calivene_expand,
    allow(reason = "calivene: mirror(RawStringEnumMirrored)")
)]
pub enum _RawStringEnumMirroredTwinSyncSse {
    Raw(RawStringMirrored),
    Nested(NestedRawStringMirrored),
    ListOfNested(ListOfNestedRawStringMirrored),
}

#[cfg_attr(
    calivene_expand,
    allow(reason = "calivene: mirror(ListOfNestedRawStringMirrored)")
)]
pub struct _ListOfRawNestedStringMirroredTwinSyncSse {
    pub raw: Vec<NestedRawStringMirrored>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn test_raw_string_mirrored_twin_sync_sse() -> RawStringMirrored {
    RawStringMirrored {
        r#value: "test".to_owned(),
        r#type: "".to_string(),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn test_nested_raw_string_mirrored_twin_sync_sse() -> NestedRawStringMirrored {
    NestedRawStringMirrored {
        raw: RawStringMirrored {
            r#value: "test".to_owned(),
            r#type: "".to_string(),
        },
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn test_raw_string_enum_mirrored_twin_sync_sse(nested: bool) -> RawStringEnumMirrored {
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

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn test_list_of_raw_nested_string_mirrored_twin_sync_sse() -> ListOfNestedRawStringMirrored {
    ListOfNestedRawStringMirrored {
        raw: vec![NestedRawStringMirrored {
            raw: RawStringMirrored {
                r#value: "test".to_owned(),
                r#type: "".to_string(),
            },
        }],
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn test_fallible_of_raw_string_mirrored_twin_sync_sse() -> anyhow::Result<Vec<RawStringMirrored>>
{
    Ok(vec![RawStringMirrored {
        r#value: "test".to_owned(),
        r#type: "".to_string(),
    }])
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn test_list_of_nested_enums_mirrored_twin_sync_sse() -> Vec<RawStringEnumMirrored> {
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
// #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))] pub fn sync_return_mirror_twin_sync_sse() -> SyncReturn<ApplicationSettings> {
//     SyncReturn(calivene_example_pure_dart_example_external_lib::get_app_settings())
// }

pub struct AnotherTwinSyncSse {
    pub a: String,
}

pub struct ContainsMirroredSubStructTwinSyncSse {
    pub test: RawStringMirrored,
    pub test2: AnotherTwinSyncSse,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn test_contains_mirrored_sub_struct_twin_sync_sse() -> ContainsMirroredSubStructTwinSyncSse {
    ContainsMirroredSubStructTwinSyncSse {
        test: RawStringMirrored {
            r#value: "test".to_owned(),
            r#type: "".to_string(),
        },
        test2: AnotherTwinSyncSse {
            a: "test".to_owned(),
        },
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn test_hashmap_with_mirrored_value_twin_sync_sse() -> StructWithHashMap {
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

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn mirror_enum_stream_twin_sync_sse(sink: StreamSink<ApplicationMode, calivene::SseCodec>) {
    sink.add(ApplicationMode::Embedded).unwrap();
    sink.add(ApplicationMode::Standalone).unwrap();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn mirror_option_enum_stream_twin_sync_sse(
    sink: StreamSink<Option<ApplicationMode>, calivene::SseCodec>,
) {
    sink.add(Some(ApplicationMode::Embedded)).unwrap();
    sink.add(None).unwrap();
    sink.add(Some(ApplicationMode::Standalone)).unwrap();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn mirror_vec_enum_stream_twin_sync_sse(
    sink: StreamSink<Vec<ApplicationMode>, calivene::SseCodec>,
) {
    sink.add(vec![ApplicationMode::Embedded]).unwrap();
    sink.add(vec![ApplicationMode::Standalone]).unwrap();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn mirror_map_enum_stream_twin_sync_sse(
    sink: StreamSink<HashMap<u8, ApplicationMode>, calivene::SseCodec>,
) {
    sink.add(HashMap::from([
        (0, ApplicationMode::Embedded),
        (1, ApplicationMode::Standalone),
    ]))
    .unwrap();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn mirror_set_enum_stream_twin_sync_sse(
    sink: StreamSink<HashSet<ApplicationMode>, calivene::SseCodec>,
) {
    sink.add(HashSet::from([
        ApplicationMode::Embedded,
        ApplicationMode::Standalone,
    ]))
    .unwrap();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn mirror_array_enum_stream_twin_sync_sse(
    sink: StreamSink<[ApplicationMode; 2], calivene::SseCodec>,
) {
    sink.add([ApplicationMode::Embedded, ApplicationMode::Standalone])
        .unwrap();
}
