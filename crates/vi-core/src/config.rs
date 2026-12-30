//! Runtime configuration stored at `<root>/vi-launcher.json`.

use crate::error::{Result, ViError};
use crate::paths::{validate_slug, InstallPaths};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeConfig {
    /// Profile used when `launch` is called without `--profile`.
    #[serde(default = "default_profile")]
    pub default_profile: String,
    /// UI / CLI language tag, e.g. `en-US`.
    #[serde(default = "default_language")]
    pub language: String,
    /// Check for launcher updates on start.
    #[serde(default = "default_true")]
    pub check_updates: bool,
    /// Enable local mod loader integration.
    #[serde(default = "default_true")]
    pub mods_enabled: bool,
    /// Keep crash reports locally (never uploaded).
    #[serde(default = "default_true")]
    pub local_crash_logs: bool,
    /// Optional custom data directory for external mod assets.
    #[serde(default)]
    pub extra_mod_path: Option<String>,
}

fn default_profile() -> String {
    "default".to_string()
}
fn default_language() -> String {
    "en-US".to_string()
}
fn default_true() -> bool {
    true
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            default_profile: default_profile(),
            language: default_language(),
            check_updates: true,
            mods_enabled: true,
            local_crash_logs: true,
            extra_mod_path: None,
        }
    }
}

impl RuntimeConfig {
    pub fn validate(&self) -> Result<()> {
        validate_slug(&self.default_profile)?;
        if self.language.len() < 2 || self.language.len() > 16 {
            return Err(ViError::config("language tag must be 2–16 characters"));
        }
        if !self
            .language
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(ViError::config("language tag contains unsupported characters"));
        }
        if let Some(extra) = &self.extra_mod_path {
            if extra.trim().is_empty() {
                return Err(ViError::config("extra_mod_path cannot be empty when present"));
            }
        }
        Ok(())
    }

    pub fn from_file(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let bytes = fs::read(path).map_err(|e| ViError::io(path, e))?;
        let config: Self = serde_json::from_slice(&bytes).map_err(|e| ViError::json(path, e))?;
        config.validate()?;
        Ok(config)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        self.validate()?;
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| ViError::io(parent, e))?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| ViError::json(path, e))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, json + "\n").map_err(|e| ViError::io(&tmp, e))?;
        fs::rename(&tmp, path).map_err(|e| ViError::io(path, e))?;
        Ok(())
    }

    /// Load the config if present, otherwise return defaults.
    pub fn load_or_default(paths: &InstallPaths) -> Result<Self> {
        let path = paths.config_file();
        if path.is_file() {
            Self::from_file(path)
        } else {
            Ok(Self::default())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "vi-config-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn default_config_is_valid() {
        let cfg = RuntimeConfig::default();
        cfg.validate().unwrap();
        assert_eq!(cfg.default_profile, "default");
        assert!(cfg.mods_enabled);
    }

    #[test]
    fn roundtrip_config_file() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("vi-launcher.json");
        let cfg = RuntimeConfig {
            default_profile: "vice-night".into(),
            language: "en-GB".into(),
            check_updates: false,
            ..Default::default()
        };
        cfg.save(&path).unwrap();
        let loaded = RuntimeConfig::from_file(&path).unwrap();
        assert_eq!(loaded, cfg);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn invalid_config_is_rejected() {
        let cfg = RuntimeConfig {
            default_profile: "../evil".into(),
            ..Default::default()
        };
        assert!(cfg.validate().is_err());
        let cfg = RuntimeConfig {
            language: "x".into(),
            ..Default::default()
        };
        assert!(cfg.validate().is_err());
    }
}
