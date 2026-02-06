use walkdir::WalkDir;
use std::path::Path;
use crate::models::{MediaFile, FileType, ImageFormat, VideoFormat, FileInfo};
use anyhow::{Result, anyhow};

pub struct FileHandler;

impl FileHandler {
    pub fn new() -> Self {
        FileHandler
    }

    pub fn scan_directory(&self, path: &str) -> Result<Vec<MediaFile>> {
        let mut files = Vec::new();
        let supported_extensions = Self::get_supported_extensions();

        for entry in WalkDir::new(path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path_str = entry.path().to_string_lossy().to_string();

            if let Some(ext) = Path::new(&path_str)
                .extension()
                .and_then(|s| s.to_str())
            {
                if supported_extensions.contains(&ext.to_lowercase().as_str()) {
                    if let Ok(media_file) = Self::create_media_file(&path_str) {
                        files.push(media_file);
                    }
                }
            }
        }

        Ok(files)
    }

    pub fn get_file_info(path: &str) -> Result<FileInfo> {
        let metadata = std::fs::metadata(path)?;
        let filename = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let file_type = Path::new(path)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();

        Ok(FileInfo {
            path: path.to_string(),
            filename,
            size_bytes: metadata.len(),
            file_type,
        })
    }

    fn create_media_file(path: &str) -> Result<MediaFile> {
        let metadata = std::fs::metadata(path)?;
        let filename = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let ext = Path::new(path)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();

        let file_type = Self::detect_file_type(&ext)?;
        let (dimensions, duration) = Self::extract_media_info(path, &file_type)?;

        Ok(MediaFile {
            path: path.to_string(),
            filename,
            file_type,
            size_bytes: metadata.len(),
            dimensions,
            duration_seconds: duration,
        })
    }

    fn detect_file_type(ext: &str) -> Result<FileType> {
        match ext {
            "jpg" | "jpeg" => Ok(FileType::Image(ImageFormat::JPEG)),
            "png" => Ok(FileType::Image(ImageFormat::PNG)),
            "webp" => Ok(FileType::Image(ImageFormat::WebP)),
            "avif" => Ok(FileType::Image(ImageFormat::AVIF)),
            "gif" => Ok(FileType::Image(ImageFormat::GIF)),
            "mp4" => Ok(FileType::Video(VideoFormat::MP4)),
            "webm" => Ok(FileType::Video(VideoFormat::WebM)),
            "avi" => Ok(FileType::Video(VideoFormat::AVI)),
            "mov" => Ok(FileType::Video(VideoFormat::MOV)),
            "mkv" => Ok(FileType::Video(VideoFormat::MKV)),
            "flv" => Ok(FileType::Video(VideoFormat::FLV)),
            _ => Err(anyhow!("Unsupported file type: {}", ext)),
        }
    }

    fn extract_media_info(path: &str, file_type: &FileType) -> Result<(Option<(u32, u32)>, Option<f64>)> {
        match file_type {
            FileType::Image(_) => {
                if let Ok(img) = image::open(path) {
                    let (width, height) = img.dimensions();
                    Ok((Some((width, height)), None))
                } else {
                    Ok((None, None))
                }
            }
            FileType::Video(_) => {
                Ok((None, None))
            }
        }
    }

    fn get_supported_extensions() -> Vec<&'static str> {
        vec![
            "jpg", "jpeg", "png", "webp", "avif", "gif",
            "mp4", "webm", "avi", "mov", "mkv", "flv",
        ]
    }
}
