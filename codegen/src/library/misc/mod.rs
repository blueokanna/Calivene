pub(crate) mod consts;

use crate::utils::nson::string_enum;

/// Please refer to `TemplateArg` for doc
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Template {
    App,
    Plugin,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum IntegrationBackend {
    Cargokit,
    NativeAssets,
}

string_enum!(FvmInstallMode { Normal => "Normal", Skip => "Skip" });

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum FvmInstallMode {
    Normal,
    Skip,
}

impl FvmInstallMode {
    pub fn from_skip_fvm_install(skip_fvm_install: bool) -> Self {
        if skip_fvm_install {
            Self::Skip
        } else {
            Self::Normal
        }
    }
}

string_enum!(ToolInstallMode { Normal => "Normal", Skip => "Skip" });

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum ToolInstallMode {
    Normal,
    Skip,
}

impl ToolInstallMode {
    pub fn from_skip_tool_install(skip_tool_install: bool) -> Self {
        if skip_tool_install {
            Self::Skip
        } else {
            Self::Normal
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CLI skip flags select the matching FVM install behavior.
    #[test]
    fn from_skip_fvm_install_maps_cli_flag_to_mode() {
        assert_eq!(
            FvmInstallMode::from_skip_fvm_install(false),
            FvmInstallMode::Normal
        );
        assert_eq!(
            FvmInstallMode::from_skip_fvm_install(true),
            FvmInstallMode::Skip
        );
    }

    /// CLI skip flags select the matching Tool install behavior.
    #[test]
    fn from_skip_tool_install_maps_cli_flag_to_mode() {
        assert_eq!(
            ToolInstallMode::from_skip_tool_install(false),
            ToolInstallMode::Normal
        );
        assert_eq!(
            ToolInstallMode::from_skip_tool_install(true),
            ToolInstallMode::Skip
        );
    }
}
