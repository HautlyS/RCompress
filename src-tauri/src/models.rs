use serde::{Deserialize, Serialize};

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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TargetFormat {
    #[serde(rename = "webp")]
    WebP,
    #[serde(rename = "avif")]
    AVIF,
    #[serde(rename = "jpeg")]
    JPEG,
    #[serde(rename = "original")]
    Original,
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
}

impl Default for CompressionPreset {
    fn default() -> Self {
        CompressionPreset {
            name: "Balanceado".to_string(),
            quality: 80,
            target_format: "webp".to_string(),
            adaptive: true,
        }
    }
}
