//! Install manifest schema, validation, component selection and dependency ordering.

use crate::checksum::is_valid_sha256_hex;
use crate::error::{Result, ViError};
use crate::paths::validate_relative_path;
use crate::paths::validate_slug;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Supported manifest schema version.
pub const MANIFEST_SCHEMA: u32 = 1;

/// High-level role of a component.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ComponentKind {
    #[default]
    Core,
    Runtime,
    Content,
    Audio,
    Tooling,
    ModLoader,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Component {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub kind: ComponentKind,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub optional: bool,
    /// `None` means enabled by default unless the component is optional.
    #[serde(default)]
    pub enabled_by_default: Option<bool>,
}

impl Component {
    pub fn is_enabled_by_default(&self) -> bool {
        match self.enabled_by_default {
            Some(value) => value,
            None => !self.optional,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileEntry {
    /// Portable path relative to the install root, forward slashes only.
    pub path: String,
    pub sha256: String,
    pub size: u64,
    #[serde(default)]
    pub component: Option<String>,
    #[serde(default)]
    pub executable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct ManifestMetadata {
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub homepage: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Complete installer manifest describing one community PC port package.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Manifest {
    pub schema: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub channel: Option<String>,
    pub game_version: String,
    pub target: String,
    pub entrypoint: String,
    #[serde(default)]
    pub components: Vec<Component>,
    #[serde(default)]
    pub files: Vec<FileEntry>,
    #[serde(default)]
    pub metadata: ManifestMetadata,
}

impl Manifest {
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let bytes = std::fs::read(path).map_err(|e| ViError::io(path, e))?;
        let manifest: Self = serde_json::from_slice(&bytes).map_err(|e| ViError::json(path, e))?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn parse_str(json: &str) -> Result<Self> {
        let manifest: Self = serde_json::from_str(json)
            .map_err(|e| ViError::Manifest(format!("unable to parse manifest JSON: {e}")))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Validate schema, identifiers, paths, hashes, references and dependency graph.
    pub fn validate(&self) -> Result<()> {
        if self.schema != MANIFEST_SCHEMA {
            return Err(ViError::UnsupportedSchema(self.schema));
        }
        if self.id.trim().is_empty()
            || !self
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        {
            return Err(ViError::Manifest(format!(
                "manifest id '{}' contains unsupported characters",
                self.id
            )));
        }
        if self.name.trim().is_empty() {
            return Err(ViError::Manifest("manifest name cannot be empty".into()));
        }
        semver::Version::parse(&self.version).map_err(|e| ViError::Version {
            value: self.version.clone(),
            reason: e.to_string(),
        })?;
        if self.target.trim().is_empty() || self.game_version.trim().is_empty() {
            return Err(ViError::Manifest("target and game_version are required".into()));
        }
        validate_relative_path(&self.entrypoint)?;

        let mut component_ids = BTreeMap::new();
        for component in &self.components {
            validate_slug(&component.id)
                .map_err(|_| ViError::Manifest(format!("invalid component id '{}'", component.id)))?;
            if component_ids.insert(component.id.clone(), component).is_some() {
                return Err(ViError::Manifest(format!(
                    "duplicate component id '{}'",
                    component.id
                )));
            }
            if component.name.trim().is_empty() {
                return Err(ViError::Manifest(format!(
                    "component '{}' has an empty name",
                    component.id
                )));
            }
            semver::Version::parse(&component.version).map_err(|e| ViError::Version {
                value: component.version.clone(),
                reason: format!("component '{}': {e}", component.id),
            })?;
        }

        let mut file_paths = BTreeSet::new();
        for file in &self.files {
            validate_relative_path(&file.path)?;
            if !is_valid_sha256_hex(&file.sha256) {
                return Err(ViError::Manifest(format!(
                    "file '{}' has an invalid sha256 digest",
                    file.path
                )));
            }
            if !file_paths.insert(file.path.clone()) {
                return Err(ViError::Manifest(format!("duplicate file path '{}'", file.path)));
            }
            if let Some(component) = &file.component {
                if !component_ids.contains_key(component) {
                    return Err(ViError::Manifest(format!(
                        "file '{}' references unknown component '{}'",
                        file.path, component
                    )));
                }
            }
        }
        if !file_paths.contains(&self.entrypoint) {
            return Err(ViError::Manifest(format!(
                "entrypoint '{}' is not listed in files",
                self.entrypoint
            )));
        }

        for component in &self.components {
            for required in &component.requires {
                if !component_ids.contains_key(required) {
                    return Err(ViError::Manifest(format!(
                        "component '{}' requires unknown component '{}'",
                        component.id, required
                    )));
                }
                if required == &component.id {
                    return Err(ViError::DependencyCycle(component.id.clone()));
                }
            }
            for path in &component.files {
                validate_relative_path(path)?;
                if !file_paths.contains(path) {
                    return Err(ViError::Manifest(format!(
                        "component '{}' references missing file '{}'",
                        component.id, path
                    )));
                }
            }
        }

        // Detect cycles across the full component graph.
        let all_ids: Vec<String> = component_ids.keys().cloned().collect();
        self.resolve_order(&all_ids)?;
        Ok(())
    }

    /// Return components selected by default (all non-optional components unless overridden).
    pub fn default_component_ids(&self) -> Vec<String> {
        self.components
            .iter()
            .filter(|c| c.is_enabled_by_default())
            .map(|c| c.id.clone())
            .collect()
    }

    /// Select requested components (or defaults when empty), pull in transitive
    /// dependencies, and return them in deterministic topological install order.
    pub fn select_components(&self, requested: &[String]) -> Result<Vec<String>> {
        let known: BTreeSet<&str> = self.components.iter().map(|c| c.id.as_str()).collect();
        let mut selected = BTreeSet::new();
        if requested.is_empty() {
            for id in self.default_component_ids() {
                selected.insert(id);
            }
        } else {
            for id in requested {
                if !known.contains(id.as_str()) {
                    return Err(ViError::UnknownComponent(id.clone()));
                }
                selected.insert(id.clone());
            }
        }
        // Pull in dependencies transitively.
        let mut stack: Vec<String> = selected.iter().cloned().collect();
        while let Some(id) = stack.pop() {
            let component = self
                .components
                .iter()
                .find(|c| c.id == id)
                .ok_or_else(|| ViError::UnknownComponent(id.clone()))?;
            for dep in &component.requires {
                if !known.contains(dep.as_str()) {
                    return Err(ViError::Manifest(format!(
                        "component '{}' requires unknown component '{}'",
                        component.id, dep
                    )));
                }
                if selected.insert(dep.clone()) {
                    stack.push(dep.clone());
                }
            }
        }
        let ordered_ids: Vec<String> = selected.into_iter().collect();
        self.resolve_order(&ordered_ids)
    }

    /// Topological sort (dependencies first) with deterministic alphabetical order.
    pub fn resolve_order(&self, selected: &[String]) -> Result<Vec<String>> {
        let map: BTreeMap<&str, &Component> = self.components.iter().map(|c| (c.id.as_str(), c)).collect();
        let selected_set: BTreeSet<&str> = selected.iter().map(String::as_str).collect();
        let mut state: BTreeMap<&str, u8> = BTreeMap::new(); // 1 = visiting, 2 = done
        let mut order = Vec::with_capacity(selected.len());

        fn visit<'a>(
            id: &'a str,
            map: &BTreeMap<&'a str, &'a Component>,
            selected: &BTreeSet<&'a str>,
            state: &mut BTreeMap<&'a str, u8>,
            order: &mut Vec<String>,
            trail: &mut Vec<String>,
        ) -> Result<()> {
            match state.get(id).copied().unwrap_or(0) {
                2 => return Ok(()),
                1 => {
                    trail.push(id.to_string());
                    return Err(ViError::DependencyCycle(trail.join(" -> ")));
                }
                _ => {}
            }
            let component = map
                .get(id)
                .ok_or_else(|| ViError::UnknownComponent(id.to_string()))?;
            state.insert(id, 1);
            trail.push(id.to_string());
            let mut deps: Vec<&str> = component
                .requires
                .iter()
                .map(String::as_str)
                .filter(|d| selected.contains(d))
                .collect();
            deps.sort_unstable();
            for dep in deps {
                visit(dep, map, selected, state, order, trail)?;
            }
            trail.pop();
            state.insert(id, 2);
            order.push(id.to_string());
            Ok(())
        }

        let mut sorted_selected: Vec<&str> = selected_set.iter().copied().collect();
        sorted_selected.sort_unstable();
        for id in sorted_selected {
            let mut trail = Vec::new();
            visit(id, &map, &selected_set, &mut state, &mut order, &mut trail)?;
        }
        Ok(order)
    }

    /// Files belonging to the selected components (unscoped files are always included).
    pub fn files_for_components(&self, selected: &[String]) -> Vec<&FileEntry> {
        let set: BTreeSet<&str> = selected.iter().map(String::as_str).collect();
        self.files
            .iter()
            .filter(|f| match &f.component {
                Some(c) => set.contains(c.as_str()),
                None => true,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_manifest_json() -> String {
        r#"{
          "schema": 1,
          "id": "vi.runtime",
          "name": "VI Runtime",
          "version": "1.0.0",
          "game_version": "1.0",
          "target": "windows-x64",
          "entrypoint": "VI.exe",
          "components": [
            {"id":"core","name":"Core","version":"1.0.0","files":["VI.exe"],"requires":[]},
            {"id":"render","name":"Renderer","version":"1.0.0","files":["shaders/vice.slang"],"requires":["core"]},
            {"id":"audio","name":"Audio Pack","version":"1.0.0","files":["audio/banks.pak"],"requires":["core"],"optional":true}
          ],
          "files": [
            {"path":"VI.exe","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","size":10,"component":"core","executable":true},
            {"path":"shaders/vice.slang","sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","size":20,"component":"render"},
            {"path":"audio/banks.pak","sha256":"cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc","size":30,"component":"audio"}
          ]
        }"#.to_string()
    }

    #[test]
    fn parses_and_validates_manifest() {
        let manifest = Manifest::parse_str(&sample_manifest_json()).unwrap();
        assert_eq!(manifest.schema, 1);
        assert_eq!(manifest.components.len(), 3);
        assert_eq!(manifest.default_component_ids(), vec!["core", "render"]);
    }

    #[test]
    fn resolves_default_and_requested_components_with_deps() {
        let manifest = Manifest::parse_str(&sample_manifest_json()).unwrap();
        assert_eq!(manifest.select_components(&[]).unwrap(), vec!["core", "render"]);
        assert_eq!(
            manifest.select_components(&["render".to_string()]).unwrap(),
            vec!["core", "render"]
        );
        assert_eq!(
            manifest.select_components(&["audio".to_string()]).unwrap(),
            vec!["core", "audio"]
        );
        assert!(matches!(
            manifest.select_components(&["missing".to_string()]),
            Err(ViError::UnknownComponent(_))
        ));
    }

    #[test]
    fn rejects_unsupported_schema_and_unsafe_paths() {
        let mut manifest = Manifest::parse_str(&sample_manifest_json()).unwrap();
        manifest.schema = 99;
        assert!(matches!(manifest.validate(), Err(ViError::UnsupportedSchema(99))));

        let mut manifest = Manifest::parse_str(&sample_manifest_json()).unwrap();
        manifest.files[1].path = "../escape.slang".into();
        assert!(matches!(manifest.validate(), Err(ViError::UnsafePath(_))));
    }

    #[test]
    fn detects_dependency_cycles_and_duplicate_files() {
        let mut manifest = Manifest::parse_str(&sample_manifest_json()).unwrap();
        manifest.components[0].requires = vec!["render".into()];
        let err = manifest.validate().unwrap_err();
        assert!(matches!(err, ViError::DependencyCycle(_)));

        let mut manifest = Manifest::parse_str(&sample_manifest_json()).unwrap();
        manifest.files.push(manifest.files[0].clone());
        assert!(manifest.validate().is_err());
    }

    #[test]
    fn rejects_unknown_file_component_and_bad_hash() {
        let mut manifest = Manifest::parse_str(&sample_manifest_json()).unwrap();
        manifest.files[0].component = Some("ghost".into());
        assert!(manifest.validate().is_err());

        let mut manifest = Manifest::parse_str(&sample_manifest_json()).unwrap();
        manifest.files[0].sha256 = "not-a-hash".into();
        assert!(manifest.validate().is_err());
    }
}
