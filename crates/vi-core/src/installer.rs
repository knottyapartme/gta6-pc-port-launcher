//! Manifest-driven install planning, atomic apply, receipts, verification and repair.

use crate::checksum::{sha256_bytes, sha256_file, verify_file, VerificationSummary};
use crate::error::{Result, ViError};
use crate::manifest::{FileEntry, Manifest};
use crate::paths::InstallPaths;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum PlanAction {
    EnsureDir {
        path: String,
    },
    Copy {
        path: String,
        size: u64,
        sha256: String,
        executable: bool,
    },
    VerifyExisting {
        path: String,
        size: u64,
        sha256: String,
    },
}

impl PlanAction {
    pub fn path(&self) -> &str {
        match self {
            Self::EnsureDir { path } | Self::Copy { path, .. } | Self::VerifyExisting { path, .. } => path,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstallPlan {
    pub manifest_id: String,
    pub manifest_version: String,
    pub target: String,
    pub components: Vec<String>,
    pub actions: Vec<PlanAction>,
    pub total_bytes: u64,
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstalledFile {
    pub path: String,
    pub sha256: String,
    pub size: u64,
    pub component: Option<String>,
    pub executable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstallReceipt {
    pub schema: u32,
    pub manifest_id: String,
    pub manifest_version: String,
    pub target: String,
    pub installed_at_unix: u64,
    pub components: Vec<String>,
    pub files: Vec<InstalledFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct InstallReport {
    pub dry_run: bool,
    pub copied_files: usize,
    pub verified_existing: usize,
    pub bytes_written: u64,
    pub receipt_written: bool,
    pub actions: Vec<String>,
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Build an install plan without touching the target tree.
pub fn build_plan(
    manifest: &Manifest,
    paths: &InstallPaths,
    package_root: &Path,
    requested_components: &[String],
    dry_run: bool,
) -> Result<InstallPlan> {
    manifest.validate()?;
    if !package_root.is_dir() {
        return Err(ViError::Verification(format!(
            "package directory '{}' does not exist",
            package_root.display()
        )));
    }
    let components = manifest.select_components(requested_components)?;
    let selected_files = manifest.files_for_components(&components);
    let mut actions = vec![PlanAction::EnsureDir { path: ".vi".into() }];
    let mut total_bytes = 0u64;

    for file in selected_files {
        let source = package_root.join(&file.path);
        let target = paths.safe_join(&file.path)?;
        total_bytes += file.size;
        if target.is_file() {
            let actual = sha256_file(&target)?;
            if actual == file.sha256.to_ascii_lowercase() {
                actions.push(PlanAction::VerifyExisting {
                    path: file.path.clone(),
                    size: file.size,
                    sha256: file.sha256.clone(),
                });
                continue;
            }
        }
        if !source.is_file() {
            return Err(ViError::Verification(format!(
                "package file '{}' is missing from '{}'",
                file.path,
                package_root.display()
            )));
        }
        actions.push(PlanAction::Copy {
            path: file.path.clone(),
            size: file.size,
            sha256: file.sha256.clone(),
            executable: file.executable,
        });
    }

    Ok(InstallPlan {
        manifest_id: manifest.id.clone(),
        manifest_version: manifest.version.clone(),
        target: manifest.target.clone(),
        components,
        actions,
        total_bytes,
        dry_run,
    })
}

/// Copy one verified file atomically (temp file in destination dir + rename).
fn copy_verified(source: &Path, target: &Path, expected: &str, executable: bool) -> Result<u64> {
    if !source.is_file() {
        return Err(ViError::Verification(format!(
            "source file '{}' is missing",
            source.display()
        )));
    }
    let actual = sha256_file(source)?;
    let expected_norm = expected.trim().to_ascii_lowercase();
    if actual != expected_norm {
        return Err(ViError::ChecksumMismatch {
            path: source.to_path_buf(),
            expected: expected_norm,
            actual,
        });
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| ViError::io(parent, e))?;
    }
    let tmp = target.with_extension(format!("tmp-{}", std::process::id()));
    fs::copy(source, &tmp).map_err(|e| ViError::io(&tmp, e))?;
    let _ = executable;
    fs::rename(&tmp, target).map_err(|e| ViError::io(target, e))?;
    Ok(fs::metadata(target).map_err(|e| ViError::io(target, e))?.len())
}

/// Apply a plan and write the integrity receipt. `dry_run` plans report only.
pub fn apply_plan(
    plan: &InstallPlan,
    manifest: &Manifest,
    paths: &InstallPaths,
    package_root: &Path,
) -> Result<InstallReport> {
    if plan.dry_run {
        return Ok(InstallReport {
            dry_run: true,
            actions: plan.actions.iter().map(|a| a.path().to_string()).collect(),
            ..Default::default()
        });
    }
    paths.ensure_layout()?;
    // Ensure `.vi` exists because InstallPaths uses `.vi` state dir in rebuilt layout.
    fs::create_dir_all(paths.state_dir()).map_err(|e| ViError::io(paths.state_dir(), e))?;
    let mut report = InstallReport {
        dry_run: false,
        ..Default::default()
    };
    for action in &plan.actions {
        match action {
            PlanAction::EnsureDir { path } => {
                let dir = paths.safe_join(path)?;
                fs::create_dir_all(&dir).map_err(|e| ViError::io(&dir, e))?;
                report.actions.push(format!("mkdir {}", path));
            }
            PlanAction::Copy {
                path,
                size,
                sha256,
                executable,
            } => {
                let target = paths.safe_join(path)?;
                let source = package_root.join(path);
                let written = copy_verified(&source, &target, sha256, *executable)?;
                let _ = size;
                report.copied_files += 1;
                report.bytes_written += written;
                report.actions.push(format!("copy {}", path));
            }
            PlanAction::VerifyExisting { path, sha256, .. } => {
                let target = paths.safe_join(path)?;
                verify_file(&target, sha256)?;
                report.verified_existing += 1;
                report.actions.push(format!("verify {}", path));
            }
        }
    }
    let selected = manifest.files_for_components(&plan.components);
    let receipt = InstallReceipt {
        schema: 1,
        manifest_id: manifest.id.clone(),
        manifest_version: manifest.version.clone(),
        target: manifest.target.clone(),
        installed_at_unix: now_unix(),
        components: plan.components.clone(),
        files: selected
            .into_iter()
            .map(|f: &FileEntry| InstalledFile {
                path: f.path.clone(),
                sha256: f.sha256.to_ascii_lowercase(),
                size: f.size,
                component: f.component.clone(),
                executable: f.executable,
            })
            .collect(),
    };
    save_receipt(paths, &receipt)?;
    report.receipt_written = true;
    Ok(report)
}

pub fn save_receipt(paths: &InstallPaths, receipt: &InstallReceipt) -> Result<()> {
    let path = paths.receipt_file();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| ViError::io(parent, e))?;
    }
    let json = serde_json::to_string_pretty(receipt).map_err(|e| ViError::json(&path, e))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json + "\n").map_err(|e| ViError::io(&tmp, e))?;
    fs::rename(&tmp, &path).map_err(|e| ViError::io(&path, e))?;
    Ok(())
}

pub fn load_receipt(paths: &InstallPaths) -> Result<InstallReceipt> {
    let path = paths.receipt_file();
    let bytes = fs::read(&path).map_err(|e| ViError::io(&path, e))?;
    let receipt: InstallReceipt = serde_json::from_slice(&bytes).map_err(|e| ViError::json(&path, e))?;
    if receipt.schema != 1 {
        return Err(ViError::Verification(format!(
            "unsupported receipt schema {}",
            receipt.schema
        )));
    }
    Ok(receipt)
}

/// Verify every file recorded in the receipt.
pub fn verify_install(paths: &InstallPaths) -> Result<VerificationSummary> {
    let receipt = load_receipt(paths)?;
    let mut summary = VerificationSummary::default();
    for file in &receipt.files {
        let target = paths.safe_join(&file.path)?;
        summary.record(&file.path, &file.sha256, &target)?;
    }
    Ok(summary)
}

/// Build a repair plan for missing or modified files from the current receipt.
pub fn repair_plan(
    manifest: &Manifest,
    paths: &InstallPaths,
    package_root: &Path,
    dry_run: bool,
) -> Result<InstallPlan> {
    let receipt = load_receipt(paths)?;
    if receipt.manifest_id != manifest.id || receipt.manifest_version != manifest.version {
        return Err(ViError::Verification(format!(
            "receipt is for {} {}, but manifest is {} {}",
            receipt.manifest_id, receipt.manifest_version, manifest.id, manifest.version
        )));
    }
    build_plan(manifest, paths, package_root, &receipt.components, dry_run)
}

/// Record a content checksum directly (useful for tooling and tests).
pub fn checksum_entry(relative: &str, bytes: &[u8]) -> FileEntry {
    FileEntry {
        path: relative.to_string(),
        sha256: sha256_bytes(bytes),
        size: bytes.len() as u64,
        component: None,
        executable: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Manifest;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "vi-installer-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn fixture(name: &str) -> (Manifest, std::path::PathBuf, InstallPaths) {
        let base = temp_dir(name);
        let package = base.join("package");
        let root = base.join("root");
        fs::create_dir_all(package.join("shaders")).unwrap();
        let exe = b"MZ fake game";
        let shader = b"// neon shader";
        fs::write(package.join("VI.exe"), exe).unwrap();
        fs::write(package.join("shaders/vice.slang"), shader).unwrap();
        let json = format!(
            r#"{{
              "schema": 1, "id": "vi.runtime", "name": "VI Runtime", "version": "1.0.0",
              "game_version": "1.0", "target": "windows-x64", "entrypoint": "VI.exe",
              "components": [
                {{"id":"core","name":"Core","version":"1.0.0","files":["VI.exe"]}},
                {{"id":"render","name":"Renderer","version":"1.0.0","files":["shaders/vice.slang"],"requires":["core"]}}
              ],
              "files": [
                {{"path":"VI.exe","sha256":"{}","size":{},"component":"core","executable":true}},
                {{"path":"shaders/vice.slang","sha256":"{}","size":{},"component":"render"}}
              ]
            }}"#,
            sha256_bytes(exe),
            exe.len(),
            sha256_bytes(shader),
            shader.len()
        );
        let manifest = Manifest::parse_str(&json).unwrap();
        (manifest, package, InstallPaths::new(root))
    }

    #[test]
    fn plan_apply_verify_and_repair() {
        let (manifest, package, paths) = fixture("full");
        let plan = build_plan(&manifest, &paths, &package, &[], false).unwrap();
        assert_eq!(plan.components, vec!["core", "render"]);
        assert_eq!(plan.total_bytes, 26);
        let report = apply_plan(&plan, &manifest, &paths, &package).unwrap();
        assert_eq!(report.copied_files, 2);
        assert!(report.receipt_written);
        assert!(paths.safe_join("VI.exe").unwrap().is_file());
        let summary = verify_install(&paths).unwrap();
        assert!(summary.ok());
        assert_eq!(summary.matched, 2);
        // corrupt one file and repair
        fs::write(paths.safe_join("shaders/vice.slang").unwrap(), b"tampered").unwrap();
        let bad = verify_install(&paths).unwrap();
        assert!(!bad.ok());
        let repair = repair_plan(&manifest, &paths, &package, false).unwrap();
        apply_plan(&repair, &manifest, &paths, &package).unwrap();
        assert!(verify_install(&paths).unwrap().ok());
        let _ = fs::remove_dir_all(paths.root().parent().unwrap());
    }

    #[test]
    fn dry_run_writes_nothing() {
        let (manifest, package, paths) = fixture("dry");
        let plan = build_plan(&manifest, &paths, &package, &["render".into()], true).unwrap();
        assert_eq!(plan.components, vec!["core", "render"]);
        let report = apply_plan(&plan, &manifest, &paths, &package).unwrap();
        assert!(report.dry_run);
        assert!(!paths.root().exists());
        let _ = fs::remove_dir_all(paths.root().parent().unwrap());
    }
}
