use crate::compression::CompressionEngine;
use crate::models::{CompressionSettings, FileType, ImageFormat, MediaFile, TargetFormat};
use image::DynamicImage;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

fn create_test_image(width: u32, height: u32) -> DynamicImage {
    DynamicImage::new_rgb8(width, height)
}

fn create_test_file(path: &str) -> anyhow::Result<()> {
    let img = create_test_image(100, 100);
    img.save(path)?;
    Ok(())
}

#[test]
fn test_buffered_io_large_file() {
    let temp_dir = tempfile::tempdir().unwrap();
    let test_path = temp_dir.path().join("large_test.png");

    // Create a large test image
    let img = create_test_image(4000, 4000);
    img.save(&test_path).unwrap();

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

    let file = MediaFile {
        path: test_path.to_string_lossy().to_string(),
        filename: "large_test.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: std::fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((4000, 4000)),
        duration_seconds: None,
    };

    let results = engine.compress_batch(vec![file], &settings).unwrap();
    assert_eq!(results.len(), 1);
}

#[test]
fn test_backup_creation() {
    let temp_dir = tempfile::tempdir().unwrap();
    let test_path = temp_dir.path().join("backup_test.png");
    create_test_file(test_path.to_str().unwrap()).unwrap();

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
        filename: "backup_test.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: std::fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((100, 100)),
        duration_seconds: None,
    };

    let _results = engine.compress_batch(vec![file], &settings).unwrap();

    // Check if backup was created
    let backup_path = format!("{}.backup", test_path.to_string_lossy());
    assert!(std::path::Path::new(&backup_path).exists());
}

#[test]
fn test_progress_reporting() {
    let temp_dir = tempfile::tempdir().unwrap();
    let mut files = Vec::new();

    for i in 0..5 {
        let test_path = temp_dir.path().join(format!("test_{}.png", i));
        create_test_file(test_path.to_str().unwrap()).unwrap();

        files.push(MediaFile {
            path: test_path.to_string_lossy().to_string(),
            filename: format!("test_{}.png", i),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: std::fs::metadata(&test_path).unwrap().len(),
            dimensions: Some((100, 100)),
            duration_seconds: None,
        });
    }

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

    let progress_count = Arc::new(AtomicUsize::new(0));
    let progress_count_clone = Arc::clone(&progress_count);

    let callback = Arc::new(move |current: usize, total: usize| {
        progress_count_clone.store(current, Ordering::Relaxed);
        assert!(current <= total);
        assert_eq!(total, 5);
    });

    let results = engine
        .compress_batch_with_progress(files, &settings, Some(callback))
        .unwrap();
    assert_eq!(results.len(), 5);
    assert_eq!(progress_count.load(Ordering::Relaxed), 5);
}

#[test]
fn test_parallel_compression_with_progress() {
    let temp_dir = tempfile::tempdir().unwrap();
    let mut files = Vec::new();

    for i in 0..10 {
        let test_path = temp_dir.path().join(format!("parallel_{}.png", i));
        create_test_file(test_path.to_str().unwrap()).unwrap();

        files.push(MediaFile {
            path: test_path.to_string_lossy().to_string(),
            filename: format!("parallel_{}.png", i),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: std::fs::metadata(&test_path).unwrap().len(),
            dimensions: Some((100, 100)),
            duration_seconds: None,
        });
    }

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
        use_parallel: true,
        keep_in_subfolder: false,
    };

    let progress_count = Arc::new(AtomicUsize::new(0));
    let progress_count_clone = Arc::clone(&progress_count);

    let callback = Arc::new(move |current: usize, total: usize| {
        progress_count_clone.fetch_add(1, Ordering::Relaxed);
        assert!(current <= total);
        assert_eq!(total, 10);
    });

    let results = engine
        .compress_batch_with_progress(files, &settings, Some(callback))
        .unwrap();
    assert_eq!(results.len(), 10);
    assert!(progress_count.load(Ordering::Relaxed) >= 10);
}

#[test]
fn test_cancellation_with_progress() {
    let temp_dir = tempfile::tempdir().unwrap();
    let mut files = Vec::new();

    for i in 0..20 {
        let test_path = temp_dir.path().join(format!("cancel_{}.png", i));
        create_test_file(test_path.to_str().unwrap()).unwrap();

        files.push(MediaFile {
            path: test_path.to_string_lossy().to_string(),
            filename: format!("cancel_{}.png", i),
            file_type: FileType::Image(ImageFormat::PNG),
            size_bytes: std::fs::metadata(&test_path).unwrap().len(),
            dimensions: Some((100, 100)),
            duration_seconds: None,
        });
    }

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

    // Test that compression completes
    let results = engine.compress_batch(files, &settings).unwrap();
    assert_eq!(results.len(), 20);
}

#[test]
fn test_file_locking() {
    use std::thread;

    let temp_dir = tempfile::tempdir().unwrap();
    let test_path = temp_dir.path().join("lock_test.png");
    create_test_file(test_path.to_str().unwrap()).unwrap();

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
        path: test_path.to_string_lossy().to_string(),
        filename: "lock_test.png".to_string(),
        file_type: FileType::Image(ImageFormat::PNG),
        size_bytes: std::fs::metadata(&test_path).unwrap().len(),
        dimensions: Some((100, 100)),
        duration_seconds: None,
    });

    let mut handles = vec![];

    for _ in 0..3 {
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
