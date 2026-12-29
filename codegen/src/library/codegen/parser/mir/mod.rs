use crate::codegen::dumper::Dumper;
use crate::codegen::ir::early_generator::pack::IrEarlyGeneratorPack;
use crate::codegen::ir::mir::pack::MirAnalysis;
use crate::codegen::parser::mir::internal_config::ParserMirInternalConfig;

pub(crate) mod internal_config;
pub(crate) mod parser;
pub(crate) mod sanity_checker;
pub(crate) mod transformer;

pub(crate) fn parse(
    config: &ParserMirInternalConfig,
    ir_pack: &IrEarlyGeneratorPack,
    dumper: &Dumper,
    parse_mode: ParseMode,
) -> anyhow::Result<MirAnalysis> {
    let mut analysis = parser::parse(config, ir_pack, parse_mode)?;
    dumper.dump("1_parse_pack.json", &analysis.pack)?;
    transformer::filter_trait_impl_transformer::transform(&mut analysis);
    dumper.dump("2_filter_trait_impl_transformer.json", &analysis.pack)?;
    Ok(analysis)
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub(crate) enum ParseMode {
    Early,
    Normal,
}
