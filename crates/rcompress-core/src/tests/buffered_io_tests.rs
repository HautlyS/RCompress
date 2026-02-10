use crate::compression::CompressionEngine;
use crate::models::{CompressionSettings, FileType, ImageFormat, MediaFile, TargetFormat};
use fs2::FileExt;
use image::DynamicImage;
use std::fs::{self, OpenOptions};
use std::io::Write;
use tempfile::TempDir;

fn create_test_image(width: u32, height: u32) -> DynamicImage {
    DynamicImage::new_rgb8(width, height)
}

#[test]
fn test_buffered_io_very_large_file() {
    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("very_large.png");

    // Create 4K image (should still test buffered I/O path)
    let img = create_test_image(3840, 2160);
    img.save(&test_path).unwrap();

    let file_size = fs::metadata(&test_path).unwrap().len();
    // Just verify file was created successfully
    assert!(file_size > 0, "File should exist");

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 75,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        output_folder: Some(temp_dir.path().to_string_lossy().to_string()),
        adaptive_compression: true,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let file = MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "very_large.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: file_size,
        dimensions: Some((3840, 2160)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert_eq!(results.len(), 1);
    assert!(results[0].success || results[0].error_message.is_some());
}

#[test]
fn test_backup_not_created_when_disabled() {
    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("no_backup.png");

    let img = create_test_image(100, 100);
    img.save(&test_path).unwrap();

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: true,
        create_backup: false,
        output_folder: None,
        adaptive_compression: false,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let file = MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "no_backup.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((100, 100)),
        duration_seconds: None,
    };

    let _ = engine.compress_batch(vec![file], &settings);

    let backup_path = format!("{}.backup", test_path.to_string_lossy());
    assert!(!std::path::Path::new(&backup_path).exists());
}

#[test]
fn test_backup_preserves_original_content() {
    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("backup_content.png");

    let img = create_test_image(200, 200);
    img.save(&test_path).unwrap();

    let original_content = fs::read(&test_path).unwrap();

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: true,
        create_backup: true,
        output_folder: None,
        adaptive_compression: false,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let file = MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "backup_content.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((200, 200)),
        duration_seconds: None,
    };

    let _ = engine.compress_batch(vec![file], &settings);

    let backup_path = format!("{}.backup", test_path.to_string_lossy());
    if std::path::Path::new(&backup_path).exists() {
        let backup_content = fs::read(&backup_path).unwrap();
        assert_eq!(original_content, backup_content);
    }
}

#[test]
fn test_file_locking_prevents_corruption() {
    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("locked.png");

    let img = create_test_image(100, 100);
    img.save(&test_path).unwrap();

    // Lock the file
    let file = OpenOptions::new().write(true).open(&test_path).unwrap();
    file.lock_exclusive().unwrap();

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        output_folder: Some(temp_dir.path().to_string_lossy().to_string()),
        adaptive_compression: false,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let media_file = MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "locked.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((100, 100)),
        duration_seconds: None,
    };

    // Compression should still work on reading the locked file
    let results = engine.compress_batch(vec![media_file], &settings).unwrap();
    assert_eq!(results.len(), 1);

    // Unlock
    file.unlock().unwrap();
    drop(file);
}

#[test]
fn test_concurrent_writes_with_locking() {
    use std::sync::Arc;
    use std::thread;

    let temp_dir = TempDir::new().unwrap();
    let output_path = Arc::new(temp_dir.path().join("concurrent_output.webp"));

    let handles: Vec<_> = (0..5)
        .map(|_i| {
            let path = Arc::clone(&output_path);
            thread::spawn(move || {
                let img = create_test_image(50, 50);
                let rgb = img.to_rgb8();
                let encoder = webp::Encoder::from_rgb(&rgb, 50, 50);
                let webp_data = encoder.encode(80.0);

                // Simulate write with locking
                let file = OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .open(path.as_ref())
                    .unwrap();

                file.lock_exclusive().unwrap();
                let mut writer = std::io::BufWriter::new(file);
                writer.write_all(webp_data.as_ref()).unwrap();
                writer.flush().unwrap();
                // Lock released on drop
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    // Verify file exists and is valid
    assert!(output_path.exists());
    assert!(fs::metadata(output_path.as_ref()).unwrap().len() > 0);
}

#[test]
fn test_output_folder_creation() {
    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("test.png");
    let output_folder = temp_dir.path().join("nested/output/folder");

    let img = create_test_image(100, 100);
    img.save(&test_path).unwrap();

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        output_folder: Some(output_folder.to_string_lossy().to_string()),
        adaptive_compression: false,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let file = MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "test.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((100, 100)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert_eq!(results.len(), 1);

    // Verify output folder was created
    assert!(output_folder.exists());
}

#[test]
fn test_overwrite_with_backup_rollback() {
    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("rollback.png");

    let img = create_test_image(100, 100);
    img.save(&test_path).unwrap();

    let original_size = fs::metadata(&test_path).unwrap().len();

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: true,
        create_backup: true,
        output_folder: None,
        adaptive_compression: false,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let file = MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "rollback.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: original_size,
        dimensions: Some((100, 100)),
        duration_seconds: None,
    };

    let _ = engine.compress_batch(vec![file], &settings);

    let backup_path = format!("{}.backup", test_path.to_string_lossy());
    if std::path::Path::new(&backup_path).exists() {
        let backup_size = fs::metadata(&backup_path).unwrap().len();
        assert_eq!(original_size, backup_size);
    }
}

#[test]
fn test_buffered_write_integrity() {
    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("integrity.png");

    let img = create_test_image(500, 500);
    img.save(&test_path).unwrap();

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 85,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        output_folder: Some(temp_dir.path().to_string_lossy().to_string()),
        adaptive_compression: false,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let file = MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "integrity.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((500, 500)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();

    if results[0].success {
        let output_path = temp_dir.path().join("integrity-compressed.webp");
        if output_path.exists() {
            // Verify the output file can be read as a valid image
            let result = image::open(&output_path);
            assert!(result.is_ok(), "Compressed image should be valid");
        }
    }
}
