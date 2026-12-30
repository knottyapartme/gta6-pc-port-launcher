//! Build and spawn launch commands from manifest + profile + enabled mods.

use crate::config::RuntimeConfig;
use crate::error::{Result, ViError};
use crate::manifest::Manifest;
use crate::mods::ModManager;
use crate::paths::InstallPaths;
use crate::profile::Profile;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LaunchSpec {
    pub executable: PathBuf,
    pub args: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub working_dir: PathBuf,
    pub profile_name: Option<String>,
    pub enabled_mods: Vec<String>,
}

impl LaunchSpec {
    pub fn command_line(&self) -> String {
        let mut parts = vec![self.executable.display().to_string()];
        parts.extend(self.args.iter().cloned());
        parts.join(" ")
    }
}

/// Resolve a launch specification. `dry_run` is purely a CLI concern; this
/// function never spawns a process.
pub fn build_launch_spec(
    paths: &InstallPaths,
    manifest: &Manifest,
    profile: Option<&Profile>,
    config: &RuntimeConfig,
) -> Result<LaunchSpec> {
    manifest.validate()?;
    let executable = paths.safe_join(&manifest.entrypoint)?;
    if !executable.is_file() {
        return Err(ViError::launch(format!(
            "entrypoint '{}' is not installed",
            executable.display()
        )));
    }
    let mut args = Vec::new();
    let mut env = BTreeMap::new();
    let mut enabled_mods = Vec::new();
    let profile_name = profile.map(|p| p.name.clone());

    if let Some(profile) = profile {
        profile.validate()?;
        args.extend(profile.to_args());
        for (k, v) in &profile.env {
            env.insert(k.clone(), v.clone());
        }
        if config.mods_enabled {
            let manager = ModManager::new(paths.mods_dir());
            let requested: Vec<String> = if profile.mods.is_empty() {
                manager.enabled_ids()?
            } else {
                profile.mods.clone()
            };
            if !requested.is_empty() {
                let resolved = manager.resolve_order(&requested)?;
                enabled_mods = resolved.into_iter().map(|m| m.manifest.id).collect();
            }
        }
        env.insert("VI_PROFILE".into(), profile.name.clone());
    } else if config.mods_enabled {
        let manager = ModManager::new(paths.mods_dir());
        let requested = manager.enabled_ids()?;
        if !requested.is_empty() {
            let resolved = manager.resolve_order(&requested)?;
            enabled_mods = resolved.into_iter().map(|m| m.manifest.id).collect();
        }
    }

    if !enabled_mods.is_empty() {
        env.insert("VI_MODS".into(), enabled_mods.join(","));
    }
    env.insert("VI_ROOT".into(), paths.root().display().to_string());
    env.insert("VI_MOD_DIR".into(), paths.mods_dir().display().to_string());
    env.entry("VI_LANGUAGE".into()).or_insert_with(|| {
        profile
            .map(|p| p.language.clone())
            .unwrap_or_else(|| config.language.clone())
    });

    Ok(LaunchSpec {
        working_dir: executable.parent().unwrap_or(paths.root()).to_path_buf(),
        executable,
        args,
        env,
        profile_name,
        enabled_mods,
    })
}

/// Spawn the process without waiting (the launcher exits while the game runs).
pub fn spawn(spec: &LaunchSpec) -> Result<u32> {
    let mut cmd = Command::new(&spec.executable);
    cmd.args(&spec.args)
        .current_dir(&spec.working_dir)
        .envs(&spec.env)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let child = cmd.spawn().map_err(|e| ViError::io(&spec.executable, e))?;
    Ok(child.id())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Manifest;
    use crate::paths::InstallPaths;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "vi-launch-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample() -> (Manifest, InstallPaths, PathBuf) {
        let base = temp("spec");
        let root = base.join("root");
        let paths = InstallPaths::new(&root);
        paths.ensure_layout().unwrap();
        std::fs::write(root.join("VI.exe"), b"exe").unwrap();
        let sha = crate::checksum::sha256_bytes(b"exe");
        let json = format!(
            r#"{{"schema":1,"id":"vi.runtime","name":"VI","version":"1.0.0","game_version":"1.0","target":"windows-x64","entrypoint":"VI.exe","components":[{{"id":"core","name":"Core","version":"1.0.0","files":["VI.exe"]}}],"files":[{{"path":"VI.exe","sha256":"{sha}","size":3,"component":"core","executable":true}}]}}"#
        );
        let manifest = Manifest::parse_str(&json).unwrap();
        (manifest, paths, base)
    }

    #[test]
    fn builds_launch_spec_from_profile() {
        let (manifest, paths, base) = sample();
        let mut profile = Profile::new("vice-night");
        profile.args = vec!["--skip-intro".into()];
        let spec = build_launch_spec(&paths, &manifest, Some(&profile), &RuntimeConfig::default()).unwrap();
        assert_eq!(spec.executable, paths.root().join("VI.exe"));
        assert!(spec.args.contains(&"--skip-intro".to_string()));
        assert_eq!(spec.profile_name.as_deref(), Some("vice-night"));
        assert_eq!(spec.env.get("VI_PROFILE").unwrap(), "vice-night");
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn fails_when_entrypoint_missing() {
        let (manifest, paths, base) = sample();
        std::fs::remove_file(paths.root().join("VI.exe")).unwrap();
        assert!(build_launch_spec(&paths, &manifest, None, &RuntimeConfig::default()).is_err());
        let _ = std::fs::remove_dir_all(base);
    }
}
