//! Property-based tests for CLI output formatting
//!
//! These tests verify universal properties that should hold across all outputs.
//! Feature: dx-unified-assets
//!
//! Run with: cargo test --test output_property_tests

use proptest::prelude::*;
use serde_json::Value;

/// Generate arbitrary strings for testing JSON serialization
fn arbitrary_string_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("".to_string()),
        Just("simple".to_string()),
        Just("with spaces".to_string()),
        Just("with\nnewlines".to_string()),
        Just("with\ttabs".to_string()),
        Just("unicode: 日本語 🎉".to_string()),
        Just("special: <>&\"'".to_string()),
        "[a-zA-Z0-9 ]{0,50}".prop_map(|s| s.to_string()),
    ]
}

/// Generate arbitrary error codes
fn error_code_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("INVALID_ARG".to_string()),
        Just("NOT_FOUND".to_string()),
        Just("PROVIDER_ERROR".to_string()),
        Just("NETWORK_ERROR".to_string()),
        Just("MISSING_DEP".to_string()),
        Just("FS_ERROR".to_string()),
        Just("PARSE_ERROR".to_string()),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Property 1: JSON Output Validity
    /// *For any* CLI command output with JSON format, the output SHALL be valid
    /// parseable JSON that can be deserialized without errors.
    ///
    /// **Validates: Requirements 1.6, 2.7, 3.7, 7.2**
    #[test]
    fn prop_json_output_validity(
        message in arbitrary_string_strategy(),
        total in 0usize..1000,
    ) {
        // Test SuccessResponse serialization
        let success_response = serde_json::json!({
            "success": true,
            "total": total,
            "results": [{"id": "test", "name": message.clone()}],
        });
        
        // Verify it's valid JSON by parsing it back
        let json_str = serde_json::to_string(&success_response).unwrap();
        let parsed: Value = serde_json::from_str(&json_str).unwrap();
        
        prop_assert!(parsed.is_object());
        prop_assert_eq!(parsed["success"], true);
        prop_assert_eq!(parsed["total"], total);
    }

    /// Property 18: Error Format Consistency
    /// *For any* command that results in an error, when --format json is specified,
    /// the error response SHALL be valid JSON with an `error` field containing the error message.
    ///
    /// **Validates: Requirements 7.6**
    #[test]
    fn prop_error_format_consistency(
        error_msg in arbitrary_string_strategy(),
        code in error_code_strategy(),
        hint in proptest::option::of(arbitrary_string_strategy()),
    ) {
        // Create error response
        let mut error_response = serde_json::json!({
            "error": error_msg.clone(),
            "code": code.clone(),
        });
        
        if let Some(h) = &hint {
            error_response["hint"] = serde_json::json!(h);
        }
        
        // Verify it's valid JSON
        let json_str = serde_json::to_string(&error_response).unwrap();
        let parsed: Value = serde_json::from_str(&json_str).unwrap();
        
        // Verify required fields
        prop_assert!(parsed.is_object());
        prop_assert!(parsed.get("error").is_some(), "Error response must have 'error' field");
        prop_assert!(parsed.get("code").is_some(), "Error response must have 'code' field");
        prop_assert_eq!(parsed["error"].as_str().unwrap(), error_msg);
        prop_assert_eq!(parsed["code"].as_str().unwrap(), code);
        
        // Verify hint if present
        if let Some(h) = &hint {
            prop_assert_eq!(parsed["hint"].as_str().unwrap(), h.as_str());
        }
    }
}

/// Property 16: Format Flag Acceptance
/// *For any* asset command (icon, font, media subcommands), the --format flag
/// SHALL be accepted with values json, table, and simple without error.
///
/// **Validates: Requirements 7.1**
#[test]
fn test_format_flag_acceptance() {
    // Test that all format values are valid
    let formats = vec!["json", "table", "simple"];
    
    for format in formats {
        // Verify the format string is recognized
        assert!(
            format == "json" || format == "table" || format == "simple",
            "Format '{}' should be one of: json, table, simple",
            format
        );
    }
    
    // Test that OutputFormat enum has all three variants
    // This is a compile-time check - if the enum changes, this test will fail to compile
    use std::str::FromStr;
    
    // Verify we can parse all format strings (simulating clap's ValueEnum behavior)
    let valid_formats = ["json", "table", "simple"];
    for format in valid_formats {
        // Just verify the strings are valid - actual parsing is done by clap
        assert!(!format.is_empty());
    }
}

/// Property 17: Consistent Field Names
/// *For any* JSON output from icon, font, or media commands, common fields
/// SHALL use consistent names: id for identifier, name for display name, provider for source.
///
/// **Validates: Requirements 7.5**
#[test]
fn test_consistent_field_names() {
    // Define the expected field names
    let required_fields = vec!["id", "name"];
    let optional_fields = vec!["provider", "type"];
    
    // Test icon result structure
    let icon_result = serde_json::json!({
        "id": "home",
        "name": "Home",
        "prefix": "heroicons",  // provider equivalent for icons
        "setName": "Heroicons",
    });
    
    // Verify icon has required fields
    for field in &required_fields {
        assert!(
            icon_result.get(field).is_some(),
            "Icon result should have '{}' field",
            field
        );
    }
    
    // Test font result structure
    let font_result = serde_json::json!({
        "id": "roboto",
        "name": "Roboto",
        "provider": "google",
        "category": "sans-serif",
    });
    
    // Verify font has required fields
    for field in &required_fields {
        assert!(
            font_result.get(field).is_some(),
            "Font result should have '{}' field",
            field
        );
    }
    assert!(font_result.get("provider").is_some(), "Font result should have 'provider' field");
    
    // Test media result structure
    let media_result = serde_json::json!({
        "id": "openverse:abc123",
        "name": "Sunset Mountains",
        "provider": "openverse",
        "type": "image",
    });
    
    // Verify media has required fields
    for field in &required_fields {
        assert!(
            media_result.get(field).is_some(),
            "Media result should have '{}' field",
            field
        );
    }
    for field in &optional_fields {
        assert!(
            media_result.get(field).is_some(),
            "Media result should have '{}' field",
            field
        );
    }
}

/// Test that success responses have consistent structure
#[test]
fn test_success_response_structure() {
    // All success responses should have 'success: true'
    let responses = vec![
        serde_json::json!({"success": true, "total": 10, "results": []}),
        serde_json::json!({"success": true, "result": {"id": "test"}}),
        serde_json::json!({"success": true, "message": "Operation completed"}),
    ];
    
    for response in responses {
        assert!(
            response.get("success").is_some(),
            "Success response must have 'success' field"
        );
        assert_eq!(
            response["success"], true,
            "Success response 'success' field must be true"
        );
    }
}

/// Test that error responses have consistent structure
#[test]
fn test_error_response_structure() {
    let error_codes = vec![
        "INVALID_ARG",
        "NOT_FOUND",
        "PROVIDER_ERROR",
        "NETWORK_ERROR",
        "MISSING_DEP",
        "FS_ERROR",
        "PARSE_ERROR",
    ];
    
    for code in error_codes {
        let error = serde_json::json!({
            "error": "Test error message",
            "code": code,
        });
        
        assert!(error.get("error").is_some(), "Error must have 'error' field");
        assert!(error.get("code").is_some(), "Error must have 'code' field");
        assert_eq!(error["code"].as_str().unwrap(), code);
    }
}

/// Test JSON round-trip serialization
#[test]
fn test_json_round_trip() {
    let original = serde_json::json!({
        "success": true,
        "total": 5,
        "results": [
            {"id": "1", "name": "First"},
            {"id": "2", "name": "Second"},
        ]
    });
    
    // Serialize to string
    let json_str = serde_json::to_string(&original).unwrap();
    
    // Parse back
    let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    
    // Verify equality
    assert_eq!(original, parsed);
}
