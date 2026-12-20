/// Adds some common derives for IR types.
///
/// Valid forms:
/// - `ir! { pub struct Foo { .. } .. }`
/// - `ir! { #[manual_nson] pub struct Bar { .. } .. }`
#[doc(hidden)] // only to be used within crate, not for end users
#[macro_export]
macro_rules! mir {
    () => {};
    (#[manual_nson] $decl:item $($rest:tt)*) => {
        #[derive(Debug, Clone, Hash, Eq, PartialEq)]
        $decl

        $crate::mir!($($rest)*);
    };
    // Preserve string unit variants and single-key objects for payload variants.
    ($(#[$attr:meta])* $vis:vis enum $name:ident {
        $($(#[$var_attr:meta])* $variant:ident $(($ty:ty))?),+ $(,)?
    } $($rest:tt)*) => {
        #[derive(Debug, Clone, Hash, Eq, PartialEq)]
        $(#[$attr])*
        $vis enum $name { $($(#[$var_attr])* $variant $(($ty))?,)+ }

        impl ::nextjson::NsonSchema for $name {
            const SCHEMA: ::nextjson::TypeSchema = ::nextjson::TypeSchema::Opaque;
        }
        impl ::nextjson::NsonSerialize for $name {
            fn nextencode<E: ::nextjson::FormatEncoder>(&self, encoder: &mut E) -> Result<(), E::Error> {
                match self {
                    $(Self::$variant $(($crate::mir!(@bind $ty, inner)))? =>
                        $crate::mir!(@encode encoder, $variant $(, inner, $ty)?),)+
                }
            }
        }
        $crate::mir!($($rest)*);
    };
    (@bind $ty:ty, $inner:ident) => { $inner };
    (@encode $encoder:ident, $variant:ident) => { $encoder.write_str(stringify!($variant)) };
    (@encode $encoder:ident, $variant:ident, $inner:ident, $ty:ty) => {{
        $encoder.begin_object_len(1)?;
        $encoder.key(stringify!($variant))?;
        ::nextjson::NsonSerialize::nextencode($inner, $encoder)?;
        $encoder.end_object()
    }};
    ($decl:item $($rest:tt)*) => {
        #[derive(Debug, Clone, Hash, Eq, PartialEq)]
        #[derive(::nextjson::NsonSerialize)]
        $decl

        $crate::mir!($($rest)*);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    crate::mir! {
        struct SerializableMir {
            value: u8,
        }

        #[manual_nson]
        struct NonSerializableMir {
            value: u8,
        }
    }

    /// The default macro branch adds nextjson and common value derives.
    #[test]
    fn mir_adds_nextjson_and_common_derives() {
        let value = SerializableMir { value: 7 };
        let mut values = HashSet::new();

        values.insert(value.clone());

        assert!(values.contains(&value));
        assert_eq!(nextjson::to_string(&value).unwrap(), r#"{"value":7}"#);
    }

    /// The no-nextjson macro branch still adds the common value derives.
    #[test]
    fn mir_manual_nson_branch_adds_common_derives() {
        let value = NonSerializableMir { value: 9 };
        let mut values = HashSet::new();

        values.insert(value.clone());

        assert!(values.contains(&value));
    }
}
