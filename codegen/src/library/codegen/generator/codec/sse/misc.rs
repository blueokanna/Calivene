use crate::codegen::ir::mir::ty::MirType;
use crate::codegen::ir::mir::ty::primitive::MirTypePrimitive;

/// The MIR index already contains distinct types. Borrow it in all four
/// emitters, appending just the missing length and presence codecs.
pub(crate) fn with_sse_extra_types(raw: &[MirType]) -> impl Iterator<Item = &MirType> {
    const EXTRA: &[MirType] = &[
        MirType::Primitive(MirTypePrimitive::I32),
        MirType::Primitive(MirTypePrimitive::Bool),
    ];
    raw.iter()
        .chain(EXTRA.iter().filter(|ty| !raw.contains(ty)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Appends required SSE bookkeeping types once while preserving input order.
    #[test]
    fn extra_types_are_unique_and_keep_existing_order() {
        let output = with_sse_extra_types(&[
            MirType::Primitive(MirTypePrimitive::Bool),
            MirType::Primitive(MirTypePrimitive::U8),
            MirType::Primitive(MirTypePrimitive::I32),
        ])
        .cloned()
        .collect::<Vec<_>>();

        assert_eq!(
            output,
            [
                MirType::Primitive(MirTypePrimitive::Bool),
                MirType::Primitive(MirTypePrimitive::U8),
                MirType::Primitive(MirTypePrimitive::I32),
            ]
        );
    }
}
