use crate::file_handler::FileHandler;
use anyhow::Result;
use std::fs;
use std::path::Path;

fn create_test_structure(base: &Path) -> Result<()> {
    fs::create_dir_all(base.join("subdir1"))?;
    fs::create_dir_all(base.join("subdir2"))?;

    // Create test images
    let img = image::DynamicImage::new_rgb8(50, 50);
    img.save(base.join("test1.jpg"))?;
    img.save(base.join("test2.png"))?;
    img.save(base.join("subdir1/test3.webp"))?;
    img.save(base.join("subdir2/test4.jpg"))?;

    // Create non-image files
    fs::write(base.join("readme.txt"), "test")?;
    fs::write(base.join("subdir1/data.json"), "{}")?;

    Ok(())
}

#[test]
fn test_scan_directory_validation() {
    let handler = FileHandler::new();

    // Test non-existent path
    let result = handler.scan_directory("/nonexistent/path/12345");
    assert!(result.is_err());
}

#[test]
fn test_scan_empty_directory() {
    let temp_dir = tempfile::tempdir().unwrap();
    let handler = FileHandler::new();

    let result = handler
        .scan_directory(temp_dir.path().to_str().unwrap())
        .unwrap();
    assert_eq!(result.len(), 0);
}

#[test]
fn test_scan_directory_with_files() {
    let temp_dir = tempfile::tempdir().unwrap();
    create_test_structure(temp_dir.path()).unwrap();

    let handler = FileHandler::new();
    let result = handler
        .scan_directory(temp_dir.path().to_str().unwrap())
        .unwrap();

    // Non-recursive scan: only the 2 root-level image files
    assert_eq!(result.len(), 2);

    // Should be sorted by size (descending)
    for i in 0..result.len() - 1 {
        assert!(result[i].size_bytes >= result[i + 1].size_bytes);
    }
}

#[test]
fn test_scan_directory_recursive_depth() {
    let temp_dir = tempfile::tempdir().unwrap();
    create_test_structure(temp_dir.path()).unwrap();

    let handler = FileHandler::new();

    // Depth 0 - only root
    let result = handler
        .scan_directory_recursive(temp_dir.path().to_str().unwrap(), 1)
        .unwrap();
    assert_eq!(result.len(), 2); // Only root level images

    // Depth 2 - all files
    let result = handler
        .scan_directory_recursive(temp_dir.path().to_str().unwrap(), 2)
        .unwrap();
    assert_eq!(result.len(), 4); // All images
}

#[test]
fn test_file_type_detection() {
    let temp_dir = tempfile::tempdir().unwrap();
    let img = image::DynamicImage::new_rgb8(50, 50);

    let test_files = vec![
        ("test.jpg", "JPEG"),
        ("test.png", "PNG"),
        ("test.webp", "WebP"),
    ];

    let handler = FileHandler::new();

    for (filename, expected_format) in test_files {
        let path = temp_dir.path().join(filename);
        img.save(&path).unwrap();

        let files = handler
            .scan_directory(temp_dir.path().to_str().unwrap())
            .unwrap();
        let file = files.iter().find(|f| f.filename == filename).unwrap();

        match &file.file_type {
            crate::models::FileType::Image(format) => {
                assert_eq!(format!("{:?}", format), expected_format);
            }
            _ => panic!("Expected image file type"),
        }
    }
}

#[test]
fn test_dimensions_extraction() {
    let temp_dir = tempfile::tempdir().unwrap();
    let img = image::DynamicImage::new_rgb8(123, 456);
    let path = temp_dir.path().join("test.png");
    img.save(&path).unwrap();

    let handler = FileHandler::new();
    let files = handler
        .scan_directory(temp_dir.path().to_str().unwrap())
        .unwrap();

    assert_eq!(files.len(), 1);
    assert_eq!(files[0].dimensions, Some((123, 456)));
}

#[test]
fn test_corrupted_file_handling() {
    let temp_dir = tempfile::tempdir().unwrap();
    let path = temp_dir.path().join("corrupted.jpg");

    // Create a corrupted file
    fs::write(&path, b"not a real image").unwrap();

    let handler = FileHandler::new();
    let result = handler
        .scan_directory(temp_dir.path().to_str().unwrap())
        .unwrap();

    // File is detected by extension but dimensions will be None
    assert_eq!(result.len(), 1);
    assert!(result[0].dimensions.is_none());
}

#[test]
fn test_symlink_handling() {
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let temp_dir = tempfile::tempdir().unwrap();
        let img = image::DynamicImage::new_rgb8(50, 50);
        let real_path = temp_dir.path().join("real.png");
        img.save(&real_path).unwrap();

        let link_path = temp_dir.path().join("link.png");
        symlink(&real_path, &link_path).unwrap();

        let handler = FileHandler::new();
        let result = handler
            .scan_directory(temp_dir.path().to_str().unwrap())
            .unwrap();

        // Should handle symlinks properly
        assert!(result.len() >= 1);
    }
}

#[test]
fn test_large_directory() {
    let temp_dir = tempfile::tempdir().unwrap();
    let img = image::DynamicImage::new_rgb8(10, 10);

    // Create 100 test files
    for i in 0..100 {
        let path = temp_dir.path().join(format!("test_{}.png", i));
        img.save(&path).unwrap();
    }

    let handler = FileHandler::new();
    let result = handler
        .scan_directory(temp_dir.path().to_str().unwrap())
        .unwrap();

    assert_eq!(result.len(), 100);
}

#[test]
fn test_special_characters_in_filename() {
    let temp_dir = tempfile::tempdir().unwrap();
    let img = image::DynamicImage::new_rgb8(50, 50);

    let special_names = vec![
        "test with spaces.png",
        "test-with-dashes.png",
        "test_with_underscores.png",
    ];

    for name in &special_names {
        let path = temp_dir.path().join(name);
        img.save(&path).unwrap();
    }

    let handler = FileHandler::new();
    let result = handler
        .scan_directory(temp_dir.path().to_str().unwrap())
        .unwrap();

    assert_eq!(result.len(), special_names.len());

    for name in special_names {
        assert!(result.iter().any(|f| f.filename == name));
    }
}
