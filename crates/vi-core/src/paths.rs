//! Path layout and path-traversal protection for an install root.

use crate::error::{Result, ViError};
use std::path::{Component, Path, PathBuf};

/// Resolved paths inside a VI install root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallPaths {
    root: PathBuf,
}

impl InstallPaths {
    /// Create a path layout rooted at `root`. The directory is not touched
    /// until [`InstallPaths::ensure_layout`] is called.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Main runtime configuration (`<root>/vi-launcher.json`).
    pub fn config_file(&self) -> PathBuf {
        self.root.join("vi-launcher.json")
    }

    /// Active install manifest (`<root>/manifest.json`).
    pub fn manifest_file(&self) -> PathBuf {
        self.root.join("manifest.json")
    }

    /// Integrity receipt written by the installer (`<root>/.vi/receipt.json`).
    pub fn receipt_file(&self) -> PathBuf {
        self.root.join(".vi").join("receipt.json")
    }

    /// State directory reserved for receipts, caches and locks.
    pub fn state_dir(&self) -> PathBuf {
        self.root.join(".vi")
    }

    pub fn profiles_dir(&self) -> PathBuf {
        self.root.join("profiles")
    }

    pub fn mods_dir(&self) -> PathBuf {
        self.root.join("mods")
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }

    pub fn cache_dir(&self) -> PathBuf {
        self.state_dir().join("cache")
    }

    /// Create the standard directory layout if it does not already exist.
    pub fn ensure_layout(&self) -> Result<()> {
        for dir in [
            self.root.clone(),
            self.state_dir(),
            self.profiles_dir(),
            self.mods_dir(),
            self.logs_dir(),
            self.cache_dir(),
        ] {
            std::fs::create_dir_all(&dir).map_err(|e| ViError::io(&dir, e))?;
        }
        Ok(())
    }

    /// Check whether the install root already has a receipt.
    pub fn is_installed(&self) -> bool {
        self.receipt_file().is_file()
    }

    /// Join a manifest-relative path after validating it against traversal.
    ///
    /// Rejects absolute paths, drive prefixes, parent-directory components,
    /// NUL bytes, empty paths and backslash-separated paths so a manifest can
    /// never escape the install root on any platform.
    pub fn safe_join(&self, relative: &str) -> Result<PathBuf> {
        validate_relative_path(relative)?;
        let rel = Path::new(relative);
        Ok(self.root.join(rel))
    }
}

/// Validate a portable, manifest-relative path.
pub fn validate_relative_path(relative: &str) -> Result<()> {
    if relative.trim().is_empty() {
        return Err(ViError::UnsafePath(relative.to_string()));
    }
    if relative.contains('\0') || relative.contains('\\') {
        return Err(ViError::UnsafePath(relative.to_string()));
    }
    if relative.starts_with('/') || relative.ends_with('/') {
        return Err(ViError::UnsafePath(relative.to_string()));
    }
    let path = Path::new(relative);
    if path.is_absolute() {
        return Err(ViError::UnsafePath(relative.to_string()));
    }
    for component in path.components() {
        match component {
            Component::Normal(part) => {
                if part.is_empty() || part == "." || part == ".." {
                    return Err(ViError::UnsafePath(relative.to_string()));
                }
            }
            Component::CurDir => {
                if relative != "." {
                    return Err(ViError::UnsafePath(relative.to_string()));
                }
            }
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(ViError::UnsafePath(relative.to_string()));
            }
        }
    }
    Ok(())
}

/// Validate a profile or mod identifier: lowercase/uppercase ASCII letters,
/// digits, hyphen and underscore, 1–64 characters.
pub fn validate_slug(value: &str) -> Result<()> {
    if value.is_empty() || value.len() > 64 {
        return Err(ViError::Config(format!(
            "identifier '{value}' must be 1–64 characters"
        )));
    }
    if !value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(ViError::Config(format!(
            "identifier '{value}' contains unsupported characters"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(name: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "vi-paths-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        p
    }

    #[test]
    fn layout_paths_are_nested_under_root() {
        let paths = InstallPaths::new("C:/Games/VI");
        assert_eq!(paths.manifest_file(), PathBuf::from("C:/Games/VI/manifest.json"));
        assert_eq!(
            paths.receipt_file(),
            PathBuf::from("C:/Games/VI/.vi/receipt.json")
        );
        assert_eq!(paths.mods_dir(), PathBuf::from("C:/Games/VI/mods"));
        assert_eq!(paths.profiles_dir(), PathBuf::from("C:/Games/VI/profiles"));
    }

    #[test]
    fn ensure_layout_creates_directories() {
        let root = temp_root("layout");
        let paths = InstallPaths::new(&root);
        paths.ensure_layout().unwrap();
        assert!(paths.state_dir().is_dir());
        assert!(paths.mods_dir().is_dir());
        assert!(paths.profiles_dir().is_dir());
        assert!(paths.logs_dir().is_dir());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn safe_join_accepts_normal_paths() {
        let paths = InstallPaths::new("/opt/vi");
        assert_eq!(
            paths.safe_join("data/runtime.dll").unwrap(),
            PathBuf::from("/opt/vi/data/runtime.dll")
        );
        assert_eq!(
            paths.safe_join("VI.exe").unwrap(),
            PathBuf::from("/opt/vi/VI.exe")
        );
    }

    #[test]
    fn safe_join_rejects_traversal_and_absolute_paths() {
        let paths = InstallPaths::new("/opt/vi");
        for bad in [
            "../outside.txt",
            "a/../../outside.txt",
            "/etc/passwd",
            "C:/Windows/System32/cmd.exe",
            "a\\b.txt",
            "",
            "dir/",
        ] {
            assert!(paths.safe_join(bad).is_err(), "expected rejection for {bad:?}");
        }
    }

    #[test]
    fn slug_validation() {
        assert!(validate_slug("vice-night_01").is_ok());
        assert!(validate_slug("../evil").is_err());
        assert!(validate_slug("has space").is_err());
        assert!(validate_slug("").is_err());
    }
}
