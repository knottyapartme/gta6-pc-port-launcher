//! # vi-core
//!
//! Core engine for **VI Launcher**: manifest validation, SHA-256 integrity,
//! atomic installation, profiles, mod dependency resolution, server catalog
//! filtering, launch building and diagnostics. No GUI or network code lives here.

pub mod checksum;
pub mod config;
pub mod diagnostics;
pub mod error;
pub mod installer;
pub mod launcher;
pub mod manifest;
pub mod mods;
pub mod paths;
pub mod profile;
pub mod servers;
pub mod version;

pub use checksum::{sha256_bytes, sha256_file, verify_file, VerificationSummary};
pub use config::RuntimeConfig;
pub use diagnostics::{run_diagnostics, Check, CheckStatus, DiagnosticReport};
pub use error::{Result, ViError};
pub use installer::{
    apply_plan, build_plan, load_receipt, repair_plan, verify_install, InstallPlan, InstallReceipt,
    InstallReport, PlanAction,
};
pub use launcher::{build_launch_spec, spawn, LaunchSpec};
pub use manifest::{Component, ComponentKind, FileEntry, Manifest, MANIFEST_SCHEMA};
pub use mods::{InstalledMod, ModManager, ModManifest};
pub use paths::{validate_relative_path, validate_slug, InstallPaths};
pub use profile::{Profile, ProfileStore, Renderer, Resolution};
pub use servers::{filter_and_sort, load_servers, parse_servers, ServerEntry, ServerSort};
pub use version::{ensure_compatible, ReleaseChannel, VersionInfo};

/// Human-readable engine version reported by the CLI.
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
