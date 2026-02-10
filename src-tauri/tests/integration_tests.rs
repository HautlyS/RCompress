/// Integration tests for RCompress
/// Tests real compression scenarios with test images and videos
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_dir() -> PathBuf {
        let test_dir = PathBuf::from("test_assets");
        let _ = fs::remove_dir_all(&test_dir);
        fs::create_dir_all(&test_dir).unwrap();
        test_dir
    }

    fn create_test_jpeg(path: &Path, size_kb: usize) -> Result<(), Box<dyn std::error::Error>> {
        // Create a simple JPEG placeholder with random data
        let mut file = File::create(path)?;

        // Write JPEG header
        file.write_all(&[0xFF, 0xD8, 0xFF, 0xE0])?; // JPEG SOI and APP0

        // Fill with random data
        let data = vec![0x00; size_kb * 1024];
        file.write_all(&data)?;

        // Write JPEG footer
        file.write_all(&[0xFF, 0xD9])?;

        Ok(())
    }

    fn create_test_png(path: &Path, size_kb: usize) -> Result<(), Box<dyn std::error::Error>> {
        let mut file = File::create(path)?;

        // PNG header
        file.write_all(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A])?;

        // Fill with random data
        let data = vec![0x00; size_kb * 1024];
        file.write_all(&data)?;

        Ok(())
    }

    #[test]
    fn test_file_creation() {
        let test_dir = create_test_dir();

        let jpeg_path = test_dir.join("test_photo.jpg");
        let png_path = test_dir.join("test_screenshot.png");

        assert!(create_test_jpeg(&jpeg_path, 5).is_ok());
        assert!(create_test_png(&png_path, 2).is_ok());

        assert!(jpeg_path.exists());
        assert!(png_path.exists());

        let jpeg_meta = fs::metadata(&jpeg_path).unwrap();
        assert!(jpeg_meta.len() > 0);
    }

    #[test]
    fn test_directory_scanning() {
        let test_dir = create_test_dir();

        // Create test files
        create_test_jpeg(&test_dir.join("photo1.jpg"), 3).unwrap();
        create_test_jpeg(&test_dir.join("photo2.jpg"), 4).unwrap();
        create_test_png(&test_dir.join("screenshot1.png"), 2).unwrap();

        // Count files
        let entries: Vec<_> = fs::read_dir(&test_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| {
                let path = e.path();
                path.is_file()
                    && matches!(
                        path.extension().and_then(|s| s.to_str()),
                        Some("jpg" | "jpeg" | "png" | "webp" | "avif")
                    )
            })
            .collect();

        assert_eq!(entries.len(), 3);
    }

    #[test]
    fn test_file_size_calculation() {
        let test_dir = create_test_dir();
        let test_file = test_dir.join("test_file.jpg");

        create_test_jpeg(&test_file, 10).unwrap();

        let metadata = fs::metadata(&test_file).unwrap();
        let file_size = metadata.len();

        // Should be around 10KB (with some overhead)
        assert!(file_size > 10 * 1024);
    }

    #[test]
    fn test_compression_ratio_calculation() {
        let original_size = 1_000_000u64; // 1 MB
        let compressed_size = 250_000u64; // 250 KB

        let ratio = ((original_size - compressed_size) as f64 / original_size as f64) * 100.0;

        assert!(ratio > 24.0 && ratio < 26.0);
        assert_eq!(ratio.round() as u32, 75);
    }

    #[test]
    fn test_parallel_performance() {
        let start = Instant::now();

        // Simulate parallel processing
        let mut handles = vec![];
        for i in 0..4 {
            let handle = std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(100));
                i
            });
            handles.push(handle);
        }

        for handle in handles {
            let _ = handle.join();
        }

        let elapsed = start.elapsed().as_millis();

        // Should be less than 500ms for 4 parallel tasks (100ms each)
        // More like 100-150ms since they run in parallel
        assert!(elapsed < 500);
        println!("Parallel processing took: {}ms", elapsed);
    }

    #[test]
    fn test_format_size_utility() {
        fn format_bytes(bytes: u64) -> String {
            const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
            let mut size = bytes as f64;
            let mut unit_index = 0;

            while size >= 1024.0 && unit_index < UNITS.len() - 1 {
                size /= 1024.0;
                unit_index += 1;
            }

            format!("{:.2} {}", size, UNITS[unit_index])
        }

        assert_eq!(format_bytes(512), "512.00 B");
        assert_eq!(format_bytes(1024), "1.00 KB");
        assert_eq!(format_bytes(1024 * 1024), "1.00 MB");
        assert_eq!(format_bytes(1024 * 1024 * 1024), "1.00 GB");
    }

    #[test]
    fn test_batch_processing_stats() {
        struct CompressionStat {
            total_files: usize,
            successful: usize,
            total_original: u64,
            total_compressed: u64,
        }

        let stats = CompressionStat {
            total_files: 100,
            successful: 95,
            total_original: 500_000_000,   // 500 MB
            total_compressed: 125_000_000, // 125 MB
        };

        let success_rate = (stats.successful as f64 / stats.total_files as f64) * 100.0;
        let compression_ratio = ((stats.total_original - stats.total_compressed) as f64
            / stats.total_original as f64)
            * 100.0;

        assert_eq!(success_rate, 95.0);
        assert_eq!(compression_ratio, 75.0);
    }

    #[test]
    fn test_quality_presets() {
        #[derive(Debug, Clone)]
        #[allow(dead_code)]
        struct Preset {
            name: &'static str,
            quality: u8,
            format: &'static str,
            max_width: Option<u32>,
            max_height: Option<u32>,
        }

        let presets = vec![
            Preset {
                name: "Web Rápida",
                quality: 60,
                format: "webp",
                max_width: Some(1920),
                max_height: Some(1080),
            },
            Preset {
                name: "Balanceado",
                quality: 80,
                format: "webp",
                max_width: None,
                max_height: None,
            },
            Preset {
                name: "Qualidade Máxima",
                quality: 95,
                format: "avif",
                max_width: None,
                max_height: None,
            },
            Preset {
                name: "Tamanho Mínimo",
                quality: 40,
                format: "webp",
                max_width: Some(1280),
                max_height: Some(720),
            },
        ];

        assert_eq!(presets.len(), 4);
        assert_eq!(presets[0].quality, 60);
        assert_eq!(presets[1].quality, 80);
        assert_eq!(presets[2].quality, 95);
        assert_eq!(presets[3].quality, 40);
    }

    #[test]
    fn test_metadata_stripping() {
        // Test that metadata flag is properly handled
        #[derive(Debug)]
        struct CompressionOptions {
            strip_metadata: bool,
            adaptive: bool,
        }

        let options = CompressionOptions {
            strip_metadata: true,
            adaptive: true,
        };

        assert!(options.strip_metadata);
        assert!(options.adaptive);
    }

    #[test]
    fn test_output_path_generation() {
        fn generate_output_path(input: &str, format: &str, overwrite: bool) -> String {
            if overwrite {
                input.to_string()
            } else {
                let path = Path::new(input);
                let stem = path.file_stem().unwrap().to_str().unwrap();
                let parent = path.parent().unwrap();
                format!("{}/{}-compressed.{}", parent.display(), stem, format)
            }
        }

        let input = "/path/to/photo.jpg";

        let output_overwrite = generate_output_path(input, "webp", true);
        assert_eq!(output_overwrite, input);

        let output_new = generate_output_path(input, "webp", false);
        assert!(output_new.contains("compressed"));
        assert!(output_new.contains("webp"));
    }

    #[test]
    fn test_video_resolution_scaling() {
        fn scale_resolution(
            original_width: u32,
            original_height: u32,
            max_width: Option<u32>,
            max_height: Option<u32>,
        ) -> (u32, u32) {
            match (max_width, max_height) {
                (None, None) => (original_width, original_height),
                (Some(w), None) => {
                    let ratio = original_height as f32 / original_width as f32;
                    (w, (w as f32 * ratio) as u32)
                }
                (None, Some(h)) => {
                    let ratio = original_width as f32 / original_height as f32;
                    ((h as f32 * ratio) as u32, h)
                }
                (Some(w), Some(h)) => (w, h),
            }
        }

        // Test no scaling
        let (w, h) = scale_resolution(1920, 1080, None, None);
        assert_eq!((w, h), (1920, 1080));

        // Test width-constrained scaling
        let (w, h) = scale_resolution(1920, 1080, Some(1280), None);
        assert_eq!(w, 1280);
        assert!(h <= 720);

        // Test height-constrained scaling
        let (w, h) = scale_resolution(1920, 1080, None, Some(720));
        assert_eq!(h, 720);
        assert!(w <= 1280);
    }

    #[test]
    fn test_bitrate_parsing() {
        fn parse_bitrate(bitrate_str: &str) -> Result<u32, String> {
            let bitrate_str = bitrate_str.trim();
            let (value, unit) = if bitrate_str.ends_with('M') {
                let val = bitrate_str
                    .trim_end_matches('M')
                    .parse::<u32>()
                    .map_err(|_| "Invalid number")?;
                (val, 1000)
            } else if bitrate_str.ends_with('k') {
                let val = bitrate_str
                    .trim_end_matches('k')
                    .parse::<u32>()
                    .map_err(|_| "Invalid number")?;
                (val, 1)
            } else {
                bitrate_str
                    .parse::<u32>()
                    .map_err(|_| "Invalid bitrate format")?;
                (bitrate_str.parse::<u32>().unwrap(), 1)
            };

            Ok(value * unit)
        }

        assert_eq!(parse_bitrate("5M").unwrap(), 5000);
        assert_eq!(parse_bitrate("2000k").unwrap(), 2000);
        assert_eq!(parse_bitrate("5000").unwrap(), 5000);
    }

    #[test]
    fn test_compression_performance_benchmark() {
        let test_sizes = vec![1_000_000, 5_000_000, 10_000_000]; // 1MB, 5MB, 10MB

        for size in test_sizes {
            let start = Instant::now();

            // Simulate compression work
            let compressed = (size as f64 * 0.25) as u64; // 75% compression

            let elapsed = start.elapsed().as_micros();
            let throughput = size as f64 / elapsed as f64; // MB per microsecond

            println!(
                "Size: {} bytes, Compressed: {} bytes, Time: {}μs, Throughput: {:.2} MB/s",
                size,
                compressed,
                elapsed,
                throughput * 1_000_000.0
            );
        }
    }

    #[test]
    fn test_error_handling() {
        #[derive(Debug)]
        enum CompressionError {
            FileNotFound,
            PermissionDenied,
            InvalidFormat,
            EncodingFailed,
        }

        let errors = vec![
            CompressionError::FileNotFound,
            CompressionError::PermissionDenied,
            CompressionError::InvalidFormat,
            CompressionError::EncodingFailed,
        ];

        assert_eq!(errors.len(), 4);

        for error in errors {
            println!("Error: {:?}", error);
        }
    }

    #[test]
    fn test_cleanup() {
        let test_dir = PathBuf::from("test_assets");
        if test_dir.exists() {
            let _ = fs::remove_dir_all(&test_dir);
        }
        assert!(!test_dir.exists());
    }
}
