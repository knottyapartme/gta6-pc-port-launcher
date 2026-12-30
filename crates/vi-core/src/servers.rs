//! Community server browser catalog: parsing, validation, filtering and sorting.

use crate::error::{Result, ViError};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ServerEntry {
    pub name: String,
    pub project: String,
    pub address: String,
    #[serde(default)]
    pub region: String,
    pub players: u32,
    pub max_players: u32,
    pub ping_ms: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub requires_mods: bool,
    #[serde(default)]
    pub locked: bool,
}

impl ServerEntry {
    pub fn validate(&self) -> Result<()> {
        if self.name.trim().is_empty() || self.project.trim().is_empty() {
            return Err(ViError::config("server name and project are required"));
        }
        if !self.address.contains(':') || self.address.starts_with(':') || self.address.ends_with(':') {
            return Err(ViError::config(format!(
                "server '{}' has invalid address '{}'",
                self.name, self.address
            )));
        }
        if self.max_players == 0 || self.players > self.max_players {
            return Err(ViError::config(format!(
                "server '{}' has invalid player count {}/{}",
                self.name, self.players, self.max_players
            )));
        }
        Ok(())
    }

    pub fn is_full(&self) -> bool {
        self.players >= self.max_players
    }

    pub fn has_capacity(&self) -> bool {
        !self.locked && !self.is_full()
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ServerSort {
    Players,
    Ping,
    Name,
    Capacity,
}

pub fn parse_servers(json: &str) -> Result<Vec<ServerEntry>> {
    let entries: Vec<ServerEntry> = serde_json::from_str(json)
        .map_err(|e| ViError::config(format!("invalid server catalog JSON: {e}")))?;
    for entry in &entries {
        entry.validate()?;
    }
    Ok(entries)
}

pub fn load_servers(path: impl AsRef<Path>) -> Result<Vec<ServerEntry>> {
    let path = path.as_ref();
    let text = fs::read_to_string(path).map_err(|e| ViError::io(path, e))?;
    parse_servers(&text)
}

/// Filter by free-text query, region, max ping and online availability, then sort.
pub fn filter_and_sort(
    entries: &[ServerEntry],
    query: Option<&str>,
    region: Option<&str>,
    max_ping: Option<u32>,
    available_only: bool,
    sort: ServerSort,
) -> Vec<ServerEntry> {
    let q = query.map(|s| s.to_ascii_lowercase());
    let reg = region.map(|s| s.to_ascii_lowercase());
    let mut out: Vec<ServerEntry> = entries
        .iter()
        .filter(|s| {
            if available_only && !s.has_capacity() {
                return false;
            }
            if let Some(max) = max_ping {
                if s.ping_ms > max {
                    return false;
                }
            }
            if let Some(r) = &reg {
                if s.region.to_ascii_lowercase() != *r {
                    return false;
                }
            }
            if let Some(q) = &q {
                let hay = format!("{} {} {} {}", s.name, s.project, s.region, s.tags.join(" "))
                    .to_ascii_lowercase();
                if !hay.contains(q) {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect();
    out.sort_by(|a, b| match sort {
        ServerSort::Players => b.players.cmp(&a.players).then_with(|| a.name.cmp(&b.name)),
        ServerSort::Ping => a.ping_ms.cmp(&b.ping_ms).then_with(|| a.name.cmp(&b.name)),
        ServerSort::Name => a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()),
        ServerSort::Capacity => (b.max_players - b.players)
            .cmp(&(a.max_players - a.players))
            .then_with(|| a.name.cmp(&b.name)),
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<ServerEntry> {
        vec![
            ServerEntry {
                name: "FasterMP Official #1".into(),
                project: "FasterMP".into(),
                address: "mp.example.net:30120".into(),
                region: "eu".into(),
                players: 41,
                max_players: 64,
                ping_ms: 24,
                tags: vec!["official".into()],
                requires_mods: false,
                locked: false,
            },
            ServerEntry {
                name: "Vice Beach Freeroam".into(),
                project: "FasterMP".into(),
                address: "beach.example.net:30120".into(),
                region: "na".into(),
                players: 27,
                max_players: 32,
                ping_ms: 61,
                tags: vec!["freeroam".into()],
                requires_mods: true,
                locked: false,
            },
            ServerEntry {
                name: "Leonida Racing League".into(),
                project: "FasterMP".into(),
                address: "race.example.net:30120".into(),
                region: "eu".into(),
                players: 9,
                max_players: 24,
                ping_ms: 19,
                tags: vec!["racing".into()],
                requires_mods: true,
                locked: true,
            },
        ]
    }

    #[test]
    fn validates_address_and_player_counts() {
        let mut s = sample()[0].clone();
        assert!(s.validate().is_ok());
        s.address = "no-port".into();
        assert!(s.validate().is_err());
        let mut s = sample()[0].clone();
        s.players = 65;
        assert!(s.validate().is_err());
    }

    #[test]
    fn filters_and_sorts_servers() {
        let entries = sample();
        let eu = filter_and_sort(&entries, None, Some("EU"), Some(50), false, ServerSort::Ping);
        assert_eq!(eu.len(), 2);
        assert_eq!(eu[0].name, "Leonida Racing League");
        let available = filter_and_sort(&entries, None, None, None, true, ServerSort::Players);
        assert_eq!(available.len(), 2);
        assert_eq!(available[0].name, "FasterMP Official #1");
        let q = filter_and_sort(&entries, Some("freeroam"), None, None, false, ServerSort::Name);
        assert_eq!(q.len(), 1);
    }

    #[test]
    fn parses_catalog_json() {
        let json = r#"[{"name":"A","project":"P","address":"a:1","players":1,"max_players":2,"ping_ms":10}]"#;
        let parsed = parse_servers(json).unwrap();
        assert_eq!(parsed.len(), 1);
        assert!(parse_servers("not json").is_err());
    }
}
