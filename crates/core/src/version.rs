//! Version and release stage (see docs/VERSIONING.md).
//!
//! The stage follows from the version number so the two can never disagree:
//! `0.y.z` = pre-alpha, `1.0.0-alpha.N` = alpha, `1.0.0-beta.N` = beta,
//! `1.0.0-rc.N` = release candidate, anything else ≥ 1.0.0 = stable.

/// Version of 404ME (from the workspace `Cargo.toml`).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stage {
    PreAlpha,
    Alpha,
    Beta,
    ReleaseCandidate,
    Stable,
}

impl Stage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PreAlpha => "pre-alpha",
            Self::Alpha => "alpha",
            Self::Beta => "beta",
            Self::ReleaseCandidate => "release candidate",
            Self::Stable => "stable",
        }
    }
}

/// Stage of a version string such as "0.1.0" or "1.0.0-beta.2".
pub fn stage_of(version: &str) -> Stage {
    let (core, pre) = version.split_once('-').unwrap_or((version, ""));
    let major: u64 = core.split('.').next().and_then(|m| m.parse().ok()).unwrap_or(0);
    if major == 0 {
        return Stage::PreAlpha;
    }
    let pre = pre.split('+').next().unwrap_or("");
    match pre.split('.').next().unwrap_or("") {
        "" => Stage::Stable,
        "alpha" => Stage::Alpha,
        "beta" => Stage::Beta,
        "rc" => Stage::ReleaseCandidate,
        _ => Stage::PreAlpha,
    }
}

/// Stage of this build.
pub fn stage() -> Stage {
    stage_of(VERSION)
}

/// "0.1.0 (pre-alpha)" – for `--version` and the app footer.
pub fn display() -> String {
    format!("{VERSION} ({})", stage().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_follow_the_version() {
        assert_eq!(stage_of("0.1.0"), Stage::PreAlpha);
        assert_eq!(stage_of("0.9.3"), Stage::PreAlpha);
        assert_eq!(stage_of("1.0.0-alpha.1"), Stage::Alpha);
        assert_eq!(stage_of("1.0.0-beta.3"), Stage::Beta);
        assert_eq!(stage_of("1.0.0-rc.1"), Stage::ReleaseCandidate);
        assert_eq!(stage_of("1.0.0"), Stage::Stable);
        assert_eq!(stage_of("1.2.0+build.5"), Stage::Stable);
        assert_eq!(stage_of("2.0.0-dev"), Stage::PreAlpha);
    }

    #[test]
    fn stage_names() {
        let names = [
            Stage::PreAlpha,
            Stage::Alpha,
            Stage::Beta,
            Stage::ReleaseCandidate,
            Stage::Stable,
        ]
        .map(Stage::as_str);
        assert_eq!(names, ["pre-alpha", "alpha", "beta", "release candidate", "stable"]);
    }

    #[test]
    fn this_build_has_a_stage() {
        assert!(display().starts_with(VERSION));
    }
}
