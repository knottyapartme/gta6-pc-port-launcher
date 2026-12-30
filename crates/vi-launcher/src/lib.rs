//! Command line interface for VI Launcher.

use anyhow::{bail, Context, Result};
use clap::{Args, Parser, Subcommand};
use serde::Serialize;
use std::path::PathBuf;
use vi_core::{
    apply_plan, build_launch_spec, build_plan, filter_and_sort, parse_servers, repair_plan, run_diagnostics,
    spawn, verify_install, InstallPaths, Manifest, ModManager, Profile, ProfileStore, Renderer, Resolution,
    RuntimeConfig, ServerSort, ENGINE_VERSION,
};

#[derive(Debug, Parser)]
#[command(
    name = "vi-launcher",
    version,
    about = "VI Launcher — Rust installer, runtime manager and mod launcher",
    long_about = "Unofficial community PC port installer, integrity verifier and mod launcher for GTA VI community packages. Bring your own legally owned game files."
)]
pub struct Cli {
    /// Install root (defaults to ~/Games/VI or $VI_ROOT).
    #[arg(long, global = true, env = "VI_ROOT")]
    pub root: Option<PathBuf>,

    /// Emit machine-readable JSON where supported.
    #[arg(long, global = true)]
    pub json: bool,

    /// Increase log detail.
    #[arg(long, short = 'v', global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Run install / receipt / mod / profile health checks.
    Doctor {
        /// Validate this manifest instead of <root>/manifest.json.
        #[arg(long)]
        manifest: Option<PathBuf>,
    },
    /// Plan and apply a manifest-driven installation.
    Install {
        manifest: PathBuf,
        #[arg(long)]
        package: PathBuf,
        /// Component id to include (repeatable); defaults to manifest defaults.
        #[arg(long = "component")]
        components: Vec<String>,
        #[arg(long)]
        dry_run: bool,
    },
    /// Verify installed files against the integrity receipt.
    Verify,
    /// Rebuild missing / modified files using the receipt.
    Repair {
        manifest: PathBuf,
        #[arg(long)]
        package: PathBuf,
        #[arg(long)]
        dry_run: bool,
    },
    /// Build a launch command from manifest + profile, then spawn unless dry-run.
    Launch {
        #[arg(long)]
        manifest: Option<PathBuf>,
        #[arg(long)]
        profile: Option<String>,
        #[arg(long)]
        dry_run: bool,
    },
    /// Manage launch profiles.
    Profiles {
        #[command(subcommand)]
        command: ProfileCommand,
    },
    /// Manage installed mods and load order.
    Mods {
        #[command(subcommand)]
        command: ModCommand,
    },
    /// Validate or inspect manifests.
    Manifest {
        #[command(subcommand)]
        command: ManifestCommand,
    },
    /// Filter and sort a community server catalog.
    Servers {
        file: PathBuf,
        #[arg(long)]
        query: Option<String>,
        #[arg(long)]
        region: Option<String>,
        #[arg(long)]
        max_ping: Option<u32>,
        #[arg(long)]
        available: bool,
        #[arg(long, default_value = "players")]
        sort: String,
        #[arg(long)]
        limit: Option<usize>,
    },
    /// Print version information.
    Version,
}

#[derive(Debug, Subcommand)]
pub enum ProfileCommand {
    List,
    Show {
        name: String,
    },
    Create {
        name: String,
        #[arg(long, default_value = "vulkan")]
        renderer: String,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
        #[arg(long)]
        fps: Option<u32>,
        #[arg(long)]
        mods: Vec<String>,
    },
    Delete {
        name: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum ModCommand {
    List,
    Order,
    Enable { id: String },
    Disable { id: String },
    Verify,
}

#[derive(Debug, Subcommand)]
pub enum ManifestCommand {
    Validate { file: PathBuf },
    Show { file: PathBuf },
}

#[derive(Debug, Clone, Args)]
pub struct ServerQuery {
    pub query: Option<String>,
    pub region: Option<String>,
    pub max_ping: Option<u32>,
    pub available: bool,
    pub sort: String,
    pub limit: Option<usize>,
}

pub fn default_root() -> PathBuf {
    if let Ok(value) = std::env::var("VI_ROOT") {
        if !value.trim().is_empty() {
            return PathBuf::from(value);
        }
    }
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Games")
        .join("VI")
}

fn print_json<T: Serialize>(value: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn status_word(ok: bool) -> &'static str {
    if ok {
        "PASS"
    } else {
        "FAIL"
    }
}

pub fn run(cli: Cli) -> Result<()> {
    let root = cli.root.clone().unwrap_or_else(default_root);
    let paths = InstallPaths::new(root);
    let json = cli.json;

    match cli.command {
        Commands::Doctor { manifest } => {
            let report = run_diagnostics(&paths, manifest.as_deref());
            if json {
                print_json(&report)?;
            } else {
                for check in &report.checks {
                    let icon = match check.status {
                        vi_core::CheckStatus::Pass => "PASS",
                        vi_core::CheckStatus::Warn => "WARN",
                        vi_core::CheckStatus::Fail => "FAIL",
                    };
                    println!("[{icon}] {:<14} {} — {}", check.name, check.summary, check.detail);
                }
                println!(
                    "RESULT: {} ({} pass, {} warn, {} fail)",
                    if report.healthy() {
                        "healthy"
                    } else {
                        "issues found"
                    },
                    report.count(vi_core::CheckStatus::Pass),
                    report.count(vi_core::CheckStatus::Warn),
                    report.count(vi_core::CheckStatus::Fail),
                );
            }
            if !report.healthy() {
                bail!("diagnostics found failures");
            }
        }
        Commands::Install {
            manifest,
            package,
            components,
            dry_run,
        } => {
            let manifest_data = Manifest::from_file(&manifest)
                .with_context(|| format!("loading manifest {}", manifest.display()))?;
            let plan = build_plan(&manifest_data, &paths, &package, &components, dry_run)?;
            if json {
                print_json(&plan)?;
            } else {
                println!(
                    "PLAN {} {} -> {}",
                    plan.manifest_id,
                    plan.manifest_version,
                    paths.root().display()
                );
                println!("components: {}", plan.components.join(", "));
                println!("actions: {} · bytes: {}", plan.actions.len(), plan.total_bytes);
                for action in &plan.actions {
                    match action {
                        vi_core::PlanAction::EnsureDir { path } => println!("  mkdir  {path}"),
                        vi_core::PlanAction::Copy { path, size, .. } => {
                            println!("  copy   {path} ({size} bytes)")
                        }
                        vi_core::PlanAction::VerifyExisting { path, .. } => {
                            println!("  verify {path}")
                        }
                    }
                }
            }
            if !dry_run {
                let report = apply_plan(&plan, &manifest_data, &paths, &package)?;
                if json {
                    print_json(&report)?;
                } else {
                    println!(
                        "INSTALLED copied={} verified={} bytes={} receipt={}",
                        report.copied_files,
                        report.verified_existing,
                        report.bytes_written,
                        report.receipt_written
                    );
                }
            } else if !json {
                println!("dry-run complete — nothing written");
            }
        }
        Commands::Verify => {
            let summary = verify_install(&paths)?;
            if json {
                print_json(&summary)?;
            } else {
                println!(
                    "VERIFY {}/{} matched · {} missing · {} mismatched",
                    summary.matched,
                    summary.total,
                    summary.missing.len(),
                    summary.mismatched.len()
                );
            }
            if !summary.ok() {
                bail!("verification failed");
            }
        }
        Commands::Repair {
            manifest,
            package,
            dry_run,
        } => {
            let manifest_data = Manifest::from_file(&manifest)?;
            let plan = repair_plan(&manifest_data, &paths, &package, dry_run)?;
            if json && dry_run {
                print_json(&plan)?;
            } else if !json {
                println!("REPAIR plan actions={} dry_run={}", plan.actions.len(), dry_run);
            }
            if !dry_run {
                let report = apply_plan(&plan, &manifest_data, &paths, &package)?;
                if json {
                    print_json(&report)?;
                } else {
                    println!(
                        "REPAIRED copied={} verified={}",
                        report.copied_files, report.verified_existing
                    );
                }
            }
        }
        Commands::Launch {
            manifest,
            profile,
            dry_run,
        } => {
            let manifest_path = manifest.unwrap_or_else(|| paths.manifest_file());
            let manifest_data = Manifest::from_file(&manifest_path)?;
            let config = RuntimeConfig::load_or_default(&paths)?;
            let profile_data = if let Some(name) = &profile {
                Some(ProfileStore::new(paths.profiles_dir()).load(name)?)
            } else {
                let store = ProfileStore::new(paths.profiles_dir());
                store.load(&config.default_profile).ok()
            };
            let spec = build_launch_spec(&paths, &manifest_data, profile_data.as_ref(), &config)?;
            if json {
                print_json(&spec)?;
            } else {
                if let Some(name) = &spec.profile_name {
                    println!("PROFILE {name}");
                }
                println!("EXEC {}", spec.command_line());
                if !spec.enabled_mods.is_empty() {
                    println!("MODS {}", spec.enabled_mods.join(", "));
                }
            }
            if dry_run {
                if !json {
                    println!("dry-run complete — process not started");
                }
            } else {
                let pid = spawn(&spec)?;
                if !json {
                    println!("LAUNCHED pid={pid}");
                }
            }
        }
        Commands::Profiles { command } => {
            let store = ProfileStore::new(paths.profiles_dir());
            match command {
                ProfileCommand::List => {
                    let names = store.list()?;
                    if json {
                        print_json(&names)?;
                    } else if names.is_empty() {
                        println!("no profiles yet");
                    } else {
                        for name in names {
                            println!("{name}");
                        }
                    }
                }
                ProfileCommand::Show { name } => {
                    let profile = store.load(&name)?;
                    if json {
                        print_json(&profile)?;
                    } else {
                        println!("{}", serde_json::to_string_pretty(&profile)?);
                    }
                }
                ProfileCommand::Create {
                    name,
                    renderer,
                    width,
                    height,
                    fps,
                    mods,
                } => {
                    let mut profile = Profile::new(name);
                    profile.renderer = match renderer.to_ascii_lowercase().as_str() {
                        "dx12" => Renderer::Dx12,
                        "vulkan" => Renderer::Vulkan,
                        "auto" => Renderer::Auto,
                        other => bail!("unknown renderer '{other}' (auto, dx12, vulkan)"),
                    };
                    if width.is_some() || height.is_some() {
                        profile.resolution = Resolution {
                            width: width.unwrap_or(profile.resolution.width),
                            height: height.unwrap_or(profile.resolution.height),
                        };
                    }
                    if let Some(value) = fps {
                        profile.fps_limit = Some(value);
                    }
                    profile.mods = mods;
                    store.save(&profile)?;
                    if json {
                        print_json(&profile)?;
                    } else {
                        println!("profile '{}' saved", profile.name);
                    }
                }
                ProfileCommand::Delete { name } => {
                    store.delete(&name)?;
                    if !json {
                        println!("profile '{name}' deleted");
                    }
                }
            }
        }
        Commands::Mods { command } => {
            let manager = ModManager::new(paths.mods_dir());
            match command {
                ModCommand::List => {
                    let installed = manager.scan()?;
                    let enabled = manager.enabled_ids()?;
                    if json {
                        let rows: Vec<_> = installed
                            .iter()
                            .map(|m| serde_json::json!({
                                "id": m.manifest.id, "name": m.manifest.name, "version": m.manifest.version,
                                "requires": m.manifest.requires, "enabled": enabled.contains(&m.manifest.id)
                            }))
                            .collect();
                        print_json(&rows)?;
                    } else if installed.is_empty() {
                        println!("no mods installed");
                    } else {
                        for m in installed {
                            let state = if enabled.contains(&m.manifest.id) {
                                "enabled"
                            } else {
                                "disabled"
                            };
                            println!(
                                "{:<20} {:<10} {:<8} {}",
                                m.manifest.id, m.manifest.version, state, m.manifest.name
                            );
                        }
                    }
                }
                ModCommand::Order => {
                    let order = manager.resolve_enabled()?;
                    if json {
                        let ids: Vec<_> = order.iter().map(|m| m.manifest.id.clone()).collect();
                        print_json(&ids)?;
                    } else {
                        for (idx, m) in order.iter().enumerate() {
                            println!(
                                "{:02}  {:<20} {:<8} {}",
                                idx + 1,
                                m.manifest.id,
                                m.manifest.version,
                                m.manifest.name
                            );
                        }
                    }
                }
                ModCommand::Enable { id } => {
                    manager.set_enabled(&id, true)?;
                    if !json {
                        println!("mod '{id}' enabled");
                    }
                }
                ModCommand::Disable { id } => {
                    manager.set_enabled(&id, false)?;
                    if !json {
                        println!("mod '{id}' disabled");
                    }
                }
                ModCommand::Verify => {
                    let issues = manager.verify_files()?;
                    if json {
                        print_json(&issues)?;
                    } else if issues.is_empty() {
                        println!("all enabled mod files present");
                    } else {
                        for issue in &issues {
                            println!("MISSING {issue}");
                        }
                    }
                    if !issues.is_empty() {
                        bail!("mod file verification failed");
                    }
                }
            }
        }
        Commands::Manifest { command } => match command {
            ManifestCommand::Validate { file } => {
                let manifest = Manifest::from_file(&file)?;
                if json {
                    print_json(
                        &serde_json::json!({"valid": true, "id": manifest.id, "version": manifest.version, "components": manifest.components.len(), "files": manifest.files.len()}),
                    )?;
                } else {
                    println!(
                        "{} {} valid · schema v{} · {} components · {} files",
                        status_word(true),
                        manifest.id,
                        manifest.schema,
                        manifest.components.len(),
                        manifest.files.len()
                    );
                }
            }
            ManifestCommand::Show { file } => {
                let manifest = Manifest::from_file(&file)?;
                println!("{}", serde_json::to_string_pretty(&manifest)?);
            }
        },
        Commands::Servers {
            file,
            query,
            region,
            max_ping,
            available,
            sort,
            limit,
        } => {
            let content =
                std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
            let entries = parse_servers(&content)?;
            let sort = match sort.to_ascii_lowercase().as_str() {
                "players" => ServerSort::Players,
                "ping" => ServerSort::Ping,
                "name" => ServerSort::Name,
                "capacity" => ServerSort::Capacity,
                other => bail!("unknown sort '{other}' (players, ping, name, capacity)"),
            };
            let mut rows = filter_and_sort(
                &entries,
                query.as_deref(),
                region.as_deref(),
                max_ping,
                available,
                sort,
            );
            if let Some(n) = limit {
                rows.truncate(n);
            }
            if json {
                print_json(&rows)?;
            } else if rows.is_empty() {
                println!("no matching servers");
            } else {
                println!(
                    "{:<28} {:<12} {:<8} {:<6} ADDRESS",
                    "SERVER", "PROJECT", "PLAYERS", "PING"
                );
                for s in rows {
                    println!(
                        "{:<28} {:<12} {:>3}/{:<4} {:>4}ms {}",
                        s.name, s.project, s.players, s.max_players, s.ping_ms, s.address
                    );
                }
            }
        }
        Commands::Version => {
            if json {
                print_json(
                    &serde_json::json!({"launcher": env!("CARGO_PKG_VERSION"), "engine": ENGINE_VERSION}),
                )?;
            } else {
                println!(
                    "vi-launcher {} (vi-core {})",
                    env!("CARGO_PKG_VERSION"),
                    ENGINE_VERSION
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn parses_install_and_launch_commands() {
        let cli = Cli::try_parse_from([
            "vi-launcher",
            "--root",
            "C:/Games/VI",
            "install",
            "manifest.json",
            "--package",
            "dist",
            "--component",
            "core",
            "--dry-run",
        ])
        .unwrap();
        assert!(matches!(cli.command, Commands::Install { dry_run: true, .. }));

        let cli = Cli::try_parse_from([
            "vi-launcher",
            "--json",
            "launch",
            "--profile",
            "vice-night",
            "--dry-run",
        ])
        .unwrap();
        assert!(cli.json);
        assert!(matches!(cli.command, Commands::Launch { dry_run: true, .. }));
    }

    #[test]
    fn parses_server_query_flags() {
        let cli = Cli::try_parse_from([
            "vi-launcher",
            "servers",
            "servers.json",
            "--region",
            "eu",
            "--max-ping",
            "40",
            "--available",
            "--sort",
            "ping",
            "--limit",
            "5",
        ])
        .unwrap();
        match cli.command {
            Commands::Servers {
                max_ping,
                available,
                limit,
                ..
            } => {
                assert_eq!(max_ping, Some(40));
                assert!(available);
                assert_eq!(limit, Some(5));
            }
            _ => panic!("wrong command"),
        }
    }
}
