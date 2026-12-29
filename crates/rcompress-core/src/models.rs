use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaFile {
    pub path: String,
    pub filename: String,
    pub file_type: FileType,
    pub size_bytes: u64,
    pub dimensions: Option<(u32, u32)>,
    pub duration_seconds: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FileType {
    #[serde(rename = "image")]
    Image(ImageFormat),
    #[serde(rename = "video")]
    Video(VideoFormat),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ImageFormat {
    JPEG,
    PNG,
    WebP,
    AVIF,
    GIF,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum VideoFormat {
    MP4,
    WebM,
    AVI,
    MOV,
    MKV,
    FLV,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressionSettings {
    pub quality: u8,
    pub target_format: TargetFormat,
    pub overwrite_original: bool,
    pub create_backup: bool,
    pub output_folder: Option<String>,
    pub adaptive_compression: bool,
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
    pub strip_metadata: bool,
    pub use_parallel: bool,
    pub keep_in_subfolder: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TargetFormat {
    #[serde(rename = "webp")]
    WebP,
    #[serde(rename = "avif")]
    AVIF,
    #[serde(rename = "jpeg")]
    JPEG,
    #[serde(rename = "png")]
    PNG,
    #[serde(rename = "original")]
    Original,
}

impl fmt::Display for TargetFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TargetFormat::WebP => write!(f, "WebP"),
            TargetFormat::AVIF => write!(f, "AVIF"),
            TargetFormat::JPEG => write!(f, "JPEG"),
            TargetFormat::PNG => write!(f, "PNG"),
            TargetFormat::Original => write!(f, "Original"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressionResult {
    pub file_path: String,
    pub filename: String,
    pub original_size: u64,
    pub compressed_size: u64,
    pub compression_ratio: f64,
    pub success: bool,
    pub error_message: Option<String>,
    pub processing_time_ms: u128,
    pub output_format: Option<String>,
}

impl CompressionResult {
    pub fn error(
        file: &MediaFile,
        original_size: u64,
        message: &str,
        processing_time_ms: u128,
    ) -> Self {
        CompressionResult {
            file_path: file.path.clone(),
            filename: file.filename.clone(),
            original_size,
            compressed_size: original_size,
            compression_ratio: 0.0,
            success: false,
            error_message: Some(message.to_string()),
            processing_time_ms,
            output_format: None,
        }
    }

    pub fn cancelled(file: &MediaFile) -> Self {
        CompressionResult {
            file_path: file.path.clone(),
            filename: file.filename.clone(),
            original_size: file.size_bytes,
            compressed_size: file.size_bytes,
            compression_ratio: 0.0,
            success: false,
            error_message: Some("Compression cancelled".to_string()),
            processing_time_ms: 0,
            output_format: None,
        }
    }

    pub fn size_saved(&self) -> u64 {
        self.original_size.saturating_sub(self.compressed_size)
    }

    pub fn format_size(bytes: u64) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
        let mut size = bytes as f64;
        let mut unit_index = 0;

        while size >= 1024.0 && unit_index < UNITS.len() - 1 {
            size /= 1024.0;
            unit_index += 1;
        }

        format!("{:.2} {}", size, UNITS[unit_index])
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub path: String,
    pub filename: String,
    pub size_bytes: u64,
    pub file_type: String,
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

impl Default for CompressionPreset {
    fn default() -> Self {
        CompressionPreset {
            name: "Balanceado".to_string(),
            quality: 80,
            target_format: "webp".to_string(),
            adaptive: true,
            max_width: None,
            max_height: None,
        }
    }
}

impl CompressionPreset {
    pub fn web_fast() -> Self {
        CompressionPreset {
            name: "Web Rápida".to_string(),
            quality: 70,
            target_format: "webp".to_string(),
            adaptive: true,
            max_width: Some(1920),
            max_height: Some(1080),
        }
    }

    pub fn balanced() -> Self {
        CompressionPreset {
            name: "Balanceado".to_string(),
            quality: 75,
            target_format: "webp".to_string(),
            adaptive: true,
            max_width: None,
            max_height: None,
        }
    }

    pub fn maximum_quality() -> Self {
        CompressionPreset {
            name: "Qualidade Máxima".to_string(),
            quality: 90,
            target_format: "avif".to_string(),
            adaptive: true,
            max_width: None,
            max_height: None,
        }
    }

    pub fn minimum_size() -> Self {
        CompressionPreset {
            name: "Tamanho Mínimo".to_string(),
            quality: 50,
            target_format: "avif".to_string(),
            adaptive: true,
            max_width: Some(1920),
            max_height: Some(1080),
        }
    }

    pub fn all_presets() -> Vec<Self> {
        vec![
            Self::web_fast(),
            Self::balanced(),
            Self::maximum_quality(),
            Self::minimum_size(),
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoCompressionSettings {
    pub quality: u8,
    pub target_format: VideoTargetFormat,
    pub output_folder: Option<String>,
    pub bitrate: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum VideoTargetFormat {
    #[serde(rename = "mp4")]
    MP4,
    #[serde(rename = "webm")]
    WebM,
    #[serde(rename = "mkv")]
    MKV,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoInfo {
    pub duration_seconds: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub bitrate_kbps: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressionStats {
    pub total_files: usize,
    pub successful_compressions: usize,
    pub failed_compressions: usize,
    pub total_original_size: u64,
    pub total_compressed_size: u64,
    pub total_time_ms: u128,
}

impl CompressionStats {
    pub fn from_results(results: &[CompressionResult]) -> Self {
        let successful = results.iter().filter(|r| r.success).count();
        let failed = results.len() - successful;

        CompressionStats {
            total_files: results.len(),
            successful_compressions: successful,
            failed_compressions: failed,
            total_original_size: results.iter().map(|r| r.original_size).sum(),
            total_compressed_size: results.iter().map(|r| r.compressed_size).sum(),
            total_time_ms: results
                .iter()
                .map(|r| r.processing_time_ms)
                .max()
                .unwrap_or(0),
        }
    }

    pub fn total_saved(&self) -> u64 {
        self.total_original_size
            .saturating_sub(self.total_compressed_size)
    }

    pub fn success_rate(&self) -> f64 {
        if self.total_files == 0 {
            0.0
        } else {
            (self.successful_compressions as f64 / self.total_files as f64) * 100.0
        }
    }

    pub fn average_compression_ratio(&self) -> f64 {
        if self.total_original_size == 0 {
            0.0
        } else {
            (self
                .total_original_size
                .saturating_sub(self.total_compressed_size) as f64
                / self.total_original_size as f64)
                * 100.0
        }
    }
}
