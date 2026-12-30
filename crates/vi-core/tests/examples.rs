use std::path::PathBuf;
use vi_core::{parse_servers, Manifest, ModManifest, Profile, RuntimeConfig};

fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
}

#[test]
fn example_manifest_is_valid() {
    let manifest = Manifest::from_file(examples_dir().join("manifest.json")).unwrap();
    assert_eq!(manifest.schema, 1);
    assert_eq!(manifest.id, "vi.runtime");
    let defaults = manifest.select_components(&[]).unwrap();
    assert!(defaults.contains(&"core".to_string()));
    assert!(defaults.contains(&"render".to_string()));
}

#[test]
fn example_profile_and_config_are_valid() {
    let profile_text = std::fs::read_to_string(examples_dir().join("profile-vice-night.json")).unwrap();
    let profile: Profile = serde_json::from_str(&profile_text).unwrap();
    profile.validate().unwrap();

    let config_text = std::fs::read_to_string(examples_dir().join("vi-launcher.json")).unwrap();
    let config: RuntimeConfig = serde_json::from_str(&config_text).unwrap();
    config.validate().unwrap();
}

#[test]
fn example_mod_and_server_catalog_are_valid() {
    let mod_text = std::fs::read_to_string(examples_dir().join("mods/keystone-loader/mod.json")).unwrap();
    let mod_manifest: ModManifest = serde_json::from_str(&mod_text).unwrap();
    mod_manifest.validate().unwrap();

    let servers_text = std::fs::read_to_string(examples_dir().join("servers.json")).unwrap();
    let servers = parse_servers(&servers_text).unwrap();
    assert_eq!(servers.len(), 4);
    assert!(servers.iter().any(|s| s.region == "eu"));
}
