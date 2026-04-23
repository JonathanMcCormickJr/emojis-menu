use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

const MAX_ENTRIES: usize = 32;

#[derive(Serialize, Deserialize, Default)]
pub struct History {
    pub recent: Vec<String>,
}

impl History {
    pub fn load() -> Result<Self> {
        let Some(path) = Self::path() else {
            return Ok(Self::default());
        };
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        Ok(serde_json::from_str(&raw).unwrap_or_default())
    }

    pub fn save(&self) -> Result<()> {
        let Some(path) = Self::path() else {
            return Ok(());
        };
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let raw = serde_json::to_string(self)?;
        fs::write(&path, raw)?;
        Ok(())
    }

    pub fn record(&mut self, emoji: &str) {
        self.recent.retain(|e| e != emoji);
        self.recent.insert(0, emoji.to_string());
        if self.recent.len() > MAX_ENTRIES {
            self.recent.truncate(MAX_ENTRIES);
        }
    }

    fn path() -> Option<PathBuf> {
        let dirs = ProjectDirs::from("", "", "emojis-menu")?;
        Some(dirs.data_dir().join("history.json"))
    }
}
