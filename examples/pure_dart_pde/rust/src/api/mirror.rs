// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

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
pub struct _ApplicationSettingsTwinNormal {
    pub name: String,
    pub version: String,
    pub mode: ApplicationMode,
    pub env: Box<ApplicationEnv>,
    pub env_optional: Option<ApplicationEnv>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: mirror(ApplicationMode)"))]
pub enum _ApplicationModeTwinNormal {
    Standalone,
    Embedded,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: mirror(ApplicationEnvVar)"))]
pub struct _ApplicationEnvVarTwinNormal(pub String, pub bool);

#[cfg_attr(calivene_expand, allow(reason = "calivene: mirror(ApplicationEnv)"))]
pub struct _ApplicationEnvTwinNormal {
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
pub fn get_app_settings_twin_normal() -> ApplicationSettings {
    calivene_example_pure_dart_example_external_lib::get_app_settings()
}

// This function can return a Result, that includes an object of the external type ApplicationSettings because it has a mirror
pub fn get_fallible_app_settings_twin_normal() -> anyhow::Result<ApplicationSettings> {
    Ok(calivene_example_pure_dart_example_external_lib::get_app_settings())
}

// Similarly, receiving an object from Dart works. Please note that the mirror definition must match entirely and the original struct must have all its fields public.
pub fn is_app_embedded_twin_normal(app_settings: ApplicationSettings) -> bool {
    // info!("env: {:?}", app_settings.env.vars);
    matches!(app_settings.mode, ApplicationMode::Embedded)
}

// use a stream of a mirrored type
pub fn app_settings_stream_twin_normal(sink: StreamSink<ApplicationSettings>) {
    let app_settings = calivene_example_pure_dart_example_external_lib::get_app_settings();
    sink.add(app_settings).unwrap();
}

// use a stream of a vec of mirrored type
pub fn app_settings_vec_stream_twin_normal(sink: StreamSink<Vec<ApplicationSettings>>) {
    let app_settings = vec![
        calivene_example_pure_dart_example_external_lib::get_app_settings(),
        calivene_example_pure_dart_example_external_lib::get_app_settings(),
    ];
    sink.add(app_settings).unwrap();
}

pub struct MirrorStructTwinNormal {
    pub a: ApplicationSettings,
    pub b: MyStruct,
    pub c: Vec<MyEnum>,
    pub d: Vec<ApplicationSettings>,
}

// use a Struct consisting of mirror types as argument to a Stream
pub fn mirror_struct_stream_twin_normal(sink: StreamSink<MirrorStructTwinNormal>) {
    let val = MirrorStructTwinNormal {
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
pub fn mirror_tuple_stream_twin_normal(
    sink: StreamSink<(ApplicationSettings, RawStringEnumMirrored)>,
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
pub enum _ApplicationMessageTwinNormal {
    DisplayMessage(String),
    RenderPixel { x: i32, y: i32 },
    Exit,
}

pub fn get_message_twin_normal() -> ApplicationMessage {
    calivene_example_pure_dart_example_external_lib::poll_messages()[1].clone()
}

#[cfg_attr(
    calivene_expand,
    allow(reason = "calivene: mirror(Numbers, Sequences)")
)]
pub struct _NumbersTwinNormal(pub Vec<i32>);

pub fn repeat_number_twin_normal(num: i32, times: usize) -> Numbers {
    calivene_example_pure_dart_example_external_lib::repeat_number(num, times)
}

pub fn repeat_sequence_twin_normal(seq: i32, times: usize) -> Sequences {
    calivene_example_pure_dart_example_external_lib::repeat_sequences(seq, times)
}

pub fn first_number_twin_normal(nums: Numbers) -> Option<i32> {
    nums.0.first().copied()
}

pub fn first_sequence_twin_normal(seqs: Sequences) -> Option<i32> {
    seqs.0.first().copied()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: mirror(RawStringMirrored)"))]
pub struct _RawStringMirroredTwinNormal {
    pub r#value: String,
    pub r#type: String,
}

#[cfg_attr(
    calivene_expand,
    allow(reason = "calivene: mirror(NestedRawStringMirrored)")
)]
pub struct _NestedRawStringMirroredTwinNormal {
    pub raw: RawStringMirrored,
}

#[cfg_attr(
    calivene_expand,
    allow(reason = "calivene: mirror(RawStringEnumMirrored)")
)]
pub enum _RawStringEnumMirroredTwinNormal {
    Raw(RawStringMirrored),
    Nested(NestedRawStringMirrored),
    ListOfNested(ListOfNestedRawStringMirrored),
}

#[cfg_attr(
    calivene_expand,
    allow(reason = "calivene: mirror(ListOfNestedRawStringMirrored)")
)]
pub struct _ListOfRawNestedStringMirroredTwinNormal {
    pub raw: Vec<NestedRawStringMirrored>,
}

pub fn test_raw_string_mirrored_twin_normal() -> RawStringMirrored {
    RawStringMirrored {
        r#value: "test".to_owned(),
        r#type: "".to_string(),
    }
}

pub fn test_nested_raw_string_mirrored_twin_normal() -> NestedRawStringMirrored {
    NestedRawStringMirrored {
        raw: RawStringMirrored {
            r#value: "test".to_owned(),
            r#type: "".to_string(),
        },
    }
}

pub fn test_raw_string_enum_mirrored_twin_normal(nested: bool) -> RawStringEnumMirrored {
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

pub fn test_list_of_raw_nested_string_mirrored_twin_normal() -> ListOfNestedRawStringMirrored {
    ListOfNestedRawStringMirrored {
        raw: vec![NestedRawStringMirrored {
            raw: RawStringMirrored {
                r#value: "test".to_owned(),
                r#type: "".to_string(),
            },
        }],
    }
}

pub fn test_fallible_of_raw_string_mirrored_twin_normal() -> anyhow::Result<Vec<RawStringMirrored>>
{
    Ok(vec![RawStringMirrored {
        r#value: "test".to_owned(),
        r#type: "".to_string(),
    }])
}

pub fn test_list_of_nested_enums_mirrored_twin_normal() -> Vec<RawStringEnumMirrored> {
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
// pub fn sync_return_mirror_twin_normal() -> SyncReturn<ApplicationSettings> {
//     SyncReturn(calivene_example_pure_dart_example_external_lib::get_app_settings())
// }

pub struct AnotherTwinNormal {
    pub a: String,
}

pub struct ContainsMirroredSubStructTwinNormal {
    pub test: RawStringMirrored,
    pub test2: AnotherTwinNormal,
}

pub fn test_contains_mirrored_sub_struct_twin_normal() -> ContainsMirroredSubStructTwinNormal {
    ContainsMirroredSubStructTwinNormal {
        test: RawStringMirrored {
            r#value: "test".to_owned(),
            r#type: "".to_string(),
        },
        test2: AnotherTwinNormal {
            a: "test".to_owned(),
        },
    }
}

pub fn test_hashmap_with_mirrored_value_twin_normal() -> StructWithHashMap {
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

pub fn mirror_enum_stream_twin_normal(sink: StreamSink<ApplicationMode>) {
    sink.add(ApplicationMode::Embedded).unwrap();
    sink.add(ApplicationMode::Standalone).unwrap();
}

pub fn mirror_option_enum_stream_twin_normal(sink: StreamSink<Option<ApplicationMode>>) {
    sink.add(Some(ApplicationMode::Embedded)).unwrap();
    sink.add(None).unwrap();
    sink.add(Some(ApplicationMode::Standalone)).unwrap();
}

pub fn mirror_vec_enum_stream_twin_normal(sink: StreamSink<Vec<ApplicationMode>>) {
    sink.add(vec![ApplicationMode::Embedded]).unwrap();
    sink.add(vec![ApplicationMode::Standalone]).unwrap();
}

pub fn mirror_map_enum_stream_twin_normal(sink: StreamSink<HashMap<u8, ApplicationMode>>) {
    sink.add(HashMap::from([
        (0, ApplicationMode::Embedded),
        (1, ApplicationMode::Standalone),
    ]))
    .unwrap();
}

pub fn mirror_set_enum_stream_twin_normal(sink: StreamSink<HashSet<ApplicationMode>>) {
    sink.add(HashSet::from([
        ApplicationMode::Embedded,
        ApplicationMode::Standalone,
    ]))
    .unwrap();
}

pub fn mirror_array_enum_stream_twin_normal(sink: StreamSink<[ApplicationMode; 2]>) {
    sink.add([ApplicationMode::Embedded, ApplicationMode::Standalone])
        .unwrap();
}
