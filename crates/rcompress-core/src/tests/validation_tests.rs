use crate::file_handler::FileHandler;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_validate_empty_path() {
    let result = FileHandler::validate_path("");
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("empty"));
}

#[test]
fn test_validate_nonexistent_path() {
    let result = FileHandler::validate_path("/nonexistent/path/12345");
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("does not exist"));
}

#[test]
fn test_validate_file_not_directory() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("test.txt");
    fs::write(&file_path, b"test").unwrap();

    let result = FileHandler::validate_path(file_path.to_str().unwrap());
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("not a directory"));
}

#[test]
fn test_validate_valid_directory() {
    let temp_dir = TempDir::new().unwrap();
    let result = FileHandler::validate_path(temp_dir.path().to_str().unwrap());
    assert!(result.is_ok());
}

#[test]
fn test_validate_output_empty_path() {
    let result = FileHandler::validate_output_path("");
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("empty"));
}

#[test]
fn test_validate_output_creates_directory() {
    let temp_dir = TempDir::new().unwrap();
    let new_dir = temp_dir.path().join("new_output");

    let result = FileHandler::validate_output_path(new_dir.to_str().unwrap());
    assert!(result.is_ok());
    assert!(new_dir.exists());
}

#[test]
fn test_validate_output_existing_directory() {
    let temp_dir = TempDir::new().unwrap();
    let result = FileHandler::validate_output_path(temp_dir.path().to_str().unwrap());
    assert!(result.is_ok());
}

#[test]
fn test_validate_output_file_not_directory() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("test.txt");
    fs::write(&file_path, b"test").unwrap();

    let result = FileHandler::validate_output_path(file_path.to_str().unwrap());
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("not a directory"));
}

#[cfg(unix)]
#[test]
fn test_validate_readonly_directory() {
    use std::os::unix::fs::PermissionsExt;

    let temp_dir = TempDir::new().unwrap();
    let readonly_dir = temp_dir.path().join("readonly");
    fs::create_dir(&readonly_dir).unwrap();

    // Make directory read-only
    let mut perms = fs::metadata(&readonly_dir).unwrap().permissions();
    perms.set_mode(0o444);
    fs::set_permissions(&readonly_dir, perms).unwrap();

    let result = FileHandler::validate_output_path(readonly_dir.to_str().unwrap());
    assert!(result.is_err());

    // Cleanup: restore permissions
    let mut perms = fs::metadata(&readonly_dir).unwrap().permissions();
    perms.set_mode(0o755);
    let _ = fs::set_permissions(&readonly_dir, perms);
}

#[test]
fn test_scan_with_invalid_path() {
    let handler = FileHandler::new();
    let result = handler.scan_directory("/nonexistent/path");
    assert!(result.is_err());
}

#[test]
fn test_scan_recursive_with_invalid_path() {
    let handler = FileHandler::new();
    let result = handler.scan_directory_recursive("/nonexistent/path", 5);
    assert!(result.is_err());
}
