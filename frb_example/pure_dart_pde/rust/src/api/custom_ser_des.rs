// AUTO-GENERATED FROM frb_example/pure_dart, DO NOT EDIT

// FRB_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

pub use std::net::Ipv4Addr;

#[cfg_attr(frb_expand, allow(reason = "frb: opaque"))]
pub struct MessageWithCustomSerializerTwinNormal(i32);

#[cfg_attr(
    frb_expand,
    allow(reason = r#"frb: rust2dart(dart_type = "int", dart_code = "int.parse({})")"#)
)]
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn serializer_my_type(raw: MessageWithCustomSerializerTwinNormal) -> String {
    raw.0.to_string()
}

#[cfg_attr(
    frb_expand,
    allow(reason = r#"frb: dart2rust(dart_type = "int", dart_code = "{}.toString()")"#)
)]
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn deserializer_my_type(raw: String) -> MessageWithCustomSerializerTwinNormal {
    MessageWithCustomSerializerTwinNormal(raw.parse().unwrap())
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn function_using_type_with_custom_serializer(
    arg: MessageWithCustomSerializerTwinNormal,
) -> MessageWithCustomSerializerTwinNormal {
    arg
}

#[cfg_attr(
    frb_expand,
    allow(
        reason = r#"frb: rust2dart(dart_type = "InternetAddress", dart_code = "InternetAddress({})")"#
    )
)]
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn serializer_ipv4_addr(raw: Ipv4Addr) -> String {
    return raw.to_string();
}

#[cfg_attr(
    frb_expand,
    allow(reason = r#"frb: dart2rust(dart_type = "InternetAddress", dart_code = "{}.address")"#)
)]
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn deserializer_ipv4_addr(raw: String) -> Ipv4Addr {
    raw.parse().unwrap()
}

#[derive(Debug)]
#[cfg_attr(frb_expand, allow(reason = "frb: non_opaque"))]
pub struct NonOpaqueStructContainingIpv4Addr {
    pub inner: Ipv4Addr,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn func_using_ipv4_addr(arg: Ipv4Addr) -> Ipv4Addr {
    arg
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn func_using_non_opaque_struct_containing_ipv4_addr(
    arg: NonOpaqueStructContainingIpv4Addr,
) -> NonOpaqueStructContainingIpv4Addr {
    arg
}
