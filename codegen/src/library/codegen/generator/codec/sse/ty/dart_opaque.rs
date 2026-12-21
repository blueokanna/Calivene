use crate::codegen::generator::codec::sse::ty::delegate::{
    simple_delegate_decode, simple_delegate_encode,
};
use crate::codegen::generator::codec::sse::ty::*;

impl CodecSseTyTrait for DartOpaqueCodecSseTy<'_> {
    fn generate_encode(&self, lang: &Lang) -> Option<String> {
        Some(match lang {
            Lang::DartLang(_) => simple_delegate_encode(
                lang,
                &self.mir.get_delegate_dart(),
                "PlatformPointerUtil.ptrToPlatformInt64(encodeDartOpaque(self, portManager.dartHandlerPort, generalizedCaliveneRustBinding))",
            ),
            Lang::RustLang(_) => {
                simple_delegate_encode(lang, &self.mir.get_delegate_rust(), "self.encode()")
            }
        })
    }

    fn generate_decode(&self, lang: &Lang) -> Option<String> {
        Some(match lang {
            Lang::DartLang(_) => simple_delegate_decode(
                lang,
                &self.mir.get_delegate_dart(),
                "decodeDartOpaque(inner, generalizedCaliveneRustBinding)",
            ),
            Lang::RustLang(_) => simple_delegate_decode(
                lang,
                &self.mir.get_delegate_rust(),
                "unsafe { calivene::for_generated::sse_decode_dart_opaque(inner) }",
            ),
        })
    }
}
