use crate::models::{FileInfo, FileType, ImageFormat, MediaFile, VideoFormat};
use anyhow::{anyhow, Result};
use image::GenericImageView;
use std::path::Path;
use walkdir::WalkDir;

pub struct FileHandler;

impl FileHandler {
    pub fn new() -> Self {
        FileHandler
    }

    /// Validates input path for scanning
    ///
    /// # Errors
    /// Returns error if path is invalid, doesn't exist, not a directory, or not readable
    pub fn validate_path(path: &str) -> Result<()> {
        if path.is_empty() {
            return Err(anyhow!("Path cannot be empty"));
        }

        let path_obj = Path::new(path);

        if !path_obj.exists() {
            return Err(anyhow!("Path does not exist: {}", path));
        }

        if !path_obj.is_dir() {
            return Err(anyhow!("Path is not a directory: {}", path));
        }

        // Check read permissions
        std::fs::read_dir(path).map_err(|e| anyhow!("Cannot read directory {}: {}", path, e))?;

        Ok(())
    }

    /// Validates output path for compression
    ///
    /// # Errors
    /// Returns error if output path is invalid or not writable
    pub fn validate_output_path(path: &str) -> Result<()> {
        if path.is_empty() {
            return Err(anyhow!("Output path cannot be empty"));
        }

        let path_obj = Path::new(path);

        // If path exists, check if it's a directory and writable
        if path_obj.exists() {
            if !path_obj.is_dir() {
                return Err(anyhow!("Output path is not a directory: {}", path));
            }

            // Test write permissions with a uniquely named probe file.
            // create_new guarantees we never truncate a user's own file
            // (e.g. an existing ".write_test"), and we only remove the
            // probe we created ourselves.
            let mut attempt = 0_u32;
            loop {
                let probe = path_obj.join(format!(
                    ".rcompress-write-test-{}-{attempt}",
                    std::process::id()
                ));
                match std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&probe)
                {
                    Ok(file) => {
                        drop(file);
                        let _ = std::fs::remove_file(&probe);
                        break;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                        attempt += 1;
                    }
                    Err(e) => {
                        return Err(anyhow!("Output directory not writable: {}", e));
                    }
                }
            }
        } else {
            // Try to create the directory
            std::fs::create_dir_all(path_obj)
                .map_err(|e| anyhow!("Cannot create output directory: {}", e))?;
        }

        Ok(())
    }

    /// Scan a single file (the counterpart to `scan_directory`).
    ///
    /// # Errors
    /// Returns error if the path is empty, missing, not a file, or an
    /// unsupported media type.
    pub fn scan_file(&self, path: &str) -> Result<MediaFile> {
        if path.is_empty() {
            return Err(anyhow!("Path cannot be empty"));
        }
        let path_obj = Path::new(path);
        if !path_obj.exists() {
            return Err(anyhow!("Path does not exist: {}", path));
        }
        if !path_obj.is_file() {
            return Err(anyhow!("Path is not a file: {}", path));
        }
        Self::create_media_file(path)
    }

    pub fn scan_directory(&self, path: &str) -> Result<Vec<MediaFile>> {
        Self::validate_path(path)?;

        let mut files = Vec::new();
        let supported_extensions = Self::get_supported_extensions();

        // Non-recursive: only files directly in `path`. Use
        // `scan_directory_recursive` to descend into subdirectories.
        for entry in WalkDir::new(path)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path_str = entry.path().to_string_lossy().to_string();

            if let Some(ext) = Path::new(&path_str).extension().and_then(|s| s.to_str()) {
                if supported_extensions.contains(&ext.to_lowercase().as_str()) {
                    if let Ok(media_file) = Self::create_media_file(&path_str) {
                        files.push(media_file);
                    }
                }
            }
        }

        files.sort_by_key(|f| std::cmp::Reverse(f.size_bytes));
        Ok(files)
    }

    pub fn scan_directory_recursive(&self, path: &str, max_depth: usize) -> Result<Vec<MediaFile>> {
        Self::validate_path(path)?;

        let mut files = Vec::new();
        let supported_extensions = Self::get_supported_extensions();

        for entry in WalkDir::new(path)
            .max_depth(max_depth)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path_str = entry.path().to_string_lossy().to_string();

            if let Some(ext) = Path::new(&path_str).extension().and_then(|s| s.to_str()) {
                if supported_extensions.contains(&ext.to_lowercase().as_str()) {
                    if let Ok(media_file) = Self::create_media_file(&path_str) {
                        files.push(media_file);
                    }
                }
            }
        }

        files.sort_by_key(|f| std::cmp::Reverse(f.size_bytes));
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

    #[allow(clippy::type_complexity)]
    fn extract_media_info(
        path: &str,
        file_type: &FileType,
    ) -> Result<(Option<(u32, u32)>, Option<f64>)> {
        match file_type {
            FileType::Image(_) => {
                if let Ok(img) = image::open(path) {
                    let (width, height) = img.dimensions();
                    Ok((Some((width, height)), None))
                } else {
                    Ok((None, None))
                }
            }
            FileType::Video(_) => Ok((None, None)),
        }
    }

    fn get_supported_extensions() -> Vec<&'static str> {
        vec![
            "jpg", "jpeg", "png", "webp", "avif", "gif", "mp4", "webm", "avi", "mov", "mkv", "flv",
        ]
    }
}

impl Default for FileHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_jpeg() {
        assert!(matches!(
            FileHandler::detect_file_type("jpg"),
            Ok(FileType::Image(ImageFormat::JPEG))
        ));
    }

    #[test]
    fn test_detect_png() {
        assert!(matches!(
            FileHandler::detect_file_type("png"),
            Ok(FileType::Image(ImageFormat::PNG))
        ));
    }

    #[test]
    fn test_detect_unsupported() {
        assert!(FileHandler::detect_file_type("unknown").is_err());
    }
}
