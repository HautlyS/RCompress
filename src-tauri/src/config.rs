use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub presets: Vec<CompressionPreset>,
    pub default_output_folder: Option<String>,
    pub backup_enabled: bool,
    pub max_threads: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressionPreset {
    pub name: String,
    pub quality: u8,
    pub target_format: String,
    pub adaptive: bool,
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            presets: vec![
                CompressionPreset {
                    name: "Web Rápida".to_string(),
                    quality: 60,
                    target_format: "webp".to_string(),
                    adaptive: true,
                    max_width: Some(1920),
                    max_height: Some(1080),
                },
                CompressionPreset {
                    name: "Balanceado".to_string(),
                    quality: 80,
                    target_format: "webp".to_string(),
                    adaptive: true,
                    max_width: None,
                    max_height: None,
                },
                CompressionPreset {
                    name: "Qualidade Máxima".to_string(),
                    quality: 95,
                    target_format: "avif".to_string(),
                    adaptive: true,
                    max_width: None,
                    max_height: None,
                },
                CompressionPreset {
                    name: "Tamanho Mínimo".to_string(),
                    quality: 40,
                    target_format: "webp".to_string(),
                    adaptive: true,
                    max_width: Some(1280),
                    max_height: Some(720),
                },
            ],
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
            PathBuf::from(std::env::var("APPDATA")?)
                .join("MediaCompressor")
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
