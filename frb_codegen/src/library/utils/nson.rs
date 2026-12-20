use nextjson::{FormatDecoder, FormatEncoder, FormatError, NsonDeserialize, NsonSerialize, Value};
use std::collections::{BTreeMap, HashMap};

pub(crate) fn json_error(error: nextjson::Error) -> anyhow::Error {
    anyhow::anyhow!("{error}")
}

// The configuration format uses plain strings for unit variants in both YAML and JSON.
macro_rules! string_enum {
    ($name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        impl nextjson::NsonSchema for $name {
            const SCHEMA: nextjson::TypeSchema = nextjson::TypeSchema::Str;
        }

        impl nextjson::NsonSerialize for $name {
            fn nextencode<E: nextjson::FormatEncoder>(&self, encoder: &mut E) -> Result<(), E::Error> {
                encoder.write_str(match self { $(Self::$variant => $text,)+ })
            }
        }

        impl<'de> nextjson::NsonDeserialize<'de> for $name {
            fn nextdecode_into<D: nextjson::FormatDecoder<'de>>(
                decoder: &mut D,
                out: &mut nextjson::DecodeSlot<Self>,
            ) -> Result<(), D::Error> {
                use nextjson::FormatError as _;
                let value = <String as nextjson::NsonDeserialize>::nextdecode(decoder)?;
                out.write(match value.as_str() {
                    $($text => Self::$variant,)+
                    _ => return Err(D::Error::custom(concat!("invalid ", stringify!($name), ", expected ", stringify!($($text),+)))),
                });
                Ok(())
            }
        }
    };
}
pub(crate) use string_enum;

pub(crate) mod map {
    use super::*;

    pub(crate) fn serialize<K: NsonSerialize, V: NsonSerialize, E: FormatEncoder>(
        entries: &HashMap<K, V>,
        encoder: &mut E,
    ) -> Result<(), E::Error> {
        let mut ordered = Vec::with_capacity(entries.len());
        for (key, value) in entries {
            let Value::String(key) = nextjson::to_value(key)? else {
                return Err(E::Error::custom(
                    "diagnostic map keys must serialize as strings",
                ));
            };
            ordered.push((key, value));
        }
        ordered.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        encoder.begin_object_len(ordered.len())?;
        for (key, value) in ordered {
            encoder.key(&key)?;
            value.nextencode(encoder)?;
        }
        encoder.end_object()
    }

    pub(crate) fn deserialize<'de, V: NsonDeserialize<'de>, D: FormatDecoder<'de>>(
        decoder: &mut D,
    ) -> Result<HashMap<String, V>, D::Error> {
        Ok(BTreeMap::<String, V>::nextdecode(decoder)?
            .into_iter()
            .collect())
    }

    pub(crate) fn serialize_optional<V: NsonSerialize, E: FormatEncoder>(
        entries: &Option<HashMap<String, V>>,
        encoder: &mut E,
    ) -> Result<(), E::Error> {
        match entries {
            Some(entries) => {
                encoder.write_some()?;
                serialize(entries, encoder)?;
                encoder.end_some()
            }
            None => encoder.write_none(),
        }
    }
}

pub(crate) mod path {
    use super::*;
    use crate::codegen::generator::misc::target::TargetOrCommonMap;
    use std::path::{Path, PathBuf};

    pub(crate) trait PathField: Sized {
        type Encoded: NsonSerialize + for<'de> NsonDeserialize<'de>;

        fn encode<E: FormatEncoder>(&self, encoder: &mut E) -> Result<(), E::Error>;
        fn from_encoded(encoded: Self::Encoded) -> Self;
    }

    impl PathField for PathBuf {
        type Encoded = String;

        fn encode<E: FormatEncoder>(&self, encoder: &mut E) -> Result<(), E::Error> {
            encoder.write_str(
                Path::to_str(self).ok_or_else(|| E::Error::custom("path is not valid UTF-8"))?,
            )
        }

        fn from_encoded(encoded: String) -> Self {
            encoded.into()
        }
    }

    impl<T: PathField> PathField for Option<T> {
        type Encoded = Option<T::Encoded>;

        fn encode<E: FormatEncoder>(&self, encoder: &mut E) -> Result<(), E::Error> {
            match self {
                Some(value) => {
                    encoder.write_some()?;
                    value.encode(encoder)?;
                    encoder.end_some()
                }
                None => encoder.write_none(),
            }
        }

        fn from_encoded(encoded: Self::Encoded) -> Self {
            encoded.map(T::from_encoded)
        }
    }

    impl<T: PathField> PathField for Vec<T> {
        type Encoded = Vec<T::Encoded>;

        fn encode<E: FormatEncoder>(&self, encoder: &mut E) -> Result<(), E::Error> {
            encoder.begin_array_len(self.len())?;
            for path in self {
                encoder.separator()?;
                path.encode(encoder)?;
            }
            encoder.end_array()
        }

        fn from_encoded(encoded: Self::Encoded) -> Self {
            encoded.into_iter().map(T::from_encoded).collect()
        }
    }

    impl<T: PathField> PathField for TargetOrCommonMap<T> {
        type Encoded = TargetOrCommonMap<T::Encoded>;

        fn encode<E: FormatEncoder>(&self, encoder: &mut E) -> Result<(), E::Error> {
            encoder.begin_object_len(3)?;
            for (name, path) in [
                ("common", &self.common),
                ("io", &self.io),
                ("web", &self.web),
            ] {
                encoder.key(name)?;
                path.encode(encoder)?;
            }
            encoder.end_object()
        }

        fn from_encoded(encoded: Self::Encoded) -> Self {
            TargetOrCommonMap {
                common: T::from_encoded(encoded.common),
                io: T::from_encoded(encoded.io),
                web: T::from_encoded(encoded.web),
            }
        }
    }

    pub(crate) fn serialize<T: PathField, E: FormatEncoder>(
        field: &T,
        encoder: &mut E,
    ) -> Result<(), E::Error> {
        field.encode(encoder)
    }

    pub(crate) fn deserialize<'de, T: PathField, D: FormatDecoder<'de>>(
        decoder: &mut D,
    ) -> Result<T, D::Error> {
        T::Encoded::nextdecode(decoder).map(T::from_encoded)
    }
}
