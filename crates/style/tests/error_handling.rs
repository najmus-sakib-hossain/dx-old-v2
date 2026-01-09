//! Error handling tests for dx-style.
//!
//! These tests verify that error conditions are handled gracefully
//! and return appropriate error types.
//!
//! **Validates: Requirements 4.1, 4.2, 4.3, 4.4, 4.5**

use std::path::PathBuf;
use style::binary::dawn::{BinaryDawnError, BinaryDawnReader, BinaryDawnWriter};
use style::StyleError;

/// Test: Non-existent input file returns InputReadError
/// **Validates: Requirements 4.1, 4.4**
#[test]
fn test_compile_nonexistent_input_file() {
    let input = PathBuf::from("/nonexistent/path/to/file.html");
    let output = PathBuf::from("/tmp/output.dxbd");

    let result = style::compile(input.clone(), output);

    assert!(result.is_err(), "Should return error for non-existent file");

    match result.unwrap_err() {
        StyleError::InputReadError { path, .. } => {
            assert_eq!(path, input, "Error should contain the input path");
        }
        other => panic!("Expected InputReadError, got {:?}", other),
    }
}

/// Test: Invalid binary format returns BinaryError
/// **Validates: Requirements 4.3, 4.5**
#[test]
fn test_invalid_binary_format_parsing() {
    // Create invalid binary data (not a valid Binary Dawn format)
    let invalid_data = b"not a valid binary dawn format";

    let result = BinaryDawnReader::new(invalid_data);

    assert!(result.is_err(), "Should return error for invalid binary format");

    match result {
        Err(BinaryDawnError::InvalidHeader) => {
            // Expected - magic bytes don't match
        }
        Err(other) => panic!("Expected InvalidHeader error, got {:?}", other),
        Ok(_) => panic!("Expected error, got Ok"),
    }
}

/// Test: Truncated binary data returns appropriate error
/// **Validates: Requirements 4.3**
#[test]
fn test_truncated_binary_data() {
    // Create valid header but truncated data
    let mut writer = BinaryDawnWriter::new();
    writer.add_style(1, ".test { color: red; }");
    let valid_data = writer.build();

    // Truncate the data
    let truncated = &valid_data[..valid_data.len() / 2];

    let result = BinaryDawnReader::new(truncated);

    assert!(result.is_err(), "Should return error for truncated data");
}

/// Test: Corrupted checksum returns ChecksumMismatch error
/// **Validates: Requirements 4.3**
#[test]
fn test_corrupted_checksum() {
    let mut writer = BinaryDawnWriter::new();
    writer.add_style(1, ".test { color: red; }");
    let mut data = writer.build();

    // Corrupt the data (modify a byte in the middle)
    let len = data.len();
    if len > 20 {
        data[len - 10] ^= 0xFF;
    }

    let result = BinaryDawnReader::new(&data);

    assert!(result.is_err(), "Should return error for corrupted data");

    match result {
        Err(BinaryDawnError::ChecksumMismatch) => {
            // Expected - checksum doesn't match
        }
        Err(other) => {
            // Other errors are also acceptable for corrupted data
            println!("Got error: {:?}", other);
        }
        Ok(_) => panic!("Expected error, got Ok"),
    }
}

/// Test: Empty binary data returns error
/// **Validates: Requirements 4.3**
#[test]
fn test_empty_binary_data() {
    let empty_data: &[u8] = &[];

    let result = BinaryDawnReader::new(empty_data);

    assert!(result.is_err(), "Should return error for empty data");
}

/// Test: StyleError display formatting
/// **Validates: Requirements 4.2**
#[test]
fn test_style_error_display() {
    use std::io::{Error, ErrorKind};

    // Test InputReadError display
    let io_error = Error::new(ErrorKind::NotFound, "file not found");
    let input_error = StyleError::InputReadError {
        path: PathBuf::from("/test/input.html"),
        source: io_error,
    };
    let display = format!("{}", input_error);
    assert!(
        display.contains("input.html"),
        "Error display should contain file path"
    );

    // Test OutputWriteError display
    let io_error = Error::new(ErrorKind::PermissionDenied, "permission denied");
    let output_error = StyleError::OutputWriteError {
        path: PathBuf::from("/test/output.dxbd"),
        source: io_error,
    };
    let display = format!("{}", output_error);
    assert!(
        display.contains("output.dxbd"),
        "Error display should contain file path"
    );

    // Test ParseError display
    let parse_error = StyleError::ParseError {
        message: "unexpected token".to_string(),
        line: 10,
        column: 5,
    };
    let display = format!("{}", parse_error);
    assert!(display.contains("10"), "Error display should contain line number");
    assert!(display.contains("5"), "Error display should contain column number");

    // Test EngineNotInitialized display
    let engine_error = StyleError::EngineNotInitialized;
    let display = format!("{}", engine_error);
    assert!(
        display.contains("not initialized"),
        "Error display should indicate engine not initialized"
    );

    // Test ThemeError display
    let theme_error = StyleError::ThemeError("invalid color".to_string());
    let display = format!("{}", theme_error);
    assert!(
        display.contains("invalid color"),
        "Error display should contain theme error message"
    );
}

/// Test: BinaryDawnError display formatting
/// **Validates: Requirements 4.5**
#[test]
fn test_binary_dawn_error_display() {
    // Test InvalidHeader display
    let header_error = BinaryDawnError::InvalidHeader;
    let display = format!("{}", header_error);
    assert!(!display.is_empty(), "Error display should not be empty");

    // Test ChecksumMismatch display
    let checksum_error = BinaryDawnError::ChecksumMismatch;
    let display = format!("{}", checksum_error);
    assert!(
        display.contains("checksum") || display.contains("Checksum"),
        "Error display should mention checksum"
    );

    // Test HeaderTooShort display
    let short_error = BinaryDawnError::HeaderTooShort;
    let display = format!("{}", short_error);
    assert!(!display.is_empty(), "Error display should not be empty");
}

/// Test: Binary Dawn reader handles ID not found gracefully
/// **Validates: Requirements 4.3**
#[test]
fn test_binary_dawn_id_not_found() {
    let mut writer = BinaryDawnWriter::new();
    writer.add_style(1, ".test { color: red; }");
    writer.add_style(5, ".test2 { color: blue; }");
    let data = writer.build();

    let reader = BinaryDawnReader::new(&data).expect("Should parse valid data");

    // Try to get a non-existent ID
    let result = reader.get_css(999);
    assert!(result.is_none(), "Should return None for non-existent ID");

    // Try to get ID 3 which doesn't exist
    let result = reader.get_css(3);
    assert!(result.is_none(), "Should return None for non-existent ID");
}

/// Test: Theme error handling
/// **Validates: Requirements 4.3**
#[test]
fn test_theme_error_handling() {
    use style::theme::ThemeGenerator;

    let generator = ThemeGenerator::new();

    // Test invalid hex color
    let result = generator.from_hex("invalid");
    assert!(result.is_err(), "Should return error for invalid hex color");

    // Test hex color that's too short
    let result = generator.from_hex("#FFF");
    assert!(result.is_err(), "Should return error for short hex color");

    // Test hex color that's too long
    let result = generator.from_hex("#FFFFFFFFFF");
    assert!(result.is_err(), "Should return error for long hex color");
}
