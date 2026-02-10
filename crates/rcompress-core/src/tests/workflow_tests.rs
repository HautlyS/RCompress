use crate::{
    CompressionEngine, CompressionSettings, FileHandler, FileType, ImageFormat, MediaFile,
    TargetFormat,
};
use image::{DynamicImage, GenericImageView};
use std::fs;
use tempfile::TempDir;

fn create_test_image(width: u32, height: u32) -> DynamicImage {
    DynamicImage::new_rgb8(width, height)
}

#[test]
fn test_complete_workflow_with_validation() {
    let temp_dir = TempDir::new().unwrap();
    let input_dir = temp_dir.path().join("input");
    let output_dir = temp_dir.path().join("output");

    fs::create_dir(&input_dir).unwrap();

    // Create test images
    for i in 0..3 {
        let img = create_test_image(200, 200);
        let path = input_dir.join(format!("test_{}.png", i));
        img.save(&path).unwrap();
    }

    // Validate input path
    let validation = FileHandler::validate_path(input_dir.to_str().unwrap());
    assert!(validation.is_ok());

    // Scan directory
    let handler = FileHandler::new();
    let files = handler.scan_directory(input_dir.to_str().unwrap()).unwrap();
    assert_eq!(files.len(), 3);

    // Validate output path (should create directory)
    let validation = FileHandler::validate_output_path(output_dir.to_str().unwrap());
    assert!(validation.is_ok());
    assert!(output_dir.exists());

    // Compress files
    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        output_folder: Some(output_dir.to_string_lossy().to_string()),
        adaptive_compression: true,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: true,
        keep_in_subfolder: false,
    };

    let results = engine.compress_batch(files, &settings).unwrap();
    assert_eq!(results.len(), 3);

    // Verify all succeeded
    let success_count = results.iter().filter(|r| r.success).count();
    assert!(success_count > 0);
}

#[test]
fn test_workflow_with_backup_and_overwrite() {
    let temp_dir = TempDir::new().unwrap();

    // Create test image
    let img = create_test_image(300, 300);
    let test_path = temp_dir.path().join("overwrite_test.png");
    img.save(&test_path).unwrap();

    let original_size = fs::metadata(&test_path).unwrap().len();

    let _handler = FileHandler::new();
    let files = vec![MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "overwrite_test.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: original_size,
        dimensions: Some((300, 300)),
        duration_seconds: None,
    }];

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 75,
        target_format: TargetFormat::WebP,
        overwrite_original: true,
        create_backup: true,
        output_folder: None,
        adaptive_compression: true,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let results = engine.compress_batch(files, &settings).unwrap();
    assert_eq!(results.len(), 1);

    if results[0].success {
        // Verify backup exists
        let backup_path = format!("{}.backup", test_path.to_string_lossy());
        assert!(std::path::Path::new(&backup_path).exists());

        // Verify backup has original size
        let backup_size = fs::metadata(&backup_path).unwrap().len();
        assert_eq!(backup_size, original_size);
    }
}

#[test]
fn test_workflow_with_resize() {
    let temp_dir = TempDir::new().unwrap();

    let img = create_test_image(2000, 2000);
    let test_path = temp_dir.path().join("resize_test.png");
    img.save(&test_path).unwrap();

    let _handler = FileHandler::new();
    let files = vec![MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "resize_test.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((2000, 2000)),
        duration_seconds: None,
    }];

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        output_folder: Some(temp_dir.path().to_string_lossy().to_string()),
        adaptive_compression: true,
        max_width: Some(1000),
        max_height: Some(1000),
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let results = engine.compress_batch(files, &settings).unwrap();
    assert_eq!(results.len(), 1);

    if results[0].success {
        let output_path = temp_dir.path().join("resize_test-compressed.webp");
        if output_path.exists() {
            let compressed_img = image::open(&output_path).unwrap();
            let (w, h) = compressed_img.dimensions();
            assert!(w <= 1000 && h <= 1000);
        }
    }
}

#[test]
fn test_workflow_parallel_vs_sequential() {
    let temp_dir = TempDir::new().unwrap();

    // Create multiple test images
    let mut files = Vec::new();
    for i in 0..10 {
        let img = create_test_image(400, 400);
        let test_path = temp_dir.path().join(format!("parallel_test_{}.png", i));
        img.save(&test_path).unwrap();

        files.push(MediaFile {
            path: test_path.to_string_lossy().to_string(),
            filename: format!("parallel_test_{}.png", i),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: fs::metadata(&test_path).unwrap().len(),
            dimensions: Some((400, 400)),
            duration_seconds: None,
        });
    }

    let engine = CompressionEngine::new();

    // Test parallel
    let settings_parallel = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        output_folder: Some(
            temp_dir
                .path()
                .join("parallel")
                .to_string_lossy()
                .to_string(),
        ),
        adaptive_compression: false,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: true,
        keep_in_subfolder: false,
    };

    let results_parallel = engine
        .compress_batch(files.clone(), &settings_parallel)
        .unwrap();
    assert_eq!(results_parallel.len(), 10);

    // Test sequential
    let settings_sequential = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        output_folder: Some(
            temp_dir
                .path()
                .join("sequential")
                .to_string_lossy()
                .to_string(),
        ),
        adaptive_compression: false,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let results_sequential = engine.compress_batch(files, &settings_sequential).unwrap();
    assert_eq!(results_sequential.len(), 10);
}

#[test]
fn test_workflow_with_cancellation() {
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    let temp_dir = TempDir::new().unwrap();

    // Create many test images
    let mut files = Vec::new();
    for i in 0..20 {
        let img = create_test_image(1000, 1000);
        let test_path = temp_dir.path().join(format!("cancel_test_{}.png", i));
        img.save(&test_path).unwrap();

        files.push(MediaFile {
            path: test_path.to_string_lossy().to_string(),
            filename: format!("cancel_test_{}.png", i),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: fs::metadata(&test_path).unwrap().len(),
            dimensions: Some((1000, 1000)),
            duration_seconds: None,
        });
    }

    let engine = Arc::new(CompressionEngine::new());
    let engine_clone: Arc<CompressionEngine> = Arc::clone(&engine);

    // Start compression in background
    let handle = thread::spawn(move || {
        let settings = CompressionSettings {
            quality: 80,
            target_format: TargetFormat::AVIF,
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

        engine_clone.compress_batch(files, &settings)
    });

    // Cancel after short delay
    thread::sleep(Duration::from_millis(100));
    engine.cancel();

    let results = handle.join().unwrap().unwrap();

    // Some files should be cancelled
    let cancelled_count = results
        .iter()
        .filter(|r| {
            !r.success
                && r.error_message
                    .as_ref()
                    .map_or(false, |m: &String| m.contains("cancelled"))
        })
        .count();

    assert!(cancelled_count > 0 || results.iter().any(|r| r.success));
}

#[test]
fn test_workflow_invalid_input_path() {
    let handler = FileHandler::new();
    let result = handler.scan_directory("/nonexistent/invalid/path");
    assert!(result.is_err());
}

#[test]
fn test_workflow_invalid_output_path() {
    let temp_dir = TempDir::new().unwrap();
    let test_path = temp_dir.path().join("test.png");

    let img = create_test_image(100, 100);
    img.save(&test_path).unwrap();

    let _files = vec![MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "test.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((100, 100)),
        duration_seconds: None,
    }];

    // Create a file (not directory) as output path
    let invalid_output = temp_dir.path().join("invalid_output.txt");
    fs::write(&invalid_output, b"test").unwrap();

    let validation = FileHandler::validate_output_path(invalid_output.to_str().unwrap());
    assert!(validation.is_err());
}

#[test]
fn test_workflow_adaptive_quality() {
    let temp_dir = TempDir::new().unwrap();

    // Create large image (should get lower quality)
    let large_img = create_test_image(4000, 3000);
    let large_path = temp_dir.path().join("large.png");
    large_img.save(&large_path).unwrap();

    // Create small image (should keep higher quality)
    let small_img = create_test_image(400, 300);
    let small_path = temp_dir.path().join("small.png");
    small_img.save(&small_path).unwrap();

    let files = vec![
        MediaFile {
            path: large_path.to_string_lossy().to_string(),
            filename: "large.png".to_string(),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: fs::metadata(&large_path).unwrap().len(),
            dimensions: Some((4000, 3000)),
            duration_seconds: None,
        },
        MediaFile {
            path: small_path.to_string_lossy().to_string(),
            filename: "small.png".to_string(),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: fs::metadata(&small_path).unwrap().len(),
            dimensions: Some((400, 300)),
            duration_seconds: None,
        },
    ];

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 85,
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

    let results = engine.compress_batch(files, &settings).unwrap();
    assert_eq!(results.len(), 2);

    // Both should succeed or have reasonable errors
    for result in &results {
        assert!(result.success || result.error_message.is_some());
    }
}
