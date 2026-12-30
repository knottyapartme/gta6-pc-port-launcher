//! Launch profiles and their JSON persistence.

use crate::error::{Result, ViError};
use crate::paths::validate_slug;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Renderer {
    #[default]
    Auto,
    Dx12,
    Vulkan,
}

impl std::fmt::Display for Renderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Auto => f.write_str("auto"),
            Self::Dx12 => f.write_str("dx12"),
            Self::Vulkan => f.write_str("vulkan"),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
}

impl Default for Resolution {
    fn default() -> Self {
        Self {
            width: 2560,
            height: 1440,
        }
    }
}

impl Resolution {
    pub fn validate(&self) -> Result<()> {
        if !(320..=16384).contains(&self.width) || !(240..=16384).contains(&self.height) {
            return Err(ViError::config(format!(
                "resolution {}x{} is outside supported range",
                self.width, self.height
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    pub resolution: Resolution,
    #[serde(default)]
    pub renderer: Renderer,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_true")]
    pub fullscreen: bool,
    #[serde(default = "default_true")]
    pub vsync: bool,
    #[serde(default)]
    pub fps_limit: Option<u32>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub mods: Vec<String>,
}

fn default_language() -> String {
    "en-US".into()
}
fn default_true() -> bool {
    true
}

impl Profile {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            resolution: Resolution::default(),
            renderer: Renderer::Vulkan,
            language: default_language(),
            fullscreen: true,
            vsync: true,
            fps_limit: Some(144),
            args: Vec::new(),
            env: BTreeMap::new(),
            mods: Vec::new(),
        }
    }

    pub fn validate(&self) -> Result<()> {
        validate_slug(&self.name)?;
        self.resolution.validate()?;
        if self.language.len() < 2 || self.language.len() > 16 {
            return Err(ViError::config("profile language tag is invalid"));
        }
        if let Some(limit) = self.fps_limit {
            if !(30..=1000).contains(&limit) {
                return Err(ViError::config("fps_limit must be between 30 and 1000"));
            }
        }
        for arg in &self.args {
            if arg.contains('\0') {
                return Err(ViError::config("argument contains a NUL byte"));
            }
        }
        for key in self.env.keys() {
            if !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || key.is_empty() {
                return Err(ViError::config(format!("invalid environment key '{key}'")));
            }
        }
        for m in &self.mods {
            validate_slug(m)?;
        }
        Ok(())
    }

    /// Convert the profile settings to deterministic runtime CLI arguments.
    pub fn to_args(&self) -> Vec<String> {
        let mut args = vec![
            format!(
                "--resolution={}x{}",
                self.resolution.width, self.resolution.height
            ),
            format!("--renderer={}", self.renderer),
            format!("--lang={}", self.language),
            format!("--fullscreen={}", self.fullscreen),
            format!("--vsync={}", self.vsync),
        ];
        if let Some(limit) = self.fps_limit {
            args.push(format!("--fps-limit={limit}"));
        }
        args.extend(self.args.iter().cloned());
        args
    }
}

#[derive(Debug, Clone)]
pub struct ProfileStore {
    dir: PathBuf,
}

impl ProfileStore {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn profile_path(&self, name: &str) -> Result<PathBuf> {
        validate_slug(name)?;
        Ok(self.dir.join(format!("{name}.json")))
    }

    /// List profile names sorted alphabetically.
    pub fn list(&self) -> Result<Vec<String>> {
        if !self.dir.exists() {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        for entry in fs::read_dir(&self.dir).map_err(|e| ViError::io(&self.dir, e))? {
            let entry = entry.map_err(|e| ViError::io(&self.dir, e))?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    names.push(stem.to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    }

    pub fn load(&self, name: &str) -> Result<Profile> {
        let path = self.profile_path(name)?;
        let bytes = fs::read(&path).map_err(|e| ViError::io(&path, e))?;
        let profile: Profile = serde_json::from_slice(&bytes).map_err(|e| ViError::json(&path, e))?;
        profile.validate()?;
        if profile.name != name {
            return Err(ViError::config(format!(
                "profile file '{name}.json' contains mismatched name '{}'",
                profile.name
            )));
        }
        Ok(profile)
    }

    pub fn save(&self, profile: &Profile) -> Result<()> {
        profile.validate()?;
        fs::create_dir_all(&self.dir).map_err(|e| ViError::io(&self.dir, e))?;
        let path = self.profile_path(&profile.name)?;
        let json = serde_json::to_string_pretty(profile).map_err(|e| ViError::json(&path, e))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, json + "\n").map_err(|e| ViError::io(&tmp, e))?;
        fs::rename(&tmp, &path).map_err(|e| ViError::io(&path, e))?;
        Ok(())
    }

    pub fn delete(&self, name: &str) -> Result<()> {
        let path = self.profile_path(name)?;
        if path.exists() {
            fs::remove_file(&path).map_err(|e| ViError::io(&path, e))?;
        }
        Ok(())
    }

    /// Load every profile or fail on the first broken file.
    pub fn load_all(&self) -> Result<Vec<Profile>> {
        let mut profiles = Vec::new();
        for name in self.list()? {
            profiles.push(self.load(&name)?);
        }
        Ok(profiles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "vi-profile-{name}-{}-{}",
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
    fn profile_args_are_deterministic() {
        let mut p = Profile::new("vice-night");
        p.resolution = Resolution {
            width: 1920,
            height: 1080,
        };
        p.renderer = Renderer::Dx12;
        p.fps_limit = Some(120);
        p.args = vec!["--skip-intro".into()];
        p.validate().unwrap();
        let args = p.to_args();
        assert!(args.contains(&"--resolution=1920x1080".to_string()));
        assert!(args.contains(&"--renderer=dx12".to_string()));
        assert!(args.contains(&"--fps-limit=120".to_string()));
        assert_eq!(args.last().unwrap(), "--skip-intro");
    }

    #[test]
    fn profile_store_roundtrip() {
        let dir = temp_dir("store");
        let store = ProfileStore::new(&dir);
        let profile = Profile::new("vice-night");
        store.save(&profile).unwrap();
        assert_eq!(store.list().unwrap(), vec!["vice-night"]);
        assert_eq!(store.load("vice-night").unwrap(), profile);
        store.delete("vice-night").unwrap();
        assert!(store.list().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn profile_rejects_bad_values() {
        let mut p = Profile::new("bad name");
        assert!(p.validate().is_err());
        p.name = "ok".into();
        p.resolution = Resolution {
            width: 10,
            height: 10,
        };
        assert!(p.validate().is_err());
        p.resolution = Resolution::default();
        p.fps_limit = Some(5);
        assert!(p.validate().is_err());
        assert!(store_rejects_traversal());
    }

    fn store_rejects_traversal() -> bool {
        let dir = temp_dir("trav");
        let store = ProfileStore::new(&dir);
        let rejected = store.profile_path("../escape").is_err();
        let _ = std::fs::remove_dir_all(&dir);
        rejected
    }
}
