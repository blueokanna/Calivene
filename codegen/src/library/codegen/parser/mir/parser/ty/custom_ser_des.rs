use crate::codegen::ir::mir::custom_ser_des::MirCustomSerDes;
use crate::codegen::ir::mir::ty::MirType;
use crate::codegen::ir::mir::ty::delegate::{MirTypeDelegate, MirTypeDelegateCustomSerDes};
use crate::codegen::parser::mir::parser::ty::unencodable::SplayedSegment;
use crate::codegen::parser::mir::parser::ty::{TypeParser, TypeParserWithContext};
use crate::library::codegen::ir::mir::ty::MirTypeTrait;

impl TypeParser<'_> {
    pub(crate) fn register_custom_serializers(&mut self, infos: Vec<MirCustomSerDes>) {
        for info in infos {
            let index = self.custom_ser_des_infos.len();
            for name in [
                info.rust_api_type.rust_api_type(),
                info.cleared_rust_api_type(),
            ] {
                self.custom_ser_des_by_name.entry(name).or_insert(index);
            }
            self.custom_ser_des_infos.push(info);
        }
    }
}

impl TypeParserWithContext<'_, '_, '_> {
    pub(crate) fn parse_type_path_data_custom_ser_des(
        &mut self,
        last_segment: &SplayedSegment,
    ) -> anyhow::Result<Option<MirType>> {
        Ok(self
            .inner
            .custom_ser_des_by_name
            .get(last_segment.0)
            .map(|&index| {
                MirType::Delegate(MirTypeDelegate::CustomSerDes(MirTypeDelegateCustomSerDes {
                    info: self.inner.custom_ser_des_infos[index].clone(),
                }))
            }))
    }
}
