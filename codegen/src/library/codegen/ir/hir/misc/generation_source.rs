crate::utils::nson::string_enum!(HirGenerationSource {
    Normal => "Normal", CopyFromTraitDef => "CopyFromTraitDef",
    MoveFromCrateThirdPartyFolder => "MoveFromCrateThirdPartyFolder",
    FromCaliveneOverride => "FromCaliveneOverride",
});

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HirGenerationSource {
    Normal,
    CopyFromTraitDef,
    MoveFromCrateThirdPartyFolder,
    FromCaliveneOverride,
}
