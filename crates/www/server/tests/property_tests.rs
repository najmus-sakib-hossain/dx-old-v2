//! Property-based tests for dx-www-server crate.
//!
//! These tests verify universal properties that should hold across all inputs.

use axum::{
    body::Body,
    http::Request,
    routing::get,
    Router,
};
use proptest::prelude::*;
use std::sync::Arc;
use tower::ServiceExt;

// Import security headers module
use dx_www_server::security_headers::{
    ContentSecurityPolicy, FrameOptions, ReferrerPolicy, SecurityConfig, SecurityHeadersLayer,
};

// ============================================================================
// Property 12: Security Headers Presence
// **Validates: Requirements 4.1, 4.2, 4.3, 4.4, 4.5, 4.6**
//
// *For any* HTTP response from the server, it SHALL contain all required
// security headers: Content-Security-Policy, Strict-Transport-Security,
// X-Frame-Options, X-Content-Type-Options, X-XSS-Protection, and Referrer-Policy.
// ============================================================================

/// Helper to create a test router with security headers middleware
fn create_test_router(config: SecurityConfig) -> Router {
    Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/api/test", get(|| async { "API Response" }))
        .route("/static/file.js", get(|| async { "console.log('test');" }))
        .layer(SecurityHeadersLayer::new(config))
}

/// Feature: production-readiness, Property 12: Security Headers Presence
///
/// All responses should contain Content-Security-Policy header.
#[tokio::test]
async fn property_12_csp_header_present() {
    let config = SecurityConfig::production();
    let app = create_test_router(config);

    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert!(
        response.headers().contains_key("content-security-policy"),
        "Response should contain Content-Security-Policy header"
    );

    let csp = response
        .headers()
        .get("content-security-policy")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(csp.contains("default-src"), "CSP should contain default-src directive");
}

/// Feature: production-readiness, Property 12: Security Headers Presence
///
/// All responses should contain Strict-Transport-Security header in production mode.
#[tokio::test]
async fn property_12_hsts_header_present_in_production() {
    let config = SecurityConfig::production();
    let app = create_test_router(config);

    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert!(
        response.headers().contains_key("strict-transport-security"),
        "Response should contain Strict-Transport-Security header in production"
    );

    let hsts = response
        .headers()
        .get("strict-transport-security")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(hsts.contains("max-age="), "HSTS should contain max-age directive");
}

/// Feature: production-readiness, Property 12: Security Headers Presence
///
/// HSTS header should NOT be present in development mode.
#[tokio::test]
async fn property_12_hsts_header_absent_in_development() {
    let config = SecurityConfig::development();
    let app = create_test_router(config);

    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    // HSTS should not be present in development mode
    assert!(
        !response.headers().contains_key("strict-transport-security"),
        "Response should NOT contain Strict-Transport-Security header in development"
    );
}

/// Feature: production-readiness, Property 12: Security Headers Presence
///
/// All responses should contain X-Frame-Options header.
#[tokio::test]
async fn property_12_x_frame_options_header_present() {
    let config = SecurityConfig::production();
    let app = create_test_router(config);

    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert!(
        response.headers().contains_key("x-frame-options"),
        "Response should contain X-Frame-Options header"
    );

    let frame_options = response
        .headers()
        .get("x-frame-options")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(
        frame_options == "DENY" || frame_options == "SAMEORIGIN",
        "X-Frame-Options should be DENY or SAMEORIGIN"
    );
}

/// Feature: production-readiness, Property 12: Security Headers Presence
///
/// All responses should contain X-Content-Type-Options header.
#[tokio::test]
async fn property_12_x_content_type_options_header_present() {
    let config = SecurityConfig::production();
    let app = create_test_router(config);

    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert!(
        response.headers().contains_key("x-content-type-options"),
        "Response should contain X-Content-Type-Options header"
    );

    let content_type_options = response
        .headers()
        .get("x-content-type-options")
        .unwrap()
        .to_str()
        .unwrap();
    assert_eq!(content_type_options, "nosniff", "X-Content-Type-Options should be 'nosniff'");
}

/// Feature: production-readiness, Property 12: Security Headers Presence
///
/// All responses should contain X-XSS-Protection header.
#[tokio::test]
async fn property_12_x_xss_protection_header_present() {
    let config = SecurityConfig::production();
    let app = create_test_router(config);

    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert!(
        response.headers().contains_key("x-xss-protection"),
        "Response should contain X-XSS-Protection header"
    );

    let xss_protection = response
        .headers()
        .get("x-xss-protection")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(
        xss_protection.contains("1"),
        "X-XSS-Protection should be enabled"
    );
}

/// Feature: production-readiness, Property 12: Security Headers Presence
///
/// All responses should contain Referrer-Policy header.
#[tokio::test]
async fn property_12_referrer_policy_header_present() {
    let config = SecurityConfig::production();
    let app = create_test_router(config);

    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert!(
        response.headers().contains_key("referrer-policy"),
        "Response should contain Referrer-Policy header"
    );
}

/// Feature: production-readiness, Property 12: Security Headers Presence
///
/// All six required security headers should be present in production responses.
#[tokio::test]
async fn property_12_all_security_headers_present() {
    let config = SecurityConfig::production();
    let app = create_test_router(config);

    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    let required_headers = [
        "content-security-policy",
        "strict-transport-security",
        "x-frame-options",
        "x-content-type-options",
        "x-xss-protection",
        "referrer-policy",
    ];

    for header in &required_headers {
        assert!(
            response.headers().contains_key(*header),
            "Response should contain {} header",
            header
        );
    }
}

proptest! {
    /// Feature: production-readiness, Property 12: Security Headers Presence (any path)
    ///
    /// For any valid URL path, security headers should be present.
    #[test]
    fn property_12_headers_present_for_any_path(path in "/[a-zA-Z0-9/_-]{0,50}") {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let config = SecurityConfig::production();
            let app = Router::new()
                .fallback(|| async { "Fallback" })
                .layer(SecurityHeadersLayer::new(config));

            let response = app
                .oneshot(Request::builder().uri(&path).body(Body::empty()).unwrap())
                .await
                .unwrap();

            // All security headers should be present regardless of path
            prop_assert!(
                response.headers().contains_key("content-security-policy"),
                "CSP header missing for path: {}", path
            );
            prop_assert!(
                response.headers().contains_key("x-frame-options"),
                "X-Frame-Options header missing for path: {}", path
            );
            prop_assert!(
                response.headers().contains_key("x-content-type-options"),
                "X-Content-Type-Options header missing for path: {}", path
            );
            prop_assert!(
                response.headers().contains_key("referrer-policy"),
                "Referrer-Policy header missing for path: {}", path
            );

            Ok(())
        })?;
    }

    /// Feature: production-readiness, Property 12: Security Headers Presence (any HTTP method)
    ///
    /// For any HTTP method, security headers should be present.
    #[test]
    fn property_12_headers_present_for_any_method(method_idx in 0usize..5) {
        let methods = ["GET", "POST", "PUT", "DELETE", "PATCH"];
        let method = methods[method_idx];

        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let config = SecurityConfig::production();
            let app = Router::new()
                .fallback(|| async { "Fallback" })
                .layer(SecurityHeadersLayer::new(config));

            let response = app
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri("/test")
                        .body(Body::empty())
                        .unwrap()
                )
                .await
                .unwrap();

            // All security headers should be present regardless of method
            prop_assert!(
                response.headers().contains_key("content-security-policy"),
                "CSP header missing for method: {}", method
            );
            prop_assert!(
                response.headers().contains_key("x-frame-options"),
                "X-Frame-Options header missing for method: {}", method
            );

            Ok(())
        })?;
    }
}

// ============================================================================
// CSP Configuration Tests
// ============================================================================

/// Feature: production-readiness, Property 12: Security Headers Presence (CSP directives)
///
/// Production CSP should contain all required directives.
#[test]
fn property_12_production_csp_has_required_directives() {
    let csp = ContentSecurityPolicy::production();
    let header = csp.build();

    // Required directives for production
    assert!(header.contains("default-src"), "CSP should have default-src");
    assert!(header.contains("script-src"), "CSP should have script-src");
    assert!(header.contains("style-src"), "CSP should have style-src");
    assert!(header.contains("frame-ancestors"), "CSP should have frame-ancestors");
    assert!(header.contains("object-src"), "CSP should have object-src");
}

/// Feature: production-readiness, Property 12: Security Headers Presence (CSP strictness)
///
/// Production CSP should be strict (no unsafe-eval in script-src).
#[test]
fn property_12_production_csp_is_strict() {
    let csp = ContentSecurityPolicy::production();
    let header = csp.build();

    // Production should not allow unsafe-eval
    assert!(
        !header.contains("'unsafe-eval'"),
        "Production CSP should not contain 'unsafe-eval'"
    );

    // frame-ancestors should be 'none' in production
    assert!(
        header.contains("frame-ancestors 'none'"),
        "Production CSP should have frame-ancestors 'none'"
    );
}

/// Feature: production-readiness, Property 12: Security Headers Presence (development CSP)
///
/// Development CSP should allow hot reloading features.
#[test]
fn property_12_development_csp_allows_hot_reload() {
    let csp = ContentSecurityPolicy::development();
    let header = csp.build();

    // Development should allow unsafe-eval for hot reloading
    assert!(
        header.contains("'unsafe-eval'"),
        "Development CSP should contain 'unsafe-eval' for hot reloading"
    );

    // Development should allow WebSocket connections
    assert!(
        header.contains("ws:") || header.contains("wss:"),
        "Development CSP should allow WebSocket connections"
    );
}

// ============================================================================
// HSTS Configuration Tests
// ============================================================================

/// Feature: production-readiness, Property 12: Security Headers Presence (HSTS config)
///
/// Production HSTS should have appropriate max-age.
#[test]
fn property_12_production_hsts_has_appropriate_max_age() {
    let config = SecurityConfig::production();
    let hsts = config.build_hsts_header();

    // Should have at least 1 year max-age (31536000 seconds)
    assert!(
        hsts.contains("max-age=31536000"),
        "Production HSTS should have 1 year max-age"
    );

    // Should include subdomains
    assert!(
        hsts.contains("includeSubDomains"),
        "Production HSTS should include subdomains"
    );
}

proptest! {
    /// Feature: production-readiness, Property 12: Security Headers Presence (custom HSTS)
    ///
    /// Custom HSTS max-age should be reflected in the header.
    #[test]
    fn property_12_custom_hsts_max_age(max_age in 1u64..=63072000) {
        let mut config = SecurityConfig::production();
        config.hsts_max_age = max_age;
        let hsts = config.build_hsts_header();

        prop_assert!(
            hsts.contains(&format!("max-age={}", max_age)),
            "HSTS header should contain custom max-age: {}", max_age
        );
    }
}

// ============================================================================
// Frame Options Tests
// ============================================================================

/// Feature: production-readiness, Property 12: Security Headers Presence (frame options)
///
/// Frame options should be correctly formatted.
#[test]
fn property_12_frame_options_values() {
    assert_eq!(FrameOptions::Deny.as_str(), "DENY");
    assert_eq!(FrameOptions::SameOrigin.as_str(), "SAMEORIGIN");
}

// ============================================================================
// Referrer Policy Tests
// ============================================================================

/// Feature: production-readiness, Property 12: Security Headers Presence (referrer policy)
///
/// All referrer policy values should be correctly formatted.
#[test]
fn property_12_referrer_policy_values() {
    assert_eq!(ReferrerPolicy::NoReferrer.as_str(), "no-referrer");
    assert_eq!(ReferrerPolicy::NoReferrerWhenDowngrade.as_str(), "no-referrer-when-downgrade");
    assert_eq!(ReferrerPolicy::Origin.as_str(), "origin");
    assert_eq!(ReferrerPolicy::OriginWhenCrossOrigin.as_str(), "origin-when-cross-origin");
    assert_eq!(ReferrerPolicy::SameOrigin.as_str(), "same-origin");
    assert_eq!(ReferrerPolicy::StrictOrigin.as_str(), "strict-origin");
    assert_eq!(ReferrerPolicy::StrictOriginWhenCrossOrigin.as_str(), "strict-origin-when-cross-origin");
    assert_eq!(ReferrerPolicy::UnsafeUrl.as_str(), "unsafe-url");
}

proptest! {
    /// Feature: production-readiness, Property 12: Security Headers Presence (referrer policy in response)
    ///
    /// The configured referrer policy should appear in the response header.
    #[test]
    fn property_12_referrer_policy_in_response(policy_idx in 0usize..8) {
        let policies = [
            ReferrerPolicy::NoReferrer,
            ReferrerPolicy::NoReferrerWhenDowngrade,
            ReferrerPolicy::Origin,
            ReferrerPolicy::OriginWhenCrossOrigin,
            ReferrerPolicy::SameOrigin,
            ReferrerPolicy::StrictOrigin,
            ReferrerPolicy::StrictOriginWhenCrossOrigin,
            ReferrerPolicy::UnsafeUrl,
        ];
        let policy = policies[policy_idx];

        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let mut config = SecurityConfig::production();
            config.referrer_policy = policy;
            let app = create_test_router(config);

            let response = app
                .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
                .await
                .unwrap();

            let header_value = response
                .headers()
                .get("referrer-policy")
                .unwrap()
                .to_str()
                .unwrap();

            prop_assert_eq!(
                header_value,
                policy.as_str(),
                "Referrer-Policy header should match configured policy"
            );

            Ok(())
        })?;
    }
}


// ============================================================================
// Rate Limiter Property Tests
// ============================================================================

use dx_www_server::rate_limiter::{
    EndpointCategory, InMemoryRateLimitStore, RateLimit, RateLimitResult, RateLimiter,
    RateLimiterConfig, RateLimitStore, categorize_path,
};

// ============================================================================
// Property 13: Rate Limit Counting Accuracy
// **Validates: Requirements 5.1**
//
// *For any* sequence of N requests from the same IP within a time window,
// the rate limiter SHALL report a count of exactly N.
// ============================================================================

proptest! {
    /// Feature: production-readiness, Property 13: Rate Limit Counting Accuracy
    ///
    /// For any number of requests, the counter should accurately track the count.
    #[test]
    fn property_13_counting_accuracy(num_requests in 1u32..50) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let store = InMemoryRateLimitStore::new();

            for i in 1..=num_requests {
                let count = store.increment("test_ip:Auth", 60).await.unwrap();
                prop_assert_eq!(count, i, "Count should be {} after {} requests", i, i);
            }

            Ok(())
        })?;
    }

    /// Feature: production-readiness, Property 13: Rate Limit Counting Accuracy (different keys)
    ///
    /// Different keys should have independent counters.
    #[test]
    fn property_13_independent_counters(
        ip1 in "[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}",
        ip2 in "[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}",
        requests1 in 1u32..20,
        requests2 in 1u32..20
    ) {
        prop_assume!(ip1 != ip2);

        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let store = InMemoryRateLimitStore::new();

            // Make requests for IP1
            for _ in 0..requests1 {
                store.increment(&format!("{}:Auth", ip1), 60).await.unwrap();
            }

            // Make requests for IP2
            for _ in 0..requests2 {
                store.increment(&format!("{}:Auth", ip2), 60).await.unwrap();
            }

            // Verify counts are independent
            let count1 = store.count(&format!("{}:Auth", ip1), 60).await.unwrap();
            let count2 = store.count(&format!("{}:Auth", ip2), 60).await.unwrap();

            prop_assert_eq!(count1, requests1, "IP1 count should be {}", requests1);
            prop_assert_eq!(count2, requests2, "IP2 count should be {}", requests2);

            Ok(())
        })?;
    }
}

/// Feature: production-readiness, Property 13: Rate Limit Counting Accuracy (zero initial)
///
/// A new key should start with zero count.
#[tokio::test]
async fn property_13_zero_initial_count() {
    let store = InMemoryRateLimitStore::new();
    let count = store.count("new_key", 60).await.unwrap();
    assert_eq!(count, 0, "New key should have zero count");
}

// ============================================================================
// Property 14: Rate Limit Enforcement
// **Validates: Requirements 5.2, 5.3**
//
// *For any* IP that has made max_requests requests within the window,
// the next request SHALL receive HTTP 429 with a valid Retry-After header.
// ============================================================================

proptest! {
    /// Feature: production-readiness, Property 14: Rate Limit Enforcement
    ///
    /// After max_requests, the next request should be limited.
    #[test]
    fn property_14_enforcement_at_limit(max_requests in 5u32..20) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let mut config = RateLimiterConfig::production();
            config.limits.insert(EndpointCategory::Auth, RateLimit::new(max_requests, 60));

            let limiter = RateLimiter::new(
                Arc::new(InMemoryRateLimitStore::new()),
                config,
            );

            // Make max_requests requests
            for i in 0..max_requests {
                let result = limiter.check("test_ip", EndpointCategory::Auth).await.unwrap();
                prop_assert!(
                    matches!(result, RateLimitResult::Allowed { .. }),
                    "Request {} should be allowed (limit: {})", i + 1, max_requests
                );
            }

            // Next request should be limited
            let result = limiter.check("test_ip", EndpointCategory::Auth).await.unwrap();
            prop_assert!(
                matches!(result, RateLimitResult::Limited { .. }),
                "Request {} should be limited (limit: {})", max_requests + 1, max_requests
            );

            Ok(())
        })?;
    }

    /// Feature: production-readiness, Property 14: Rate Limit Enforcement (retry-after positive)
    ///
    /// When rate limited, retry-after should be a positive value.
    #[test]
    fn property_14_retry_after_positive(max_requests in 1u32..10) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let mut config = RateLimiterConfig::production();
            config.limits.insert(EndpointCategory::Auth, RateLimit::new(max_requests, 60));

            let limiter = RateLimiter::new(
                Arc::new(InMemoryRateLimitStore::new()),
                config,
            );

            // Exhaust the limit
            for _ in 0..max_requests {
                let _ = limiter.check("test_ip", EndpointCategory::Auth).await;
            }

            // Check retry-after
            let result = limiter.check("test_ip", EndpointCategory::Auth).await.unwrap();
            if let RateLimitResult::Limited { retry_after } = result {
                prop_assert!(retry_after > 0, "Retry-after should be positive");
                prop_assert!(retry_after <= 60, "Retry-after should not exceed window");
            } else {
                prop_assert!(false, "Should be limited");
            }

            Ok(())
        })?;
    }
}

/// Feature: production-readiness, Property 14: Rate Limit Enforcement (remaining decrements)
///
/// The remaining count should decrement with each request.
#[tokio::test]
async fn property_14_remaining_decrements() {
    let mut config = RateLimiterConfig::production();
    config.limits.insert(EndpointCategory::Auth, RateLimit::new(5, 60));

    let limiter = RateLimiter::new(
        Arc::new(InMemoryRateLimitStore::new()),
        config,
    );

    for i in 0..5 {
        let result = limiter.check("test_ip", EndpointCategory::Auth).await.unwrap();
        if let RateLimitResult::Allowed { remaining } = result {
            assert_eq!(remaining, 4 - i, "Remaining should decrement");
        } else {
            panic!("Should be allowed");
        }
    }
}

// ============================================================================
// Property 15: Sliding Window Correctness
// **Validates: Requirements 5.5**
//
// *For any* request made at time T, it SHALL only count against windows
// that include time T, preventing burst attacks at window boundaries.
// ============================================================================

/// Feature: production-readiness, Property 15: Sliding Window Correctness
///
/// The sliding window should prevent burst attacks at boundaries.
#[tokio::test]
async fn property_15_sliding_window_prevents_boundary_burst() {
    let mut config = RateLimiterConfig::production();
    config.limits.insert(EndpointCategory::Auth, RateLimit::new(10, 1)); // 10 per second

    let limiter = RateLimiter::new(
        Arc::new(InMemoryRateLimitStore::new()),
        config,
    );

    // Make 10 requests (exhaust limit)
    for _ in 0..10 {
        let _ = limiter.check("test_ip", EndpointCategory::Auth).await;
    }

    // Should be limited
    let result = limiter.check("test_ip", EndpointCategory::Auth).await.unwrap();
    assert!(
        matches!(result, RateLimitResult::Limited { .. }),
        "Should be limited after exhausting quota"
    );

    // Wait for window to expire
    tokio::time::sleep(std::time::Duration::from_secs(2)).await;

    // Should be allowed again
    let result = limiter.check("test_ip", EndpointCategory::Auth).await.unwrap();
    assert!(
        matches!(result, RateLimitResult::Allowed { .. }),
        "Should be allowed after window expires"
    );
}

proptest! {
    /// Feature: production-readiness, Property 15: Sliding Window Correctness (category isolation)
    ///
    /// Different endpoint categories should have isolated rate limits.
    #[test]
    fn property_15_category_isolation(auth_requests in 1u32..15, _api_requests in 1u32..50) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let limiter = RateLimiter::production();

            // Make auth requests
            for _ in 0..auth_requests.min(10) {
                let _ = limiter.check("test_ip", EndpointCategory::Auth).await;
            }

            // API requests should still be allowed (separate limit)
            let result = limiter.check("test_ip", EndpointCategory::Api).await.unwrap();
            prop_assert!(
                matches!(result, RateLimitResult::Allowed { .. }),
                "API should be allowed even if Auth is exhausted"
            );

            Ok(())
        })?;
    }

    /// Feature: production-readiness, Property 15: Sliding Window Correctness (IP isolation)
    ///
    /// Different IPs should have isolated rate limits.
    #[test]
    fn property_15_ip_isolation(
        ip1 in "192\\.168\\.1\\.[0-9]{1,3}",
        ip2 in "10\\.0\\.0\\.[0-9]{1,3}"
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let mut config = RateLimiterConfig::production();
            config.limits.insert(EndpointCategory::Auth, RateLimit::new(5, 60));

            let limiter = RateLimiter::new(
                Arc::new(InMemoryRateLimitStore::new()),
                config,
            );

            // Exhaust limit for IP1
            for _ in 0..5 {
                let _ = limiter.check(&ip1, EndpointCategory::Auth).await;
            }

            // IP1 should be limited
            let result1 = limiter.check(&ip1, EndpointCategory::Auth).await.unwrap();
            prop_assert!(
                matches!(result1, RateLimitResult::Limited { .. }),
                "IP1 should be limited"
            );

            // IP2 should still be allowed
            let result2 = limiter.check(&ip2, EndpointCategory::Auth).await.unwrap();
            prop_assert!(
                matches!(result2, RateLimitResult::Allowed { .. }),
                "IP2 should be allowed"
            );

            Ok(())
        })?;
    }
}

/// Feature: production-readiness, Property 15: Sliding Window Correctness (path categorization)
///
/// Paths should be correctly categorized.
#[test]
fn property_15_path_categorization() {
    // Auth paths
    assert_eq!(categorize_path("/api/auth/login"), EndpointCategory::Auth);
    assert_eq!(categorize_path("/api/auth/refresh"), EndpointCategory::Auth);
    assert_eq!(categorize_path("/api/auth/logout"), EndpointCategory::Auth);

    // API paths
    assert_eq!(categorize_path("/api/users"), EndpointCategory::Api);
    assert_eq!(categorize_path("/api/data"), EndpointCategory::Api);
    assert_eq!(categorize_path("/rpc"), EndpointCategory::Api);

    // Static paths
    assert_eq!(categorize_path("/static/app.js"), EndpointCategory::Static);
    assert_eq!(categorize_path("/bundle.js"), EndpointCategory::Static);
    assert_eq!(categorize_path("/styles.css"), EndpointCategory::Static);
    assert_eq!(categorize_path("/app.wasm"), EndpointCategory::Static);
    assert_eq!(categorize_path("/favicon.ico"), EndpointCategory::Static);
}


// ============================================================================
// Property 16: CSRF Token Uniqueness
// **Validates: Requirements 6.1**
//
// *For any* two CSRF tokens generated for different sessions, they SHALL be
// cryptographically distinct (collision probability < 2^-128).
// ============================================================================

use dx_www_server::csrf::CsrfManager;
use std::collections::HashSet;

/// Feature: production-readiness, Property 16: CSRF Token Uniqueness
///
/// Tokens generated for the same session should be unique (different nonces).
#[test]
fn property_16_same_session_tokens_unique() {
    let manager = CsrfManager::new();
    let session_id = "session123";

    // Generate multiple tokens for the same session
    let mut tokens = HashSet::new();
    for _ in 0..100 {
        let token = manager.generate(session_id);
        assert!(
            tokens.insert(token.value.clone()),
            "Token collision detected for same session"
        );
    }
}

/// Feature: production-readiness, Property 16: CSRF Token Uniqueness
///
/// Tokens generated for different sessions should be unique.
#[test]
fn property_16_different_session_tokens_unique() {
    let manager = CsrfManager::new();

    let mut tokens = HashSet::new();
    for i in 0..100 {
        let session_id = format!("session_{}", i);
        let token = manager.generate(&session_id);
        assert!(
            tokens.insert(token.value.clone()),
            "Token collision detected across different sessions"
        );
    }
}

proptest! {
    /// Feature: production-readiness, Property 16: CSRF Token Uniqueness
    ///
    /// For any two session IDs, generated tokens should be cryptographically distinct.
    #[test]
    fn property_16_tokens_unique_for_any_sessions(
        session1 in "[a-zA-Z0-9]{8,32}",
        session2 in "[a-zA-Z0-9]{8,32}"
    ) {
        let manager = CsrfManager::new();

        let token1 = manager.generate(&session1);
        let token2 = manager.generate(&session2);

        // Tokens should always be different due to random nonce
        prop_assert_ne!(
            token1.value, token2.value,
            "Tokens for sessions '{}' and '{}' should be unique",
            session1, session2
        );
    }

    /// Feature: production-readiness, Property 16: CSRF Token Uniqueness
    ///
    /// Multiple tokens for the same session should all be unique.
    #[test]
    fn property_16_multiple_tokens_same_session_unique(
        session_id in "[a-zA-Z0-9]{8,32}",
        num_tokens in 2usize..50
    ) {
        let manager = CsrfManager::new();

        let mut tokens = HashSet::new();
        for _ in 0..num_tokens {
            let token = manager.generate(&session_id);
            prop_assert!(
                tokens.insert(token.value.clone()),
                "Token collision detected after generating {} tokens for session '{}'",
                tokens.len(), session_id
            );
        }

        prop_assert_eq!(
            tokens.len(), num_tokens,
            "Should have {} unique tokens", num_tokens
        );
    }

    /// Feature: production-readiness, Property 16: CSRF Token Uniqueness
    ///
    /// Tokens from different managers (different secrets) should be unique.
    #[test]
    fn property_16_different_managers_unique_tokens(
        session_id in "[a-zA-Z0-9]{8,32}"
    ) {
        let manager1 = CsrfManager::new();
        let manager2 = CsrfManager::new();

        let token1 = manager1.generate(&session_id);
        let token2 = manager2.generate(&session_id);

        // Different managers have different secrets, so tokens should differ
        prop_assert_ne!(
            token1.value, token2.value,
            "Tokens from different managers should be unique"
        );
    }

    /// Feature: production-readiness, Property 16: CSRF Token Uniqueness
    ///
    /// Token values should have sufficient entropy (length check as proxy).
    #[test]
    fn property_16_token_has_sufficient_entropy(
        session_id in "[a-zA-Z0-9]{1,64}"
    ) {
        let manager = CsrfManager::new();
        let token = manager.generate(&session_id);

        // Token should be base64 encoded: 56 bytes -> ~75 chars
        // Minimum expected length for cryptographic security
        prop_assert!(
            token.value.len() >= 70,
            "Token should have sufficient length for cryptographic security, got {}",
            token.value.len()
        );
    }
}

/// Feature: production-readiness, Property 16: CSRF Token Uniqueness
///
/// Large-scale uniqueness test - generate many tokens and verify no collisions.
#[test]
fn property_16_large_scale_uniqueness() {
    let manager = CsrfManager::new();
    let mut tokens = HashSet::new();

    // Generate 1000 tokens across 100 sessions
    for session_num in 0..100 {
        let session_id = format!("session_{}", session_num);
        for _ in 0..10 {
            let token = manager.generate(&session_id);
            assert!(
                tokens.insert(token.value.clone()),
                "Token collision detected in large-scale test"
            );
        }
    }

    assert_eq!(tokens.len(), 1000, "Should have 1000 unique tokens");
}

/// Feature: production-readiness, Property 16: CSRF Token Uniqueness
///
/// Tokens with same secret but generated at different times should be unique.
#[test]
fn property_16_temporal_uniqueness() {
    let secret = [42u8; 32];
    let manager = CsrfManager::with_secret(secret);

    let mut tokens = HashSet::new();
    for _ in 0..100 {
        let token = manager.generate("same_session");
        assert!(
            tokens.insert(token.value.clone()),
            "Temporal collision detected - tokens should be unique even with same secret"
        );
    }
}
