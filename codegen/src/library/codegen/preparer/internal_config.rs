use nextjson::{NsonDeserialize, NsonSerialize};
use std::path::PathBuf;

#[derive(Debug, Clone, NsonSerialize, NsonDeserialize, PartialEq, Eq)]
pub(crate) struct PreparerInternalConfig {
    #[njson(with = "crate::utils::nson::path")]
    pub dart_root: PathBuf,
    pub deps_check: bool,
    pub needs_ffigen: bool,
}

#[cfg(test)]
mod tests {
    use super::PreparerInternalConfig;
    use std::path::PathBuf;

    /// Round-trips the preparer declaration without invoking tool checks.
    #[test]
    fn preparer_config_round_trips_through_nextjson() {
        let config = PreparerInternalConfig {
            dart_root: PathBuf::from("dart"),
            deps_check: true,
            needs_ffigen: true,
        };

        let encoded = nextjson::to_string(&config).unwrap();
        assert_eq!(
            nextjson::from_str::<PreparerInternalConfig>(&encoded).unwrap(),
            config
        );
    }
}
