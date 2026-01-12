//! # Server Integration Tests
//!
//! Integration tests for dx-www-server endpoints.
//! These tests verify the server's HTTP behavior including:
//! - Health check endpoint (Requirement 7.1)
//! - Binary streaming (Requirement 7.2)
//! - SSR bot detection (Requirement 7.3)
//! - Delta patch serving (Requirement 7.4)
//! - Error handling (Requirement 7.5)

use axum_test::TestServer;
use dx_www_server::{ServerState, build_router};

/// Create a test server with default state
fn create_test_server() -> TestServer {
    let state = ServerState::new();
    let router = build_router(state);
    TestServer::new(router).expect("Failed to create test server")
}

/// Create a test server with pre-populated state
fn create_test_server_with_artifacts() -> TestServer {
    let state = ServerState::new();
    
    // Add mock binary artifacts
    state.binary_cache.insert("layout.bin".to_string(), vec![0x44, 0x58, 0x42, 0x31]); // "DXB1" magic
    state.binary_cache.insert("app.wasm".to_string(), vec![0x00, 0x61, 0x73, 0x6d]); // WASM magic
    
    // Add version hashes
    state.current_version.insert("layout.bin".to_string(), "abc123".to_string());
    state.current_version.insert("app.wasm".to_string(), "def456".to_string());
    
    // Add a mock template for SSR
    let template = dx_www_packet::Template {
        id: 0,
        html: "<div>Hello World</div>".to_string(),
        slots: vec![],
        hash: "template_hash_0".to_string(),
    };
    state.template_cache.insert(0, template);
    
    let router = build_router(state);
    TestServer::new(router).expect("Failed to create test server")
}

mod health_check {
    use super::*;

    /// Test 9.1: Health check endpoint returns 200 OK
    /// Validates: Requirements 7.1
    #[tokio::test]
    async fn health_check_returns_200() {
        let server = create_test_server();
        
        let response = server.get("/health").await;
        
        response.assert_status_ok();
        response.assert_text("dx-server is healthy");
    }
}

mod binary_streaming {
    use super::*;

    /// Test 9.2: Binary streaming endpoint returns correct content-type
    /// Validates: Requirements 7.2
    #[tokio::test]
    async fn binary_stream_returns_octet_stream() {
        let server = create_test_server_with_artifacts();
        
        let response = server.get("/stream/app").await;
        
        response.assert_status_ok();
        
        // Check content-type header
        let content_type = response.headers().get("content-type")
            .expect("Content-Type header should be present")
            .to_str()
            .expect("Content-Type should be valid string");
        assert_eq!(content_type, "application/octet-stream");
    }

    /// Test: Binary streaming includes version headers
    #[tokio::test]
    async fn binary_stream_includes_version_headers() {
        let server = create_test_server_with_artifacts();
        
        let response = server.get("/stream/app").await;
        
        response.assert_status_ok();
        
        // Check for dx-specific headers
        assert!(response.headers().contains_key("x-dx-version"));
        assert!(response.headers().contains_key("x-dx-stream"));
    }

    /// Test: Binary streaming returns ETag for caching
    #[tokio::test]
    async fn binary_stream_returns_etag() {
        let server = create_test_server_with_artifacts();
        
        let response = server.get("/stream/app").await;
        
        response.assert_status_ok();
        
        // Check for ETag header
        assert!(response.headers().contains_key("etag"), "ETag header should be present");
    }
}

mod ssr_bot_detection {
    use super::*;

    /// Test 9.3: Bot user-agent receives SSR HTML
    /// Validates: Requirements 7.3
    #[tokio::test]
    async fn bot_receives_ssr_html() {
        let server = create_test_server_with_artifacts();
        
        // Use Googlebot user-agent
        let response = server
            .get("/")
            .add_header("User-Agent".parse().unwrap(), "Googlebot/2.1".parse().unwrap())
            .await;
        
        response.assert_status_ok();
        
        // Check content-type is HTML
        let content_type = response.headers().get("content-type")
            .expect("Content-Type header should be present")
            .to_str()
            .expect("Content-Type should be valid string");
        assert!(content_type.contains("text/html"), "Bot should receive HTML content");
        
        // Check that response contains rendered content
        let body = response.text();
        assert!(body.contains("Hello World") || body.contains("html"), 
            "Bot should receive rendered HTML content");
    }

    /// Test: Human user-agent receives SPA shell when index.html is configured
    #[tokio::test]
    async fn human_receives_spa_shell() {
        // Create a temporary directory with an index.html file
        let temp_dir = std::env::temp_dir().join(format!("dx-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&temp_dir).expect("Failed to create temp dir");
        let index_path = temp_dir.join("index.html");
        std::fs::write(&index_path, "<!DOCTYPE html><html><body>SPA Shell</body></html>")
            .expect("Failed to write index.html");
        
        // Create server with project directory configured
        let state = ServerState::new();
        state.set_project_dir(temp_dir.clone());
        let router = build_router(state);
        let server = TestServer::new(router).expect("Failed to create test server");
        
        // Use Chrome user-agent
        let response = server
            .get("/")
            .add_header("User-Agent".parse().unwrap(), 
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120.0.0.0".parse().unwrap())
            .await;
        
        response.assert_status_ok();
        
        // Check content-type is HTML
        let content_type = response.headers().get("content-type")
            .expect("Content-Type header should be present")
            .to_str()
            .expect("Content-Type should be valid string");
        assert!(content_type.contains("text/html"), "Human should receive HTML content");
        
        // Verify the SPA shell content is returned
        let body = response.text();
        assert!(body.contains("SPA Shell"), "Should receive the SPA shell content");
        
        // Cleanup
        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}

mod delta_patching {
    use super::*;

    /// Test 9.4: Delta patch serving with If-None-Match header
    /// Validates: Requirements 7.4
    #[tokio::test]
    async fn delta_patch_with_current_version_returns_304() {
        let server = create_test_server_with_artifacts();
        
        // Request with current version hash
        let response = server
            .get("/stream/app")
            .add_header("If-None-Match".parse().unwrap(), "\"def456\"".parse().unwrap())
            .await;
        
        // Should return 304 Not Modified
        response.assert_status(axum::http::StatusCode::NOT_MODIFIED);
    }

    /// Test: Request without If-None-Match returns full stream
    #[tokio::test]
    async fn no_etag_returns_full_stream() {
        let server = create_test_server_with_artifacts();
        
        let response = server.get("/stream/app").await;
        
        response.assert_status_ok();
        
        // Should not have patch header
        let is_patch = response.headers().get("x-dx-patch")
            .map(|v| v.to_str().unwrap_or("false") == "true")
            .unwrap_or(false);
        assert!(!is_patch, "Should return full stream, not patch");
    }
}

mod error_handling {
    use super::*;

    /// Test 9.5: Non-existent resource returns 404
    /// Validates: Requirements 7.5
    #[tokio::test]
    async fn nonexistent_route_returns_404() {
        let server = create_test_server();
        
        let response = server.get("/nonexistent/path").await;
        
        response.assert_status(axum::http::StatusCode::NOT_FOUND);
    }

    /// Test: Favicon endpoint returns valid response
    #[tokio::test]
    async fn favicon_returns_svg() {
        let server = create_test_server();
        
        let response = server.get("/favicon.ico").await;
        
        response.assert_status_ok();
        
        let content_type = response.headers().get("content-type")
            .expect("Content-Type header should be present")
            .to_str()
            .expect("Content-Type should be valid string");
        assert_eq!(content_type, "image/svg+xml");
    }
}
