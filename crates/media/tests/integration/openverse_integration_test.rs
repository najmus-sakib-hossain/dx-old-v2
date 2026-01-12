//! Integration tests for Openverse provider.
//!
//! These tests use wiremock to mock Openverse API responses and verify correct parsing
//! and error handling behavior.

use dx_media::providers::OpenverseProvider;
use dx_media::providers::traits::Provider;
use dx_media::types::{License, MediaType, SearchQuery};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// Test successful search parsing with valid Openverse API response.
#[tokio::test]
async fn test_openverse_search_parses_valid_response() {
    let mock_server = MockServer::start().await;

    let fixture = include_str!("fixtures/openverse_success.json");

    Mock::given(method("GET"))
        .and(path("/images/"))
        .and(query_param("q", "sunset"))
        .respond_with(ResponseTemplate::new(200).set_body_string(fixture))
        .mount(&mock_server)
        .await;

    let provider = OpenverseProvider::with_base_url(&mock_server.uri());
    let query = SearchQuery::new("sunset").with_count(10);
    let result = provider.search(&query).await;

    assert!(result.is_ok(), "Search should succeed: {:?}", result.err());

    let search_result = result.unwrap();
    assert_eq!(search_result.total_count, 3, "Should have 3 total results");
    assert_eq!(search_result.assets.len(), 3, "Should have 3 assets");

    // Verify first asset
    let asset1 = &search_result.assets[0];
    assert_eq!(asset1.id, "abc123");
    assert_eq!(asset1.title, "Beautiful Sunset");
    assert_eq!(asset1.provider, "openverse");
    assert_eq!(asset1.media_type, MediaType::Image);
    assert_eq!(asset1.author, "John Doe");
    assert!(!asset1.download_url.is_empty(), "Download URL should not be empty");
    assert!(!asset1.source_url.is_empty(), "Source URL should not be empty");
    assert!(matches!(asset1.license, License::CcBy));

    // Verify second asset with CC0 license
    let asset2 = &search_result.assets[1];
    assert_eq!(asset2.id, "def456");
    assert_eq!(asset2.title, "Mountain Landscape");
    assert!(matches!(asset2.license, License::Cc0));

    // Verify third asset
    let asset3 = &search_result.assets[2];
    assert_eq!(asset3.id, "ghi789");
    assert_eq!(asset3.title, "Ocean Waves");
    assert!(matches!(asset3.license, License::CcBySa));
}

/// Test error handling for malformed JSON responses.
#[tokio::test]
async fn test_openverse_handles_malformed_response() {
    let mock_server = MockServer::start().await;

    let malformed = include_str!("fixtures/openverse_malformed.json");

    Mock::given(method("GET"))
        .and(path("/images/"))
        .respond_with(ResponseTemplate::new(200).set_body_string(malformed))
        .mount(&mock_server)
        .await;

    let provider = OpenverseProvider::with_base_url(&mock_server.uri());
    let query = SearchQuery::new("test").with_count(10);
    let result = provider.search(&query).await;

    assert!(result.is_err(), "Search should fail for malformed JSON");
}

/// Test error handling for HTTP error responses.
#[tokio::test]
async fn test_openverse_handles_http_error() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/images/"))
        .respond_with(ResponseTemplate::new(500).set_body_string("Internal Server Error"))
        .mount(&mock_server)
        .await;

    let provider = OpenverseProvider::with_base_url(&mock_server.uri());
    let query = SearchQuery::new("test").with_count(10);
    let result = provider.search(&query).await;

    assert!(result.is_err(), "Search should fail for HTTP 500 error");
}

/// Test handling of empty search results.
#[tokio::test]
async fn test_openverse_handles_empty_results() {
    let mock_server = MockServer::start().await;

    let empty_response = r#"{
        "result_count": 0,
        "page_count": 0,
        "page_size": 20,
        "page": 1,
        "results": []
    }"#;

    Mock::given(method("GET"))
        .and(path("/images/"))
        .respond_with(ResponseTemplate::new(200).set_body_string(empty_response))
        .mount(&mock_server)
        .await;

    let provider = OpenverseProvider::with_base_url(&mock_server.uri());
    let query = SearchQuery::new("nonexistent").with_count(10);
    let result = provider.search(&query).await;

    assert!(result.is_ok(), "Search should succeed for empty results");

    let search_result = result.unwrap();
    assert_eq!(search_result.total_count, 0);
    assert!(search_result.assets.is_empty());
}

/// Test that assets with missing optional fields are handled correctly.
#[tokio::test]
async fn test_openverse_handles_missing_optional_fields() {
    let mock_server = MockServer::start().await;

    let minimal_response = r#"{
        "result_count": 1,
        "page_count": 1,
        "page_size": 20,
        "page": 1,
        "results": [
            {
                "id": "minimal123",
                "title": null,
                "foreign_landing_url": "https://example.com/minimal",
                "url": "https://example.com/minimal.jpg",
                "license": "cc0"
            }
        ]
    }"#;

    Mock::given(method("GET"))
        .and(path("/images/"))
        .respond_with(ResponseTemplate::new(200).set_body_string(minimal_response))
        .mount(&mock_server)
        .await;

    let provider = OpenverseProvider::with_base_url(&mock_server.uri());
    let query = SearchQuery::new("minimal").with_count(10);
    let result = provider.search(&query).await;

    assert!(result.is_ok(), "Search should succeed with minimal fields");

    let search_result = result.unwrap();
    assert_eq!(search_result.assets.len(), 1);

    let asset = &search_result.assets[0];
    assert_eq!(asset.id, "minimal123");
    // Title should default to "Openverse Image" when null
    assert_eq!(asset.title, "Openverse Image");
}

/// Test license parsing for various license types.
#[tokio::test]
async fn test_openverse_license_parsing() {
    let mock_server = MockServer::start().await;

    let license_response = r#"{
        "result_count": 4,
        "page_count": 1,
        "page_size": 20,
        "page": 1,
        "results": [
            {
                "id": "cc0_item",
                "title": "CC0 Item",
                "foreign_landing_url": "https://example.com/cc0",
                "url": "https://example.com/cc0.jpg",
                "license": "cc0"
            },
            {
                "id": "by_item",
                "title": "BY Item",
                "foreign_landing_url": "https://example.com/by",
                "url": "https://example.com/by.jpg",
                "license": "by"
            },
            {
                "id": "by_sa_item",
                "title": "BY-SA Item",
                "foreign_landing_url": "https://example.com/by-sa",
                "url": "https://example.com/by-sa.jpg",
                "license": "by-sa"
            },
            {
                "id": "pdm_item",
                "title": "PDM Item",
                "foreign_landing_url": "https://example.com/pdm",
                "url": "https://example.com/pdm.jpg",
                "license": "pdm"
            }
        ]
    }"#;

    Mock::given(method("GET"))
        .and(path("/images/"))
        .respond_with(ResponseTemplate::new(200).set_body_string(license_response))
        .mount(&mock_server)
        .await;

    let provider = OpenverseProvider::with_base_url(&mock_server.uri());
    let query = SearchQuery::new("licenses").with_count(10);
    let result = provider.search(&query).await;

    assert!(result.is_ok(), "Search should succeed");

    let search_result = result.unwrap();
    assert_eq!(search_result.assets.len(), 4);

    assert!(matches!(search_result.assets[0].license, License::Cc0));
    assert!(matches!(search_result.assets[1].license, License::CcBy));
    assert!(matches!(search_result.assets[2].license, License::CcBySa));
    assert!(matches!(search_result.assets[3].license, License::PublicDomain));
}
