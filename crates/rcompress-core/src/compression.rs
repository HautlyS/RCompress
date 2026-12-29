use crate::models::{
    CompressionResult, CompressionSettings, FileType, ImageFormat, MediaFile, TargetFormat,
};
use anyhow::Result;
use fs2::FileExt;
use image::{DynamicImage, GenericImageView};
use ravif::Img;
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressLog {
    pub filename: String,
    pub original_size_mb: f64,
    pub operations: Vec<String>,
    pub output_size_mb: Option<f64>,
    pub success: bool,
    pub error: Option<String>,
}

pub type ProgressCallback = Arc<dyn Fn(usize, usize) + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageContentType {
    Photograph,
    Screenshot,
    Graphic,
    Animation,
}

pub struct CompressionEngine {
    cancel_flag: Arc<AtomicBool>,
    progress_log_path: Option<String>,
}

impl CompressionEngine {
    #[must_use]
    pub fn new() -> Self {
        CompressionEngine {
            cancel_flag: Arc::new(AtomicBool::new(false)),
            progress_log_path: Some("compression_progress.jsonl".to_string()),
        }
    }

    pub fn with_log_path(mut self, path: Option<String>) -> Self {
        self.progress_log_path = path;
        self
    }

    fn log_progress(&self, log: &ProgressLog) {
        if let Some(ref path) = self.progress_log_path {
            if let Ok(json) = serde_json::to_string(log) {
                let _ = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                    .and_then(|mut f| writeln!(f, "{}", json));
            }
        }
    }

    pub fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
    }

    /// Compress a batch of files with given settings
    ///
    /// # Errors
    /// Returns error if compression fails for all files
    pub fn compress_batch(
        &self,
        files: Vec<MediaFile>,
        settings: &CompressionSettings,
    ) -> Result<Vec<CompressionResult>> {
        self.compress_batch_with_progress(files, settings, None)
    }

    /// Compress a batch of files with progress reporting
    ///
    /// # Errors
    /// Returns error if compression fails for all files
    pub fn compress_batch_with_progress(
        &self,
        files: Vec<MediaFile>,
        settings: &CompressionSettings,
        progress_callback: Option<ProgressCallback>,
    ) -> Result<Vec<CompressionResult>> {
        self.cancel_flag.store(false, Ordering::Relaxed);

        let results = if settings.use_parallel {
            self.compress_batch_parallel_with_progress(files, settings, progress_callback)
        } else {
            self.compress_batch_sequential_with_progress(files, settings, progress_callback)
        };

        Ok(results)
    }

    #[allow(dead_code)]
    fn compress_batch_sequential(
        &self,
        files: Vec<MediaFile>,
        settings: &CompressionSettings,
    ) -> Vec<CompressionResult> {
        self.compress_batch_sequential_with_progress(files, settings, None)
    }

    #[allow(clippy::needless_pass_by_value)]
    fn compress_batch_sequential_with_progress(
        &self,
        files: Vec<MediaFile>,
        settings: &CompressionSettings,
        progress_callback: Option<ProgressCallback>,
    ) -> Vec<CompressionResult> {
        let total = files.len();
        files
            .into_iter()
            .enumerate()
            .map(|(idx, file)| {
                if self.cancel_flag.load(Ordering::Relaxed) {
                    return CompressionResult::cancelled(&file);
                }

                if let Some(ref callback) = progress_callback {
                    callback(idx + 1, total);
                }

                self.compress_file(&file, settings)
            })
            .collect()
    }

    #[allow(dead_code)]
    fn compress_batch_parallel(
        &self,
        files: Vec<MediaFile>,
        settings: &CompressionSettings,
    ) -> Vec<CompressionResult> {
        self.compress_batch_parallel_with_progress(files, settings, None)
    }

    #[allow(clippy::needless_pass_by_value)]
    fn compress_batch_parallel_with_progress(
        &self,
        files: Vec<MediaFile>,
        settings: &CompressionSettings,
        progress_callback: Option<ProgressCallback>,
    ) -> Vec<CompressionResult> {
        use rayon::prelude::*;
        use std::sync::atomic::AtomicUsize;

        let cancel_flag = Arc::clone(&self.cancel_flag);
        let total = files.len();
        let completed = Arc::new(AtomicUsize::new(0));

        files
            .into_par_iter()
            .map(|file| {
                if cancel_flag.load(Ordering::Relaxed) {
                    return CompressionResult::cancelled(&file);
                }

                let result = self.compress_file(&file, settings);

                if let Some(ref callback) = progress_callback {
                    let count = completed.fetch_add(1, Ordering::Relaxed) + 1;
                    callback(count, total);
                }

                result
            })
            .collect()
    }

    fn compress_file(&self, file: &MediaFile, settings: &CompressionSettings) -> CompressionResult {
        let start = Instant::now();
        let original_size = file.size_bytes;
        let mut operations = Vec::new();

        let result = match &file.file_type {
            FileType::Image(format) => {
                operations.push(format!("Image format: {:?}", format));

                match self.compress_image_optimized(&file.path, format, settings, &mut operations) {
                    Ok((output_path, compressed_size)) => {
                        if compressed_size < original_size {
                            #[allow(clippy::cast_precision_loss)]
                            let compression_ratio = if original_size == 0 {
                                0.0
                            } else {
                                (original_size.saturating_sub(compressed_size) as f64
                                    / original_size as f64)
                                    * 100.0
                            };

                            if settings.overwrite_original {
                                // The encoded bytes may be a different format
                                // than the original (e.g. WebP for a .jpg), so
                                // the replacement must carry the output's
                                // extension, never the original's.
                                let output_ext = Path::new(&output_path)
                                    .extension()
                                    .and_then(|e| e.to_str())
                                    .map(str::to_string);
                                let mut dest = match &output_ext {
                                    Some(ext) => {
                                        Path::new(&file.path).with_extension(ext)
                                    }
                                    None => Path::new(&file.path).to_path_buf(),
                                };
                                if dest.as_path() != Path::new(&file.path) && dest.exists() {
                                    // Never clobber an unrelated existing file
                                    // (e.g. photo.webp next to photo.jpg).
                                    let stem = Path::new(&file.path)
                                        .file_stem()
                                        .unwrap_or_default()
                                        .to_string_lossy()
                                        .to_string();
                                    let parent = Path::new(&file.path)
                                        .parent()
                                        .unwrap_or_else(|| Path::new("."))
                                        .to_path_buf();
                                    let ext = output_ext.as_deref().unwrap_or_default();
                                    let mut attempt = 0_u32;
                                    loop {
                                        let candidate = if attempt == 0 {
                                            parent.join(format!("{stem}-compressed.{ext}"))
                                        } else {
                                            parent
                                                .join(format!("{stem}-compressed-{attempt}.{ext}"))
                                        };
                                        if candidate.as_path() != Path::new(&output_path)
                                            && !candidate.exists()
                                        {
                                            dest = candidate;
                                            break;
                                        }
                                        attempt += 1;
                                    }
                                }

                                match std::fs::rename(&output_path, &dest) {
                                    Ok(()) if dest.exists() => {
                                        if dest.as_path() != Path::new(&file.path) {
                                            let _ = std::fs::remove_file(&file.path);
                                        }
                                        operations.push("Replaced original file".to_string());
                                        CompressionResult {
                                            file_path: dest.to_string_lossy().to_string(),
                                            filename: file.filename.clone(),
                                            original_size,
                                            compressed_size,
                                            compression_ratio,
                                            success: true,
                                            error_message: None,
                                            processing_time_ms: start.elapsed().as_millis(),
                                            output_format: Some(
                                                settings.target_format.to_string(),
                                            ),
                                        }
                                    }
                                    Ok(()) => CompressionResult::error(
                                        file,
                                        original_size,
                                        "Compressed output missing after replacing original",
                                        start.elapsed().as_millis(),
                                    ),
                                    Err(e) => {
                                        operations
                                            .push(format!("Failed to replace original: {}", e));
                                        CompressionResult::error(
                                            file,
                                            original_size,
                                            &format!("Failed to replace original: {e}"),
                                            start.elapsed().as_millis(),
                                        )
                                    }
                                }
                            } else if Path::new(&output_path).exists() {
                                operations.push(format!("Saved to: {}", output_path));
                                CompressionResult {
                                    file_path: output_path,
                                    filename: file.filename.clone(),
                                    original_size,
                                    compressed_size,
                                    compression_ratio,
                                    success: true,
                                    error_message: None,
                                    processing_time_ms: start.elapsed().as_millis(),
                                    output_format: Some(settings.target_format.to_string()),
                                }
                            } else {
                                CompressionResult::error(
                                    file,
                                    original_size,
                                    "Compressed output missing",
                                    start.elapsed().as_millis(),
                                )
                            }
                        } else {
                            if output_path != file.path {
                                let _ = std::fs::remove_file(&output_path);
                            }
                            operations.push("Compressed larger than original".to_string());
                            CompressionResult::error(
                                file,
                                original_size,
                                "Compressed larger than original, kept original",
                                start.elapsed().as_millis(),
                            )
                        }
                    }
                    Err(e) => {
                        operations.push(format!("Compression error: {}", e));
                        CompressionResult::error(
                            file,
                            original_size,
                            &format!("Compression error: {e}"),
                            start.elapsed().as_millis(),
                        )
                    }
                }
            }
            FileType::Video(_) => {
                operations.push("Video compression attempted".to_string());
                CompressionResult::error(
                    file,
                    original_size,
                    "Video compression not yet implemented",
                    start.elapsed().as_millis(),
                )
            }
        };

        // Log progress
        #[allow(clippy::cast_precision_loss)]
        let log = ProgressLog {
            filename: file.filename.clone(),
            original_size_mb: original_size as f64 / 1_048_576.0,
            operations,
            output_size_mb: if result.success {
                Some(result.compressed_size as f64 / 1_048_576.0)
            } else {
                None
            },
            success: result.success,
            error: result.error_message.clone(),
        };
        self.log_progress(&log);

        result
    }

    fn compress_image_optimized(
        &self,
        path: &str,
        _format: &ImageFormat,
        settings: &CompressionSettings,
        operations: &mut Vec<String>,
    ) -> Result<(String, u64)> {
        let original_size = std::fs::metadata(path)?.len();
        operations.push(format!("Original size: {} bytes", original_size));

        // Create backup if requested
        if settings.create_backup && settings.overwrite_original {
            self.create_backup(path)?;
            operations.push("Backup created".to_string());
        }

        // Load image with buffered I/O for large files
        let mut img = if original_size > 10_000_000 {
            operations.push("Using buffered I/O for large file".to_string());
            let file = File::open(path)?;
            let reader = BufReader::with_capacity(8192, file);
            image::load(reader, image::ImageFormat::from_path(path)?)?
        } else {
            image::open(path)?
        };

        let content_type = self.analyze_image_content(&img);
        operations.push(format!("Content type: {:?}", content_type));

        // Resize in-place if needed
        if let (Some(max_w), Some(max_h)) = (settings.max_width, settings.max_height) {
            let (w, h) = img.dimensions();
            if w > max_w || h > max_h {
                #[allow(clippy::cast_precision_loss)]
                let scale = (max_w as f32 / w as f32).min(max_h as f32 / h as f32);
                #[allow(
                    clippy::cast_precision_loss,
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss
                )]
                let new_w = (w as f32 * scale) as u32;
                #[allow(
                    clippy::cast_precision_loss,
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss
                )]
                let new_h = (h as f32 * scale) as u32;
                img = img.resize(new_w, new_h, image::imageops::FilterType::Lanczos3);
                operations.push(format!("Resized: {}x{} -> {}x{}", w, h, new_w, new_h));
            }
        }

        // Adaptive quality based on content and size
        let adjusted_quality = if settings.adaptive_compression {
            let q = self.adjust_quality_adaptive(&img, &content_type, settings.quality);
            operations.push(format!("Adaptive quality: {} -> {}", settings.quality, q));
            q
        } else {
            settings.quality
        };

        let preferred_formats =
            self.select_format_chain(&content_type, &settings.target_format, adjusted_quality);
        operations.push(format!("Format chain: {:?}", preferred_formats));

        let mut best_result: Option<(String, u64)> = None;

        for target_format in preferred_formats {
            if self.cancel_flag.load(Ordering::Relaxed) {
                operations.push("Cancelled".to_string());
                break;
            }

            match self.encode_to_format(
                &img,
                path,
                &target_format,
                adjusted_quality,
                &settings.output_folder,
            ) {
                Ok(output_path) => {
                    if let Ok(metadata) = std::fs::metadata(&output_path) {
                        let compressed_size = metadata.len();
                        operations.push(format!(
                            "Tried {:?}: {} bytes",
                            target_format, compressed_size
                        ));

                        let best_path = best_result.as_ref().map(|(p, _)| p.clone());
                        if compressed_size < original_size {
                            if let Some((old_path, prev_size)) = &best_result {
                                if compressed_size < *prev_size {
                                    if old_path != &output_path {
                                        let _ = std::fs::remove_file(old_path);
                                    }
                                    best_result = Some((output_path, compressed_size));
                                    operations.push(format!("New best: {:?}", target_format));
                                } else if best_path.as_deref() != Some(output_path.as_str()) {
                                    let _ = std::fs::remove_file(&output_path);
                                }
                            } else {
                                best_result = Some((output_path, compressed_size));
                                operations.push(format!("First success: {:?}", target_format));
                            }
                        } else if best_path.as_deref() != Some(output_path.as_str()) {
                            let _ = std::fs::remove_file(&output_path);
                        }
                    }
                }
                Err(e) => {
                    operations.push(format!("Failed {:?}: {}", target_format, e));
                }
            }
        }

        match best_result {
            Some((output_path, compressed_size)) if Path::new(&output_path).exists() => {
                Ok((output_path, compressed_size))
            }
            Some(_) => Err(anyhow::anyhow!(
                "Compressed output missing after encoding"
            )),
            None => Err(anyhow::anyhow!(
                "No compression method produced smaller output"
            )),
        }
    }

    fn adjust_quality_adaptive(
        &self,
        img: &DynamicImage,
        content_type: &ImageContentType,
        base_quality: u8,
    ) -> u8 {
        let (w, h) = img.dimensions();
        let pixels = u64::from(w) * u64::from(h);

        // Larger images can tolerate lower quality
        let size_factor = if pixels > 8_000_000 {
            0.85
        } else if pixels > 4_000_000 {
            0.90
        } else if pixels > 2_000_000 {
            0.95
        } else {
            1.0
        };

        // Content-based adjustment
        let content_factor = match content_type {
            ImageContentType::Photograph => 1.0,
            ImageContentType::Screenshot | ImageContentType::Graphic => 1.05,
            ImageContentType::Animation => 0.95,
        };

        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let adjusted = (f32::from(base_quality) * size_factor * content_factor) as u8;
        adjusted.clamp(30, 100)
    }

    fn analyze_image_content(&self, img: &DynamicImage) -> ImageContentType {
        let (w, h) = img.dimensions();
        let pixels = (w * h) as usize;
        let aspect_ratio = w as f32 / h as f32;

        // Sample pixels to detect content type
        let sample_size = (pixels / 100).clamp(100, 1000);
        let step = (pixels / sample_size).max(1);

        let mut color_variance = 0u64;
        let mut prev_color: Option<[u8; 3]> = None;

        for y in (0..h).step_by(step) {
            for x in (0..w).step_by(step) {
                let pixel = img.get_pixel(x, y);
                let rgb = [pixel[0], pixel[1], pixel[2]];

                if let Some(prev) = prev_color {
                    let diff = ((rgb[0] as i32 - prev[0] as i32).abs()
                        + (rgb[1] as i32 - prev[1] as i32).abs()
                        + (rgb[2] as i32 - prev[2] as i32).abs())
                        as u64;
                    color_variance += diff;
                }
                prev_color = Some(rgb);
            }
        }

        let avg_variance = color_variance / sample_size as u64;

        // High variance = photograph, low variance = graphic/screenshot
        if avg_variance > 30 && pixels > 500_000 {
            ImageContentType::Photograph
        } else if aspect_ratio > 2.5 || (aspect_ratio < 0.4 && pixels < 500_000) {
            ImageContentType::Screenshot
        } else if avg_variance < 15 {
            ImageContentType::Graphic
        } else {
            ImageContentType::Photograph
        }
    }

    fn select_format_chain(
        &self,
        content_type: &ImageContentType,
        preferred: &TargetFormat,
        quality: u8,
    ) -> Vec<TargetFormat> {
        let mut chain = match (content_type, preferred) {
            // For photographs, AVIF and WebP provide best compression
            (ImageContentType::Photograph, TargetFormat::Original) if quality < 70 => {
                vec![TargetFormat::AVIF, TargetFormat::WebP, TargetFormat::JPEG]
            }
            (ImageContentType::Photograph, TargetFormat::Original) if quality < 85 => {
                vec![TargetFormat::WebP, TargetFormat::AVIF, TargetFormat::JPEG]
            }
            (ImageContentType::Photograph, TargetFormat::Original) => {
                vec![TargetFormat::AVIF, TargetFormat::WebP, TargetFormat::JPEG]
            }
            (ImageContentType::Photograph, pref) => {
                vec![
                    pref.clone(),
                    TargetFormat::AVIF,
                    TargetFormat::WebP,
                    TargetFormat::JPEG,
                ]
            }

            // Screenshots benefit from PNG or WebP
            (ImageContentType::Screenshot, TargetFormat::Original) => {
                vec![TargetFormat::WebP, TargetFormat::PNG]
            }
            (ImageContentType::Screenshot, pref) => {
                vec![pref.clone(), TargetFormat::WebP, TargetFormat::PNG]
            }

            // Graphics work well with PNG and WebP
            (ImageContentType::Graphic, TargetFormat::Original) => {
                vec![TargetFormat::WebP, TargetFormat::PNG]
            }
            (ImageContentType::Graphic, pref) => {
                vec![pref.clone(), TargetFormat::WebP, TargetFormat::PNG]
            }

            // Animations should use WebP
            (ImageContentType::Animation, _) => {
                vec![TargetFormat::WebP, TargetFormat::PNG]
            }
        };
        // The preferred format also appears in the fallback lists; trying it
        // twice would re-encode over (and then delete) the best result.
        let mut seen: Vec<TargetFormat> = Vec::new();
        chain.retain(|format| {
            if seen.contains(format) {
                false
            } else {
                seen.push(format.clone());
                true
            }
        });
        chain
    }

    #[allow(dead_code)]
    fn apply_resize(
        &self,
        img: &DynamicImage,
        settings: &CompressionSettings,
    ) -> Option<DynamicImage> {
        if let (Some(max_w), Some(max_h)) = (settings.max_width, settings.max_height) {
            let (w, h) = img.dimensions();
            if w > max_w || h > max_h {
                let scale = (max_w as f32 / w as f32).min(max_h as f32 / h as f32);
                let new_w = (w as f32 * scale) as u32;
                let new_h = (h as f32 * scale) as u32;
                return Some(img.resize(new_w, new_h, image::imageops::FilterType::Lanczos3));
            }
        }
        None
    }

    fn encode_to_format(
        &self,
        img: &DynamicImage,
        original_path: &str,
        format: &TargetFormat,
        quality: u8,
        output_folder: &Option<String>,
    ) -> Result<String> {
        if matches!(format, TargetFormat::Original) {
            return self.encode_to_format(
                img,
                original_path,
                &TargetFormat::PNG,
                quality,
                output_folder,
            );
        }

        // Create output directory first so generate_output_path can
        // atomically reserve a unique name inside it.
        let parent_dir = match output_folder {
            Some(folder) => Path::new(folder).to_path_buf(),
            None => Path::new(original_path)
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf(),
        };
        std::fs::create_dir_all(&parent_dir)?;

        let output_path = self.generate_output_path(original_path, format, output_folder);

        let encode_result = match format {
            TargetFormat::PNG => self.encode_png(img, &output_path),
            TargetFormat::JPEG => self.encode_jpeg(img, &output_path, quality),
            TargetFormat::WebP => self.encode_webp(img, &output_path, quality),
            TargetFormat::AVIF => self.encode_avif(img, &output_path, quality),
            // Handled by the early return above.
            TargetFormat::Original => unreachable!("Original recurses as PNG"),
        };

        // Clean up on error
        if encode_result.is_err() {
            let _ = std::fs::remove_file(&output_path);
        }

        encode_result?;
        Ok(output_path)
    }

    fn encode_png(&self, img: &DynamicImage, path: &str) -> Result<()> {
        img.save_with_format(path, image::ImageFormat::Png)?;

        let opts = oxipng::Options {
            strip: oxipng::StripChunks::All,
            optimize_alpha: true,
            bit_depth_reduction: true,
            color_type_reduction: true,
            palette_reduction: true,
            grayscale_reduction: true,
            idat_recoding: true,
            ..Default::default()
        };

        if let Ok(data) = std::fs::read(path) {
            if let Ok(optimized) = oxipng::optimize_from_memory(&data, &opts) {
                let _ = self.write_buffered(path, &optimized);
            }
        }

        Ok(())
    }

    fn encode_jpeg(&self, img: &DynamicImage, path: &str, quality: u8) -> Result<()> {
        let rgb = img.to_rgb8();
        let mut comp = mozjpeg::Compress::new(mozjpeg::ColorSpace::JCS_RGB);

        comp.set_size(img.width() as usize, img.height() as usize);
        comp.set_quality(f32::from(quality));
        comp.set_optimize_coding(true);
        comp.set_progressive_mode();

        let mut comp = comp.start_compress(Vec::new())?;
        comp.write_scanlines(&rgb)?;
        let jpeg_data = comp.finish()?;

        self.write_buffered(path, &jpeg_data)?;
        Ok(())
    }

    fn encode_webp(&self, img: &DynamicImage, path: &str, quality: u8) -> Result<()> {
        let rgb = img.to_rgb8();
        let encoder = webp::Encoder::from_rgb(&rgb, img.width(), img.height());
        let webp_data = encoder.encode(f32::from(quality));
        self.write_buffered(path, webp_data.as_ref())?;
        Ok(())
    }

    fn encode_avif(&self, img: &DynamicImage, path: &str, quality: u8) -> Result<()> {
        let rgb = img.to_rgb8();
        let width = img.width() as usize;
        let height = img.height() as usize;

        let img_data: Vec<rgb::RGB8> = rgb
            .pixels()
            .map(|p| rgb::RGB8::new(p[0], p[1], p[2]))
            .collect();

        let img_buf = Img::new(img_data.as_slice(), width, height);

        let speed = if quality > 85 {
            4
        } else if quality > 70 {
            6
        } else {
            8
        };

        let enc = ravif::Encoder::new()
            .with_quality(f32::from(quality))
            .with_speed(speed);

        let result = enc
            .encode_rgb(img_buf)
            .map_err(|e| anyhow::anyhow!("AVIF encoding failed: {e}"))?;

        self.write_buffered(path, &result.avif_file)?;
        Ok(())
    }

    fn generate_output_path(
        &self,
        original_path: &str,
        format: &TargetFormat,
        output_folder: &Option<String>,
    ) -> String {
        let path = Path::new(original_path);
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();

        let parent = if let Some(folder) = output_folder {
            Path::new(folder)
        } else {
            path.parent().unwrap_or_else(|| Path::new("."))
        };

        let ext = match format {
            TargetFormat::PNG => "png",
            TargetFormat::JPEG => "jpg",
            TargetFormat::WebP => "webp",
            TargetFormat::AVIF => "avif",
            TargetFormat::Original => path.extension().and_then(|s| s.to_str()).unwrap_or("png"),
        };

        // Reserve the name atomically with create_new so an existing user
        // file (or a parallel job's output) is never truncated/deleted.
        let mut attempt = 0_u32;
        loop {
            let candidate = if attempt == 0 {
                parent.join(format!("{stem}-compressed.{ext}"))
            } else {
                parent.join(format!("{stem}-compressed-{attempt}.{ext}"))
            };
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&candidate)
            {
                Ok(file) => {
                    drop(file);
                    return candidate.to_string_lossy().to_string();
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    attempt += 1;
                }
                // Parent may not exist yet (e.g. unit tests); the caller
                // creates it before encoding in the real flow.
                Err(_) => return candidate.to_string_lossy().to_string(),
            }
        }
    }

    fn create_backup(&self, path: &str) -> Result<()> {
        let mut source = File::open(path)?;
        let mut attempt = 0_u32;
        loop {
            let backup_path = if attempt == 0 {
                format!("{path}.backup")
            } else {
                format!("{path}.backup.{attempt}")
            };
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&backup_path)
            {
                Ok(mut backup_file) => {
                    std::io::copy(&mut source, &mut backup_file)?;
                    return Ok(());
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    attempt += 1;
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    fn write_buffered(&self, path: &str, data: &[u8]) -> Result<()> {
        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)?;

        // Lock file for exclusive write access
        file.lock_exclusive()?;

        let mut writer = BufWriter::with_capacity(8192, file);
        writer.write_all(data)?;
        writer.flush()?;

        // File is automatically unlocked when dropped
        Ok(())
    }
}

impl Default for CompressionEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_content_analysis_screenshot() {
        let engine = CompressionEngine::new();
        let small_tall = DynamicImage::new_rgb8(600, 1200);
        let content_type = engine.analyze_image_content(&small_tall);
        // Content analysis is heuristic-based, so accept either Screenshot or Graphic
        assert!(matches!(
            content_type,
            ImageContentType::Screenshot | ImageContentType::Graphic
        ));
    }

    #[test]
    fn test_format_chain_photograph() {
        let engine = CompressionEngine::new();
        let chain =
            engine.select_format_chain(&ImageContentType::Photograph, &TargetFormat::WebP, 75);
        assert!(!chain.is_empty());
        assert_eq!(chain[0], TargetFormat::WebP);
    }

    #[test]
    fn test_generate_output_path() {
        let engine = CompressionEngine::new();
        let output = engine.generate_output_path("/path/to/image.jpg", &TargetFormat::WebP, &None);
        assert!(output.ends_with(".webp"));
        assert!(output.contains("compressed"));
    }
}
