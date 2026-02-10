use crate::compression::CompressionEngine;
use crate::models::{CompressionSettings, FileType, ImageFormat, MediaFile, TargetFormat};
use image::DynamicImage;

#[test]
fn test_zero_byte_file() {
    let temp_dir = tempfile::tempdir().unwrap();
    let path = temp_dir.path().join("zero.png");
    std::fs::write(&path, b"").unwrap();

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

    let file = MediaFile {
        path: path.to_string_lossy().to_string(),
        filename: "zero.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: 0,
        dimensions: None,
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert!(!results[0].success);
}

#[test]
fn test_extremely_large_dimensions() {
    let temp_dir = tempfile::tempdir().unwrap();
    let path = temp_dir.path().join("huge.png");

    // Create a very large image
    let img = DynamicImage::new_rgb8(10000, 10000);
    img.save(&path).unwrap();

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        output_folder: Some(temp_dir.path().to_string_lossy().to_string()),
        adaptive_compression: true,
        max_width: Some(2000),
        max_height: Some(2000),
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let file = MediaFile {
        path: path.to_string_lossy().to_string(),
        filename: "huge.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: std::fs::metadata(&path).unwrap().len(),
        dimensions: Some((10000, 10000)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert_eq!(results.len(), 1);
}

#[test]
fn test_1x1_pixel_image() {
    let temp_dir = tempfile::tempdir().unwrap();
    let path = temp_dir.path().join("tiny.png");

    let img = DynamicImage::new_rgb8(1, 1);
    img.save(&path).unwrap();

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
        path: path.to_string_lossy().to_string(),
        filename: "tiny.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: std::fs::metadata(&path).unwrap().len(),
        dimensions: Some((1, 1)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert_eq!(results.len(), 1);
}

#[test]
fn test_quality_extremes() {
    let temp_dir = tempfile::tempdir().unwrap();
    let path = temp_dir.path().join("quality_test.png");

    let img = DynamicImage::new_rgb8(100, 100);
    img.save(&path).unwrap();

    let engine = CompressionEngine::new();

    // Test minimum quality
    let settings_min = CompressionSettings {
        quality: 1,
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
        path: path.to_string_lossy().to_string(),
        filename: "quality_test.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: std::fs::metadata(&path).unwrap().len(),
        dimensions: Some((100, 100)),
        duration_seconds: None,
    };

    let results = engine
        .compress_batch(vec![file.clone()], &settings_min)
        .unwrap();
    assert_eq!(results.len(), 1);

    // Test maximum quality
    let settings_max = CompressionSettings {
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

    let results = engine.compress_batch(vec![file], &settings_max).unwrap();
    assert_eq!(results.len(), 1);
}

#[test]
fn test_readonly_output_directory() {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let temp_dir = tempfile::tempdir().unwrap();
        let readonly_dir = temp_dir.path().join("readonly");
        std::fs::create_dir(&readonly_dir).unwrap();

        let path = temp_dir.path().join("test.png");
        let img = DynamicImage::new_rgb8(100, 100);
        img.save(&path).unwrap();

        // Make directory read-only
        let mut perms = std::fs::metadata(&readonly_dir).unwrap().permissions();
        perms.set_mode(0o444);
        std::fs::set_permissions(&readonly_dir, perms).unwrap();

        let engine = CompressionEngine::new();
        let settings = CompressionSettings {
            quality: 80,
            target_format: TargetFormat::WebP,
            overwrite_original: false,
            create_backup: false,
            output_folder: Some(readonly_dir.to_string_lossy().to_string()),
            adaptive_compression: false,
            max_width: None,
            max_height: None,
            strip_metadata: true,
            use_parallel: false,
            keep_in_subfolder: false,
        };

        let file = MediaFile {
            path: path.to_string_lossy().to_string(),
            filename: "test.png".to_string(),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: std::fs::metadata(&path).unwrap().len(),
            dimensions: Some((100, 100)),
            duration_seconds: None,
        };

        let results = engine.compress_batch(vec![file], &settings).unwrap();
        assert!(!results[0].success);
    }
}

#[test]
fn test_disk_full_simulation() {
    // This is hard to test without actually filling the disk
    // We'll just ensure the error is handled gracefully
    let temp_dir = tempfile::tempdir().unwrap();
    let path = temp_dir.path().join("test.png");

    let img = DynamicImage::new_rgb8(100, 100);
    img.save(&path).unwrap();

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        output_folder: Some("/dev/full".to_string()), // Unix special file that simulates full disk
        adaptive_compression: false,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: false,
    };

    let file = MediaFile {
        path: path.to_string_lossy().to_string(),
        filename: "test.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: std::fs::metadata(&path).unwrap().len(),
        dimensions: Some((100, 100)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    // Should handle error gracefully
    assert_eq!(results.len(), 1);
}

#[test]
fn test_concurrent_same_file() {
    use std::sync::Arc;
    use std::thread;

    let temp_dir = tempfile::tempdir().unwrap();
    let path = temp_dir.path().join("concurrent.png");

    let img = DynamicImage::new_rgb8(100, 100);
    img.save(&path).unwrap();

    let engine = Arc::new(CompressionEngine::new());
    let settings = Arc::new(CompressionSettings {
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
    });

    let file = Arc::new(MediaFile {
        path: path.to_string_lossy().to_string(),
        filename: "concurrent.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: std::fs::metadata(&path).unwrap().len(),
        dimensions: Some((100, 100)),
        duration_seconds: None,
    });

    let mut handles = vec![];

    for _ in 0..5 {
        let engine = Arc::clone(&engine);
        let settings = Arc::clone(&settings);
        let file = Arc::clone(&file);

        let handle = thread::spawn(move || engine.compress_batch(vec![(*file).clone()], &settings));

        handles.push(handle);
    }

    for handle in handles {
        let result = handle.join().unwrap();
        assert!(result.is_ok());
    }
}

#[test]
fn test_unicode_filenames() {
    let temp_dir = tempfile::tempdir().unwrap();
    let unicode_names = vec!["测试.png", "тест.png", "テスト.png", "🎨emoji.png"];

    let img = DynamicImage::new_rgb8(50, 50);

    for name in &unicode_names {
        let path = temp_dir.path().join(name);
        if img.save(&path).is_ok() {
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
                path: path.to_string_lossy().to_string(),
                filename: name.to_string(),
                file_type: FileType::Image(ImageFormat::PNG),
                size_bytes: std::fs::metadata(&path).unwrap().len(),
                dimensions: Some((50, 50)),
                duration_seconds: None,
            };

            let results = engine.compress_batch(vec![file], &settings).unwrap();
            assert_eq!(results.len(), 1);
        }
    }
}

#[test]
fn test_aspect_ratio_extremes() {
    let temp_dir = tempfile::tempdir().unwrap();

    // Very wide image
    let wide_path = temp_dir.path().join("wide.png");
    let wide_img = DynamicImage::new_rgb8(1000, 10);
    wide_img.save(&wide_path).unwrap();

    // Very tall image
    let tall_path = temp_dir.path().join("tall.png");
    let tall_img = DynamicImage::new_rgb8(10, 1000);
    tall_img.save(&tall_path).unwrap();

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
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

    let files = vec![
        MediaFile {
            path: wide_path.to_string_lossy().to_string(),
            filename: "wide.png".to_string(),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: std::fs::metadata(&wide_path).unwrap().len(),
            dimensions: Some((1000, 10)),
            duration_seconds: None,
        },
        MediaFile {
            path: tall_path.to_string_lossy().to_string(),
            filename: "tall.png".to_string(),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: std::fs::metadata(&tall_path).unwrap().len(),
            dimensions: Some((10, 1000)),
            duration_seconds: None,
        },
    ];

    let results = engine.compress_batch(files, &settings).unwrap();
    assert_eq!(results.len(), 2);
}

#[test]
fn test_all_format_conversions() {
    let temp_dir = tempfile::tempdir().unwrap();
    let path = temp_dir.path().join("test.png");

    let img = DynamicImage::new_rgb8(100, 100);
    img.save(&path).unwrap();

    let engine = CompressionEngine::new();
    let formats = vec![
        TargetFormat::PNG,
        TargetFormat::JPEG,
        TargetFormat::WebP,
        TargetFormat::AVIF,
    ];

    for format in formats {
        let settings = CompressionSettings {
            quality: 80,
            target_format: format.clone(),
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
            path: path.to_string_lossy().to_string(),
            filename: "test.png".to_string(),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: std::fs::metadata(&path).unwrap().len(),
            dimensions: Some((100, 100)),
            duration_seconds: None,
        };

        let results = engine.compress_batch(vec![file], &settings).unwrap();
        assert_eq!(results.len(), 1);
    }
}
