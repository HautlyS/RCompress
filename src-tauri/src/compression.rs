use crate::models::{MediaFile, FileType, CompressionSettings, CompressionResult, ImageFormat};
use anyhow::Result;
use std::path::Path;
use std::time::Instant;

pub struct CompressionEngine;

impl CompressionEngine {
    pub fn new() -> Self {
        CompressionEngine
    }

    pub fn compress_batch(
        &self,
        files: Vec<MediaFile>,
        settings: CompressionSettings,
    ) -> Result<Vec<CompressionResult>> {
        let results = files
            .into_iter()
            .map(|file| self.compress_file(&file, &settings))
            .collect();

        Ok(results)
    }

    fn compress_file(
        &self,
        file: &MediaFile,
        settings: &CompressionSettings,
    ) -> CompressionResult {
        let start = Instant::now();
        let original_size = file.size_bytes;

        match &file.file_type {
            FileType::Image(format) => {
                match self.compress_image(&file.path, format, settings) {
                    Ok(output_path) => {
                        match std::fs::metadata(&output_path) {
                            Ok(metadata) => {
                                let compressed_size = metadata.len();
                                let compression_ratio = if original_size > 0 {
                                    ((original_size - compressed_size) as f64 / original_size as f64)
                                        * 100.0
                                } else {
                                    0.0
                                };

                                if compressed_size >= original_size && !settings.overwrite_original {
                                    let _ = std::fs::remove_file(&output_path);
                                    CompressionResult {
                                        file_path: file.path.clone(),
                                        filename: file.filename.clone(),
                                        original_size,
                                        compressed_size: original_size,
                                        compression_ratio: 0.0,
                                        success: false,
                                        error_message: Some("Compressed file larger than original".to_string()),
                                        processing_time_ms: start.elapsed().as_millis(),
                                    }
                                } else {
                                    if settings.overwrite_original {
                                        let _ = std::fs::rename(&output_path, &file.path);
                                    }
                                    CompressionResult {
                                        file_path: file.path.clone(),
                                        filename: file.filename.clone(),
                                        original_size,
                                        compressed_size,
                                        compression_ratio,
                                        success: true,
                                        error_message: None,
                                        processing_time_ms: start.elapsed().as_millis(),
                                    }
                                }
                            }
                            Err(e) => CompressionResult {
                                file_path: file.path.clone(),
                                filename: file.filename.clone(),
                                original_size,
                                compressed_size: original_size,
                                compression_ratio: 0.0,
                                success: false,
                                error_message: Some(format!("Failed to get output metadata: {}", e)),
                                processing_time_ms: start.elapsed().as_millis(),
                            },
                        }
                    }
                    Err(e) => CompressionResult {
                        file_path: file.path.clone(),
                        filename: file.filename.clone(),
                        original_size,
                        compressed_size: original_size,
                        compression_ratio: 0.0,
                        success: false,
                        error_message: Some(format!("Compression failed: {}", e)),
                        processing_time_ms: start.elapsed().as_millis(),
                    },
                }
            }
            FileType::Video(_) => CompressionResult {
                file_path: file.path.clone(),
                filename: file.filename.clone(),
                original_size,
                compressed_size: original_size,
                compression_ratio: 0.0,
                success: false,
                error_message: Some("Video compression not yet implemented".to_string()),
                processing_time_ms: start.elapsed().as_millis(),
            },
        }
    }

    fn compress_image(
        &self,
        path: &str,
        format: &ImageFormat,
        settings: &CompressionSettings,
    ) -> Result<String> {
        let img = image::open(path)?;

        let (img, new_width, new_height) = if let (Some(max_w), Some(max_h)) = (settings.max_width, settings.max_height) {
            let (w, h) = img.dimensions();
            if w > max_w || h > max_h {
                let ratio = (max_w as f32 / w as f32).min(max_h as f32 / h as f32);
                let new_w = (w as f32 * ratio) as u32;
                let new_h = (h as f32 * ratio) as u32;
                let resized = img.thumbnail(new_w, new_h);
                (resized, new_w, new_h)
            } else {
                (img, w, h)
            }
        } else {
            let (w, h) = img.dimensions();
            (img, w, h)
        };

        let output_extension = match format {
            ImageFormat::PNG => "png",
            ImageFormat::JPEG => "jpg",
            _ => "png",
        };

        let output_path = format!(
            "{}-compressed.{}",
            Path::new(path).file_stem().unwrap().to_string_lossy(),
            output_extension
        );

        match output_extension {
            "png" => {
                img.save_with_format(&output_path, image::ImageFormat::Png)?;
                let opts = oxipng::Options::default();
                let _ = oxipng::optimize_from_file(&output_path, &output_path, &opts);
            }
            "jpg" => {
                img.save_with_format(&output_path, image::ImageFormat::Jpeg)?;
            }
            _ => {
                img.save_with_format(&output_path, image::ImageFormat::Png)?;
            }
        }

        Ok(output_path)
    }
}
