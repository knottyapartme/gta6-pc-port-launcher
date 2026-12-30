//! Health checks shown by `vi-launcher doctor`.

use crate::error::{Result, ViError};
use crate::installer::verify_install;
use crate::manifest::Manifest;
use crate::mods::ModManager;
use crate::paths::InstallPaths;
use crate::profile::ProfileStore;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Check {
    pub name: String,
    pub status: CheckStatus,
    pub summary: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct DiagnosticReport {
    pub checks: Vec<Check>,
}

impl DiagnosticReport {
    pub fn healthy(&self) -> bool {
        !self.checks.iter().any(|c| c.status == CheckStatus::Fail)
    }

    pub fn count(&self, status: CheckStatus) -> usize {
        self.checks.iter().filter(|c| c.status == status).count()
    }

    fn push(
        &mut self,
        name: &str,
        status: CheckStatus,
        summary: impl Into<String>,
        detail: impl Into<String>,
    ) {
        self.checks.push(Check {
            name: name.into(),
            status,
            summary: summary.into(),
            detail: detail.into(),
        });
    }
}

/// Run all read-only health checks for an install root.
pub fn run_diagnostics(paths: &InstallPaths, manifest_override: Option<&Path>) -> DiagnosticReport {
    let mut report = DiagnosticReport::default();

    let writable = paths.ensure_layout().is_ok();
    report.push(
        "Install root",
        if writable {
            CheckStatus::Pass
        } else {
            CheckStatus::Fail
        },
        paths.root().display().to_string(),
        if writable {
            "writable"
        } else {
            "cannot create layout"
        },
    );

    let manifest_path = manifest_override
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| paths.manifest_file());
    let manifest = if manifest_path.is_file() {
        match Manifest::from_file(&manifest_path) {
            Ok(m) => {
                report.push(
                    "Manifest",
                    CheckStatus::Pass,
                    "valid",
                    format!(
                        "schema v{} · {} components · {} files",
                        m.schema,
                        m.components.len(),
                        m.files.len()
                    ),
                );
                Some(m)
            }
            Err(e) => {
                report.push("Manifest", CheckStatus::Fail, "invalid", e.to_string());
                None
            }
        }
    } else {
        report.push(
            "Manifest",
            CheckStatus::Warn,
            "not installed",
            format!("{} is missing", manifest_path.display()),
        );
        None
    };

    if manifest.is_some() && paths.is_installed() {
        match verify_install(paths) {
            Ok(summary) if summary.ok() => report.push(
                "Checksums",
                CheckStatus::Pass,
                format!("{}/{} verified", summary.matched, summary.total),
                "receipt integrity clean",
            ),
            Ok(summary) => report.push(
                "Checksums",
                if summary.total == 0 {
                    CheckStatus::Warn
                } else {
                    CheckStatus::Fail
                },
                format!("{}/{} verified", summary.matched, summary.total),
                format!(
                    "{} missing · {} mismatched",
                    summary.missing.len(),
                    summary.mismatched.len()
                ),
            ),
            Err(e) => report.push(
                "Checksums",
                CheckStatus::Fail,
                "verification error",
                e.to_string(),
            ),
        }
    } else {
        report.push(
            "Checksums",
            CheckStatus::Warn,
            "no receipt",
            "install first or run repair",
        );
    }

    let manager = ModManager::new(paths.mods_dir());
    match manager.scan() {
        Ok(mods) => match manager.resolve_enabled() {
            Ok(order) => report.push(
                "Mod graph",
                CheckStatus::Pass,
                format!("{} installed · {} active", mods.len(), order.len()),
                "load order resolved",
            ),
            Err(e) => report.push("Mod graph", CheckStatus::Fail, "resolution failed", e.to_string()),
        },
        Err(e) => report.push("Mod graph", CheckStatus::Fail, "scan failed", e.to_string()),
    }

    let profiles = ProfileStore::new(paths.profiles_dir());
    match profiles.list() {
        Ok(list) => report.push(
            "Profiles",
            CheckStatus::Pass,
            format!("{} saved", list.len()),
            list.join(", "),
        ),
        Err(e) => report.push("Profiles", CheckStatus::Fail, "read failed", e.to_string()),
    }

    if let Some(manifest) = manifest {
        match paths.safe_join(&manifest.entrypoint) {
            Ok(exe) if exe.is_file() => report.push(
                "Entrypoint",
                CheckStatus::Pass,
                manifest.entrypoint.clone(),
                "executable present",
            ),
            Ok(exe) => report.push(
                "Entrypoint",
                CheckStatus::Fail,
                manifest.entrypoint.clone(),
                format!("{} missing", exe.display()),
            ),
            Err(e) => report.push(
                "Entrypoint",
                CheckStatus::Fail,
                manifest.entrypoint.clone(),
                e.to_string(),
            ),
        }
    }

    if let Ok(entries) = fs::read_dir(paths.logs_dir()) {
        let count = entries.flatten().count();
        if count > 8 {
            report.push(
                "Logs",
                CheckStatus::Warn,
                format!("{count} files"),
                "consider clearing old logs",
            );
        }
    }
    report
}

/// Ensure a string is safe for log messages without leaking control characters.
pub fn sanitize_detail(value: &str) -> String {
    value.chars().filter(|c| !c.is_control()).take(240).collect()
}

#[allow(dead_code)]
fn _result_alias_check() -> Result<()> {
    Err(ViError::Verification("unused".into()))
}
