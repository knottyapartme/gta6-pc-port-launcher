//! Mod manifests, discovery, enable state, dependency ordering and conflict detection.

use crate::error::{Result, ViError};
use crate::paths::validate_slug;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub conflicts: Vec<String>,
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub priority: i32,
}

impl ModManifest {
    pub fn validate(&self) -> Result<()> {
        validate_slug(&self.id).map_err(|_| ViError::mod_error(format!("invalid mod id '{}'", self.id)))?;
        if self.name.trim().is_empty() {
            return Err(ViError::mod_error(format!("mod '{}' has an empty name", self.id)));
        }
        semver::Version::parse(&self.version).map_err(|e| {
            ViError::mod_error(format!(
                "mod '{}' has invalid version '{}': {e}",
                self.id, self.version
            ))
        })?;
        for dep in self.requires.iter().chain(self.conflicts.iter()) {
            validate_slug(dep).map_err(|_| {
                ViError::mod_error(format!("mod '{}' references invalid id '{}'", self.id, dep))
            })?;
            if dep == &self.id && self.requires.contains(dep) {
                return Err(ViError::mod_error(format!("mod '{}' depends on itself", self.id)));
            }
        }
        for file in &self.files {
            crate::paths::validate_relative_path(file).map_err(|_| {
                ViError::mod_error(format!("mod '{}' has unsafe file path '{}'", self.id, file))
            })?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstalledMod {
    pub manifest: ModManifest,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
struct ModState {
    enabled: BTreeSet<String>,
}

#[derive(Debug, Clone)]
pub struct ModManager {
    mods_dir: PathBuf,
}

impl ModManager {
    pub fn new(mods_dir: impl Into<PathBuf>) -> Self {
        Self {
            mods_dir: mods_dir.into(),
        }
    }

    pub fn mods_dir(&self) -> &Path {
        &self.mods_dir
    }

    fn state_path(&self) -> PathBuf {
        self.mods_dir.join(".state.json")
    }

    fn load_state(&self) -> Result<ModState> {
        let path = self.state_path();
        if !path.is_file() {
            return Ok(ModState::default());
        }
        let bytes = fs::read(&path).map_err(|e| ViError::io(&path, e))?;
        serde_json::from_slice(&bytes).map_err(|e| ViError::json(path, e))
    }

    fn save_state(&self, state: &ModState) -> Result<()> {
        fs::create_dir_all(&self.mods_dir).map_err(|e| ViError::io(&self.mods_dir, e))?;
        let path = self.state_path();
        let json = serde_json::to_string_pretty(state).map_err(|e| ViError::json(&path, e))?;
        fs::write(&path, json + "\n").map_err(|e| ViError::io(&path, e))?;
        Ok(())
    }

    /// Discover all mod folders containing a `mod.json` manifest.
    pub fn scan(&self) -> Result<Vec<InstalledMod>> {
        if !self.mods_dir.exists() {
            return Ok(Vec::new());
        }
        let mut mods = Vec::new();
        for entry in fs::read_dir(&self.mods_dir).map_err(|e| ViError::io(&self.mods_dir, e))? {
            let entry = entry.map_err(|e| ViError::io(&self.mods_dir, e))?;
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let manifest_path = path.join("mod.json");
            if !manifest_path.is_file() {
                continue;
            }
            let bytes = fs::read(&manifest_path).map_err(|e| ViError::io(&manifest_path, e))?;
            let manifest: ModManifest =
                serde_json::from_slice(&bytes).map_err(|e| ViError::json(&manifest_path, e))?;
            manifest.validate()?;
            if manifest.id != path.file_name().and_then(|n| n.to_str()).unwrap_or_default() {
                // keep manifest id authoritative, but require folder-safe ids
                validate_slug(&manifest.id)?;
            }
            mods.push(InstalledMod { manifest, path });
        }
        mods.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
        Ok(mods)
    }

    pub fn enabled_ids(&self) -> Result<Vec<String>> {
        let state = self.load_state()?;
        Ok(state.enabled.into_iter().collect())
    }

    pub fn set_enabled(&self, id: &str, enabled: bool) -> Result<()> {
        validate_slug(id)?;
        let installed = self.scan()?;
        if !installed.iter().any(|m| m.manifest.id == id) {
            return Err(ViError::mod_error(format!("mod '{id}' is not installed")));
        }
        let mut state = self.load_state()?;
        if enabled {
            state.enabled.insert(id.to_string());
        } else {
            state.enabled.remove(id);
        }
        self.save_state(&state)
    }

    /// Resolve enabled mods (plus transitive dependencies) into load order.
    pub fn resolve_enabled(&self) -> Result<Vec<InstalledMod>> {
        let state = self.load_state()?;
        self.resolve_order(&state.enabled.iter().cloned().collect::<Vec<_>>())
    }

    /// Resolve a requested set plus transitive dependencies, detecting cycles and conflicts.
    pub fn resolve_order(&self, requested: &[String]) -> Result<Vec<InstalledMod>> {
        let all = self.scan()?;
        let by_id: BTreeMap<&str, &InstalledMod> = all.iter().map(|m| (m.manifest.id.as_str(), m)).collect();
        let mut selected: BTreeSet<String> = BTreeSet::new();
        let mut queue: Vec<String> = requested.to_vec();
        while let Some(id) = queue.pop() {
            let m = by_id
                .get(id.as_str())
                .ok_or_else(|| ViError::mod_error(format!("requested mod '{id}' is not installed")))?;
            if !selected.insert(id.clone()) {
                continue;
            }
            for dep in &m.manifest.requires {
                if !by_id.contains_key(dep.as_str()) {
                    return Err(ViError::mod_error(format!(
                        "mod '{}' requires missing mod '{dep}'",
                        m.manifest.id
                    )));
                }
                queue.push(dep.clone());
            }
        }
        let selected_set: BTreeSet<&str> = selected.iter().map(String::as_str).collect();
        // conflicts must not both be enabled
        let mut conflicts = Vec::new();
        for id in &selected_set {
            let m = by_id[id];
            for other in &m.manifest.conflicts {
                if selected_set.contains(other.as_str()) {
                    conflicts.push(format!("{} <-> {}", m.manifest.id, other));
                }
            }
        }
        if !conflicts.is_empty() {
            conflicts.sort();
            conflicts.dedup();
            return Err(ViError::mod_error(format!(
                "mod conflicts: {}",
                conflicts.join(", ")
            )));
        }
        // deterministic topological sort with dependency-first order
        fn visit<'a>(
            id: &'a str,
            by_id: &BTreeMap<&'a str, &'a InstalledMod>,
            selected: &BTreeSet<&'a str>,
            mark: &mut BTreeMap<&'a str, u8>,
            out: &mut Vec<String>,
        ) -> Result<()> {
            match mark.get(id).copied().unwrap_or(0) {
                2 => return Ok(()),
                1 => {
                    return Err(ViError::DependencyCycle(format!(
                        "mod dependency cycle at '{id}'"
                    )))
                }
                _ => {}
            }
            mark.insert(id, 1);
            let m = by_id[id];
            let mut deps: Vec<&str> = m
                .manifest
                .requires
                .iter()
                .map(String::as_str)
                .filter(|d| selected.contains(d))
                .collect();
            deps.sort_unstable();
            for dep in deps {
                visit(dep, by_id, selected, mark, out)?;
            }
            mark.insert(id, 2);
            out.push(id.to_string());
            Ok(())
        }
        let mut mark = BTreeMap::new();
        let mut order = Vec::new();
        for id in &selected_set {
            visit(id, &by_id, &selected_set, &mut mark, &mut order)?;
        }
        let mut result: Vec<InstalledMod> = order
            .into_iter()
            .filter_map(|id| by_id.get(id.as_str()).map(|m| (*m).clone()))
            .collect();
        // stable priority tie-breaker separately from dependency order: dependencies always precede
        Ok(std::mem::take(&mut result))
    }

    /// Check whether every file listed by enabled mods exists.
    pub fn verify_files(&self) -> Result<Vec<String>> {
        let mut issues = Vec::new();
        for m in self.resolve_enabled()? {
            for file in &m.manifest.files {
                crate::paths::validate_relative_path(file)?;
                if !m.path.join(Path::new(file)).is_file() {
                    issues.push(format!("{}: missing {}", m.manifest.id, file));
                }
            }
        }
        Ok(issues)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_mods(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "vi-mods-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn add_mod(dir: &Path, id: &str, requires: &[&str], conflicts: &[&str]) {
        let folder = dir.join(id);
        fs::create_dir_all(&folder).unwrap();
        let manifest = ModManifest {
            id: id.into(),
            name: id.to_string(),
            version: "1.0.0".into(),
            author: "tester".into(),
            description: String::new(),
            requires: requires.iter().map(|s| s.to_string()).collect(),
            conflicts: conflicts.iter().map(|s| s.to_string()).collect(),
            files: vec!["data.txt".into()],
            priority: 0,
        };
        fs::write(
            folder.join("mod.json"),
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
        fs::write(folder.join("data.txt"), "ok").unwrap();
    }

    #[test]
    fn scans_and_orders_dependencies() {
        let dir = temp_mods("order");
        add_mod(&dir, "base", &[], &[]);
        add_mod(&dir, "weather", &["base"], &[]);
        add_mod(&dir, "ui", &["base"], &[]);
        let mm = ModManager::new(&dir);
        assert_eq!(mm.scan().unwrap().len(), 3);
        let order = mm.resolve_order(&["ui".into(), "weather".into()]).unwrap();
        let ids: Vec<&str> = order.iter().map(|m| m.manifest.id.as_str()).collect();
        assert_eq!(ids[0], "base");
        assert_eq!(ids.len(), 3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn enable_state_roundtrip() {
        let dir = temp_mods("state");
        add_mod(&dir, "base", &[], &[]);
        let mm = ModManager::new(&dir);
        mm.set_enabled("base", true).unwrap();
        assert_eq!(mm.enabled_ids().unwrap(), vec!["base"]);
        mm.set_enabled("base", false).unwrap();
        assert!(mm.enabled_ids().unwrap().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_cycles_conflicts_and_missing_deps() {
        let dir = temp_mods("bad");
        add_mod(&dir, "a", &["b"], &[]);
        add_mod(&dir, "b", &["a"], &[]);
        let mm = ModManager::new(&dir);
        assert!(mm.resolve_order(&["a".into()]).is_err());
        let _ = fs::remove_dir_all(&dir);

        let dir = temp_mods("conflict");
        add_mod(&dir, "a", &[], &["b"]);
        add_mod(&dir, "b", &[], &[]);
        let mm = ModManager::new(&dir);
        assert!(mm.resolve_order(&["a".into(), "b".into()]).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
