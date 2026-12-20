crate::utils::nson::string_enum!(HirGenerationSource {
    Normal => "Normal", CopyFromTraitDef => "CopyFromTraitDef",
    MoveFromCrateThirdPartyFolder => "MoveFromCrateThirdPartyFolder",
    FromFrbOverride => "FromFrbOverride",
});

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HirGenerationSource {
    Normal,
    CopyFromTraitDef,
    MoveFromCrateThirdPartyFolder,
    FromFrbOverride,
}
