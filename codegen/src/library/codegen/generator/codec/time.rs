use crate::codegen::ir::mir::ty::delegate::MirTypeDelegateTime;

impl MirTypeDelegateTime {
    fn wire_suffix(self) -> &'static str {
        match self {
            Self::Ticks => "ticks",
            Self::CivilDateTime => "civil",
            Self::Date => "date",
            Self::Duration => "duration",
        }
    }

    pub(crate) fn rust_sse_encode(self) -> String {
        format!(
            "calivene::wire::TimeUnit::Microseconds.encode_{}(self).expect(\"time exceeds the SSE range\")",
            self.wire_suffix(),
        )
    }

    pub(crate) fn rust_decode(self, unit: &str, value: &str) -> String {
        let suffix = self.wire_suffix();
        let decode = format!("calivene::wire::TimeUnit::{unit}.decode_{suffix}({value})");
        if self == Self::Duration {
            decode
        } else {
            format!(r#"{decode}.expect("timestamp outside the Dart DateTime range")"#)
        }
    }
}
