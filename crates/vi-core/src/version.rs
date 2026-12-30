//! Release channels and semantic-version compatibility checks.

use crate::error::{Result, ViError};
use semver::{Version, VersionReq};
use std::fmt;
use std::str::FromStr;

/// Release channel used by VI runtime builds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReleaseChannel {
    #[default]
    Stable,
    Beta,
    Canary,
}

impl fmt::Display for ReleaseChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stable => f.write_str("stable"),
            Self::Beta => f.write_str("beta"),
            Self::Canary => f.write_str("canary"),
        }
    }
}

impl FromStr for ReleaseChannel {
    type Err = ViError;

    fn from_str(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "stable" | "release" => Ok(Self::Stable),
            "beta" | "preview" => Ok(Self::Beta),
            "canary" | "nightly" => Ok(Self::Canary),
            other => Err(ViError::Version {
                value: other.to_string(),
                reason: "unknown release channel (expected stable, beta or canary)".to_string(),
            }),
        }
    }
}

/// Product/runtime version with an optional channel and build label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionInfo {
    pub semver: Version,
    pub channel: ReleaseChannel,
    pub build: Option<String>,
}

impl VersionInfo {
    pub fn parse(value: &str) -> Result<Self> {
        let trimmed = value.trim();
        let (version_part, build_part) = match trimmed.split_once('+') {
            Some((v, b)) => (v, Some(b.to_string())),
            None => (trimmed, None),
        };
        let semver = Version::parse(version_part).map_err(|e| ViError::Version {
            value: value.to_string(),
            reason: e.to_string(),
        })?;
        let channel = if semver.pre.is_empty() {
            ReleaseChannel::Stable
        } else if semver.pre.as_str().starts_with("canary") {
            ReleaseChannel::Canary
        } else {
            ReleaseChannel::Beta
        };
        Ok(Self {
            semver,
            channel,
            build: build_part.filter(|b| !b.is_empty()),
        })
    }

    pub fn major_minor(&self) -> String {
        format!("{}.{}", self.semver.major, self.semver.minor)
    }
}

impl fmt::Display for VersionInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.semver, self.channel)?;
        if let Some(build) = &self.build {
            write!(f, "+{build}")?;
        }
        Ok(())
    }
}

/// Ensure `actual` satisfies a semver requirement such as `^1.0` or `>=1.2, <2`.
pub fn ensure_compatible(required: &str, actual: &str) -> Result<()> {
    let req = VersionReq::parse(required.trim()).map_err(|e| ViError::Version {
        value: required.to_string(),
        reason: format!("invalid requirement: {e}"),
    })?;
    let version = Version::parse(actual.trim()).map_err(|e| ViError::Version {
        value: actual.to_string(),
        reason: e.to_string(),
    })?;
    if req.matches(&version) {
        Ok(())
    } else {
        Err(ViError::Version {
            value: actual.to_string(),
            reason: format!("does not satisfy requirement '{required}'"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stable_and_prerelease_versions() {
        let stable = VersionInfo::parse("1.4.2").unwrap();
        assert_eq!(stable.channel, ReleaseChannel::Stable);
        let beta = VersionInfo::parse("2.0.0-beta.1+build.7").unwrap();
        assert_eq!(beta.channel, ReleaseChannel::Beta);
        assert_eq!(beta.build.as_deref(), Some("build.7"));
        let canary = VersionInfo::parse("1.9.0-canary.3").unwrap();
        assert_eq!(canary.channel, ReleaseChannel::Canary);
    }

    #[test]
    fn invalid_versions_are_rejected() {
        assert!(VersionInfo::parse("not-a-version").is_err());
        assert!(VersionInfo::parse("1.2").is_err());
    }

    #[test]
    fn compatibility_checks_semver_ranges() {
        assert!(ensure_compatible("^1.0", "1.4.2").is_ok());
        assert!(ensure_compatible(">=2.0, <3.0", "2.3.1").is_ok());
        assert!(ensure_compatible("^2.0", "1.9.9").is_err());
        assert!(ensure_compatible("bad req", "1.0.0").is_err());
    }

    #[test]
    fn channel_parsing_is_case_insensitive() {
        assert_eq!("BETA".parse::<ReleaseChannel>().unwrap(), ReleaseChannel::Beta);
        assert!("dev".parse::<ReleaseChannel>().is_err());
    }
}
