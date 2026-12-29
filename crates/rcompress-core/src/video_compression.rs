/// Video compression module using FFmpeg
/// Supports MP4, WebM, AVI, MOV, MKV, FLV formats
use crate::models::{
    CompressionResult, CompressionSettings, MediaFile, TargetFormat, VideoCompressionSettings,
    VideoTargetFormat,
};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoProgressLog {
    pub filename: String,
    pub original_size_mb: f64,
    pub operations: Vec<String>,
    pub codec: String,
    pub output_size_mb: Option<f64>,
    pub success: bool,
    pub error: Option<String>,
}

pub struct VideoCompressionEngine {
    progress_log_path: Option<String>,
}

impl VideoCompressionEngine {
    #[must_use]
    pub fn new() -> Self {
        Self {
            progress_log_path: Some("video_compression_progress.jsonl".to_string()),
        }
    }

    pub fn with_log_path(mut self, path: Option<String>) -> Self {
        self.progress_log_path = path;
        self
    }

    fn log_progress(&self, log: &VideoProgressLog) {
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

    #[must_use]
    pub fn check_ffmpeg_available() -> bool {
        Command::new("ffmpeg")
            .arg("-version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    /// Compress a video file
    ///
    /// # Errors
    /// Returns error if FFmpeg is not available or compression fails
    pub fn compress_video(
        &self,
        file: &MediaFile,
        settings: &VideoCompressionSettings,
    ) -> Result<CompressionResult> {
        let start = Instant::now();
        let mut operations = Vec::new();

        let format = match settings.target_format {
            VideoTargetFormat::MP4 => "mp4",
            VideoTargetFormat::WebM => "webm",
            VideoTargetFormat::MKV => "mkv",
        };
        operations.push(format!("Target format: {}", format));

        let compression_settings = CompressionSettings {
            quality: settings.quality,
            target_format: TargetFormat::Original,
            overwrite_original: false,
            create_backup: false,
            output_folder: settings.output_folder.clone(),
            adaptive_compression: false,
            max_width: settings.width,
            max_height: settings.height,
            strip_metadata: false,
            use_parallel: false,
            keep_in_subfolder: false,
        };

        let result =
            match Self::compress_video_static(file, &compression_settings, format, &mut operations)
            {
                Ok((output_path, compressed_size)) => {
                    let processing_time = start.elapsed().as_millis();
                    #[allow(clippy::cast_precision_loss)]
                    let compression_ratio = (file
                        .size_bytes
                        .saturating_sub(compressed_size)
                        as f64
                        / file.size_bytes as f64)
                        * 100.0;

                    operations.push(format!("Success: {} bytes", compressed_size));

                    CompressionResult {
                        file_path: output_path,
                        filename: file.filename.clone(),
                        original_size: file.size_bytes,
                        compressed_size,
                        compression_ratio,
                        success: true,
                        error_message: None,
                        processing_time_ms: processing_time,
                        output_format: Some(format.to_string()),
                    }
                }
                Err(e) => {
                    let processing_time = start.elapsed().as_millis();
                    operations.push(format!("Error: {}", e));
                    CompressionResult::error(file, file.size_bytes, &e.to_string(), processing_time)
                }
            };

        // Log progress
        #[allow(clippy::cast_precision_loss)]
        let log = VideoProgressLog {
            filename: file.filename.clone(),
            original_size_mb: file.size_bytes as f64 / 1_048_576.0,
            operations,
            codec: format.to_string(),
            output_size_mb: if result.success {
                Some(result.compressed_size as f64 / 1_048_576.0)
            } else {
                None
            },
            success: result.success,
            error: result.error_message.clone(),
        };
        self.log_progress(&log);

        Ok(result)
    }

    fn compress_video_static(
        file: &MediaFile,
        settings: &CompressionSettings,
        output_format: &str,
        operations: &mut Vec<String>,
    ) -> Result<(String, u64)> {
        if !Self::check_ffmpeg_available() {
            return Err(anyhow!("FFmpeg not installed"));
        }

        let input_path = &file.path;
        let original_size = file.size_bytes;
        operations.push(format!("Original size: {} bytes", original_size));

        let is_webm = output_format.eq_ignore_ascii_case("webm");
        let (codec, audio_codec, ext) = match output_format.to_lowercase().as_str() {
            // WebM only allows VP8/VP9/AV1 video and Vorbis/Opus audio;
            // libx264/AAC (and the x264 -preset flag) are invalid there.
            "webm" => ("libvpx-vp9", "libopus", "webm"),
            "mkv" => ("libx264", "aac", "mkv"),
            _ => ("libx264", "aac", "mp4"),
        };
        operations.push(format!("Codec: {}, Extension: {}", codec, ext));

        let output_path = Self::generate_output_path(input_path, ext);
        let quality = settings.quality.clamp(1, 100);
        let bitrate = Self::calculate_bitrate(quality);
        let preset = Self::get_preset(quality);
        operations.push(format!(
            "Quality: {}, Bitrate: {}k, Preset: {}",
            quality, bitrate, preset
        ));

        let mut command = Command::new("ffmpeg");
        command
            .arg("-i")
            .arg(input_path)
            .arg("-c:v")
            .arg(codec)
            .arg("-b:v")
            .arg(format!("{bitrate}k"));
        if is_webm {
            // libvpx-vp9 has no -preset; deadline/cpu-used are its knobs.
            command.arg("-deadline").arg("good").arg("-cpu-used").arg("2");
        } else {
            command.arg("-preset").arg(preset);
        }
        let output = command
            .arg("-c:a")
            .arg(audio_codec)
            .arg("-b:a")
            .arg("128k")
            .arg("-y")
            .arg(&output_path)
            .output()?;

        if !output.status.success() {
            // output_path was uniquely reserved by us, so removing the
            // partial file cannot delete a user's file.
            let _ = std::fs::remove_file(&output_path);
            let stderr = String::from_utf8_lossy(&output.stderr);
            operations.push(format!("FFmpeg stderr: {}", stderr));
            return Err(anyhow!("FFmpeg error: {stderr}"));
        }
        if !Path::new(&output_path).exists() {
            return Err(anyhow!("FFmpeg reported success but output is missing"));
        }

        let compressed_size = std::fs::metadata(&output_path)?.len();
        operations.push(format!("Compressed size: {} bytes", compressed_size));

        if compressed_size >= original_size {
            std::fs::remove_file(&output_path)?;
            return Err(anyhow!("Compressed larger than original"));
        }

        Ok((output_path, compressed_size))
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    fn calculate_bitrate(quality: u8) -> u32 {
        let q = f32::from(quality.clamp(1, 100));
        let min_bitrate = 500.0_f32;
        let max_bitrate = 8000.0_f32;
        let bitrate = (min_bitrate + (q / 100.0) * (max_bitrate - min_bitrate)) as u32;
        bitrate.clamp(500, 8000)
    }

    fn get_preset(quality: u8) -> &'static str {
        match quality {
            1..=25 => "superfast",
            26..=50 => "fast",
            76..=90 => "slow",
            91..=100 => "veryslow",
            _ => "medium",
        }
    }

    /// Get video metadata using ffprobe
    ///
    /// # Errors
    /// Returns error if FFmpeg is not available or metadata extraction fails
    pub fn get_video_info(path: &str) -> Result<VideoInfo> {
        if !Self::check_ffmpeg_available() {
            return Err(anyhow!("FFmpeg not installed"));
        }

        let output = Command::new("ffprobe")
            .arg("-v")
            .arg("error")
            .arg("-show_entries")
            .arg("format=duration:stream=width,height")
            .arg("-of")
            .arg("default=noprint_wrappers=1:nokey=1")
            .arg(path)
            .output()?;

        if !output.status.success() {
            return Err(anyhow!("Failed to extract video info"));
        }

        let info_str = String::from_utf8_lossy(&output.stdout);
        let lines: Vec<&str> = info_str.lines().collect();

        let duration = lines
            .first()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);
        let width = lines
            .get(1)
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1920);
        let height = lines
            .get(2)
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1080);

        Ok(VideoInfo {
            duration_seconds: duration,
            width,
            height,
            fps: 30.0,
            bitrate_kbps: 5000,
        })
    }

    fn generate_output_path(input_path: &str, ext: &str) -> String {
        let path = Path::new(input_path);
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let parent = path.parent().unwrap_or_else(|| Path::new("."));

        // Reserve a unique name atomically so ffmpeg -y can never
        // overwrite an existing user file.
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
                Err(_) => return candidate.to_string_lossy().to_string(),
            }
        }
    }
}

impl Default for VideoCompressionEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct VideoInfo {
    pub duration_seconds: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub bitrate_kbps: u32,
}
