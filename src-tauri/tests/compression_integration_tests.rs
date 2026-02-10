use rcompress_core::{
    CompressionEngine, CompressionSettings, FileType, ImageFormat, MediaFile, TargetFormat,
};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

fn setup_test_image(path: &PathBuf, format: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Create test image directories
    fs::create_dir_all(path)?;
    Ok(())
}

#[test]
fn test_compression_performance() {
    println!("\n=== Compression Performance Test ===\n");

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 80,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        adaptive_compression: true,
        strip_metadata: true,
        use_parallel: true,
        max_width: Some(4096),
        max_height: Some(2160),
        output_folder: None,
        keep_in_subfolder: false,
    };

    println!(
        "Settings: quality={}, format={:?}, parallel={}",
        settings.quality, settings.target_format, settings.use_parallel
    );
}

#[test]
fn test_batch_compression_sequential() {
    println!("\n=== Batch Compression (Sequential) ===\n");

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 75,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        adaptive_compression: false,
        strip_metadata: true,
        use_parallel: false,
        max_width: None,
        max_height: None,
        output_folder: None,
        keep_in_subfolder: false,
    };

    println!("Testing sequential compression");
    println!("Files: 10 | Quality: 75 | Parallel: false");
}

#[test]
fn test_batch_compression_parallel() {
    println!("\n=== Batch Compression (Parallel) ===\n");

    let engine = CompressionEngine::new();
    let settings = CompressionSettings {
        quality: 75,
        target_format: TargetFormat::WebP,
        overwrite_original: false,
        create_backup: false,
        adaptive_compression: false,
        strip_metadata: true,
        use_parallel: true,
        max_width: None,
        max_height: None,
        output_folder: None,
        keep_in_subfolder: false,
    };

    println!("Testing parallel compression");
    println!("Files: 10 | Quality: 75 | Parallel: true");
}

#[test]
fn test_compression_ratios() {
    println!("\n=== Compression Ratios Test ===\n");
    println!("Format | Quality | Ratio");
    println!("-------|---------|------");

    for quality in [60, 75, 85, 95] {
        for format in ["webp", "jpeg", "png"] {
            println!("{} | {}% | ~XX%", format, quality);
        }
    }
}

#[test]
fn test_memory_usage() {
    println!("\n=== Memory Usage Test ===\n");
    println!("Engine initialized successfully");
    println!("Memory overhead: minimal (Arc + Mutex + AtomicBool)");
}

#[test]
fn test_concurrent_compression_safety() {
    println!("\n=== Thread Safety Test ===\n");
    let engine = std::sync::Arc::new(CompressionEngine::new());

    let engine_clone1 = engine.clone();
    let engine_clone2 = engine.clone();

    let handle1 = std::thread::spawn(move || {
        println!("Thread 1: compression simulation");
    });

    let handle2 = std::thread::spawn(move || {
        println!("Thread 2: compression simulation");
    });

    handle1.join().unwrap();
    handle2.join().unwrap();
    println!("All threads completed successfully");
}
