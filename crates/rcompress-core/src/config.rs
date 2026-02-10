use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub default_output_folder: Option<String>,
    pub backup_enabled: bool,
    pub max_threads: usize,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            default_output_folder: None,
            backup_enabled: true,
            max_threads: num_cpus::get(),
        }
    }
}

impl AppConfig {
    pub fn load_or_default() -> Result<Self> {
        let config_path = Self::config_path()?;
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            Ok(serde_json::from_str(&content)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&config_path, content)?;
        Ok(())
    }

    fn config_path() -> Result<PathBuf> {
        let config_dir = if cfg!(target_os = "windows") {
            PathBuf::from(std::env::var("APPDATA")?).join("MediaCompressor")
        } else if cfg!(target_os = "macos") {
            dirs::home_dir()
                .unwrap_or_default()
                .join("Library/Application Support/MediaCompressor")
        } else {
            dirs::config_dir()
                .unwrap_or_default()
                .join("media-compressor")
        };

        Ok(config_dir.join("config.json"))
    }
}
