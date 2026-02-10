use crate::compression::CompressionEngine;
use crate::file_handler::FileHandler;
use crate::models::{CompressionSettings, FileType, ImageFormat, MediaFile, TargetFormat};
use image::DynamicImage;
use std::fs;
use tempfile::TempDir;

fn create_test_image(width: u32, height: u32) -> DynamicImage {
    DynamicImage::new_rgb8(width, height)
}

#[test]
fn test_corrupted_image_handling() {
    let temp_dir = TempDir::new().unwrap();
    let corrupted_path = temp_dir.path().join("corrupted.png");

    // Write invalid PNG data
    fs::write(&corrupted_path, b"NOT A VALID PNG FILE").unwrap();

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

    let file = MediaFile {
        path: corrupted_path.to_string_lossy().to_string(),
        filename: "corrupted.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: fs::metadata(&corrupted_path).unwrap().len(),
        dimensions: None,
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert_eq!(results.len(), 1);
    assert!(!results[0].success);
    assert!(results[0].error_message.is_some());
}

#[test]
fn test_missing_file_during_compression() {
    let temp_dir = TempDir::new().unwrap();
    let missing_path = temp_dir.path().join("missing.png");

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

    let file = MediaFile {
        path: missing_path.to_string_lossy().to_string(),
        filename: "missing.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: 1000,
        dimensions: Some((100, 100)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert_eq!(results.len(), 1);
    assert!(!results[0].success);
    assert!(results[0].error_message.is_some());
}

#[test]
fn test_zero_quality_setting() {
    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("zero_quality.png");

    let img = create_test_image(100, 100);
    img.save(&test_path).unwrap();

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 0,
        target_format: TargetFormat::JPEG,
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
        filename: "zero_quality.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((100, 100)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert_eq!(results.len(), 1);
    // Should handle gracefully (either succeed with minimum quality or error)
}

#[test]
fn test_max_quality_setting() {
    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("max_quality.png");

    let img = create_test_image(100, 100);
    img.save(&test_path).unwrap();

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 100,
        target_format: TargetFormat::JPEG,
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
        filename: "max_quality.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((100, 100)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert_eq!(results.len(), 1);
}

#[test]
fn test_empty_file_list() {
    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        output_folder: None,
        adaptive_compression: false,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let results = engine.compress_batch(vec![], &settings).unwrap();
    assert_eq!(results.len(), 0);
}

#[test]
fn test_extremely_small_resize() {
    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("tiny_resize.png");

    let img = create_test_image(1000, 1000);
    img.save(&test_path).unwrap();

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        output_folder: Some(temp_dir.path().to_string_lossy().to_string()),
        adaptive_compression: false,
        max_width: Some(1),
        max_height: Some(1),
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let file = MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "tiny_resize.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((1000, 1000)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert_eq!(results.len(), 1);
}

#[test]
fn test_already_compressed_file() {
    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("already_compressed.webp");

    let img = create_test_image(100, 100);
    let rgb = img.to_rgb8();
    let encoder = webp::Encoder::from_rgb(&rgb, 100, 100);
    let webp_data = encoder.encode(50.0);
    fs::write(&test_path, webp_data.as_ref()).unwrap();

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

    let file = MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "already_compressed.webp".to_string(),
        file_type: FileType::Image(ImageFormat::WebP),
        size_bytes: fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((100, 100)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert_eq!(results.len(), 1);
    // Should handle gracefully - might not compress further
}

#[test]
fn test_mixed_success_and_failure() {
    let temp_dir = TempDir::new().unwrap();

    // Valid image
    let valid_path = temp_dir.path().join("valid.png");
    let img = create_test_image(100, 100);
    img.save(&valid_path).unwrap();

    // Corrupted image
    let corrupted_path = temp_dir.path().join("corrupted.png");
    fs::write(&corrupted_path, b"INVALID").unwrap();

    // Missing image
    let missing_path = temp_dir.path().join("missing.png");

    let files = vec![
        MediaFile {
            path: valid_path.to_string_lossy().to_string(),
            filename: "valid.png".to_string(),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: fs::metadata(&valid_path).unwrap().len(),
            dimensions: Some((100, 100)),
            duration_seconds: None,
        },
        MediaFile {
            path: corrupted_path.to_string_lossy().to_string(),
            filename: "corrupted.png".to_string(),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: fs::metadata(&corrupted_path).unwrap().len(),
            dimensions: None,
            duration_seconds: None,
        },
        MediaFile {
            path: missing_path.to_string_lossy().to_string(),
            filename: "missing.png".to_string(),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: 1000,
            dimensions: Some((100, 100)),
            duration_seconds: None,
        },
    ];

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

    let results = engine.compress_batch(files, &settings).unwrap();
    assert_eq!(results.len(), 3);

    // At least one should succeed, at least one should fail
    let success_count = results.iter().filter(|r| r.success).count();
    let failure_count = results.iter().filter(|r| !r.success).count();

    assert!(success_count > 0);
    assert!(failure_count > 0);
}

#[test]
fn test_scan_empty_directory() {
    let temp_dir = TempDir::new().unwrap();

    let handler = FileHandler::new();
    let files = handler
        .scan_directory(temp_dir.path().to_str().unwrap())
        .unwrap();

    assert_eq!(files.len(), 0);
}

#[test]
fn test_scan_directory_with_non_image_files() {
    let temp_dir = TempDir::new().unwrap();

    // Create non-image files
    fs::write(temp_dir.path().join("test.txt"), b"text").unwrap();
    fs::write(temp_dir.path().join("test.pdf"), b"pdf").unwrap();

    // Create one valid image
    let img = create_test_image(100, 100);
    img.save(temp_dir.path().join("test.png")).unwrap();

    let handler = FileHandler::new();
    let files = handler
        .scan_directory(temp_dir.path().to_str().unwrap())
        .unwrap();

    assert_eq!(files.len(), 1);
    assert_eq!(files[0].filename, "test.png");
}

#[cfg(unix)]
#[test]
fn test_permission_denied_file() {
    use std::os::unix::fs::PermissionsExt;

    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("no_permission.png");

    let img = create_test_image(100, 100);
    img.save(&test_path).unwrap();

    // Remove read permissions
    let mut perms = fs::metadata(&test_path).unwrap().permissions();
    perms.set_mode(0o000);
    fs::set_permissions(&test_path, perms).unwrap();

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

    let file = MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "no_permission.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: 1000,
        dimensions: Some((100, 100)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert_eq!(results.len(), 1);
    assert!(!results[0].success);

    // Cleanup: restore permissions
    let mut perms = fs::metadata(&test_path).unwrap().permissions();
    perms.set_mode(0o644);
    let _ = fs::set_permissions(&test_path, perms);
}
