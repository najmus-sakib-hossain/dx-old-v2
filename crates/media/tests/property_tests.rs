//! Property-based tests for dx-media.
//!
//! These tests verify universal correctness properties across randomly generated inputs.

use dx_media::error::DxError;
use dx_media::types::{MediaAsset, MediaAssetBuilder, MediaType, License};
use proptest::prelude::*;

// ═══════════════════════════════════════════════════════════════════════════════
// ARBITRARY GENERATORS
// ═══════════════════════════════════════════════════════════════════════════════

/// Generate an arbitrary MediaType.
fn arb_media_type() -> impl Strategy<Value = MediaType> {
    prop_oneof![
        Just(MediaType::Image),
        Just(MediaType::Video),
        Just(MediaType::Audio),
        Just(MediaType::Gif),
        Just(MediaType::Vector),
        Just(MediaType::Document),
        Just(MediaType::Data),
        Just(MediaType::Model3D),
        Just(MediaType::Code),
        Just(MediaType::Text),
    ]
}

/// Generate an arbitrary License.
fn arb_license() -> impl Strategy<Value = License> {
    prop_oneof![
        Just(License::Cc0),
        Just(License::CcBy),
        Just(License::CcBySa),
        Just(License::CcByNc),
        Just(License::PublicDomain),
        Just(License::Unsplash),
        Just(License::Pexels),
        Just(License::Pixabay),
        "[a-zA-Z0-9 ]{1,20}".prop_map(License::Custom),
        "[a-zA-Z0-9 ]{1,20}".prop_map(License::Other),
    ]
}

/// Generate a non-empty string suitable for IDs and titles.
fn arb_non_empty_string() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_-]{1,50}"
}

/// Generate a valid URL string.
fn arb_url() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_-]{1,30}".prop_map(|path| format!("https://example.com/{path}"))
}

/// Generate a complete MediaAssetBuilder with all required fields set.
fn arb_complete_builder() -> impl Strategy<Value = MediaAssetBuilder> {
    (
        arb_non_empty_string(),  // id
        arb_non_empty_string(),  // provider
        arb_media_type(),        // media_type
        arb_non_empty_string(),  // title
        arb_url(),               // download_url
        arb_url(),               // source_url
        arb_license(),           // license
    )
        .prop_map(|(id, provider, media_type, title, download_url, source_url, license)| {
            MediaAsset::builder()
                .id(id)
                .provider(provider)
                .media_type(media_type)
                .title(title)
                .download_url(download_url)
                .source_url(source_url)
                .license(license)
        })
}

// ═══════════════════════════════════════════════════════════════════════════════
// PROPERTY 1: Builder Validation Returns Errors for Missing Fields
// ═══════════════════════════════════════════════════════════════════════════════

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: dx-media-production-ready, Property 1: Builder Validation Returns Errors for Missing Fields
    /// 
    /// *For any* MediaAssetBuilder with one or more required fields unset, calling `build()` 
    /// SHALL return `Err(DxError::BuilderValidation)` with the name of the first missing field.
    /// 
    /// **Validates: Requirements 1.1**
    #[test]
    fn prop_builder_with_all_fields_succeeds(builder in arb_complete_builder()) {
        let result = builder.build();
        prop_assert!(result.is_ok(), "Builder with all required fields should succeed");
    }

    /// Property 1 (missing id): Builder without id returns BuilderValidation error.
    #[test]
    fn prop_builder_missing_id_fails(
        provider in arb_non_empty_string(),
        media_type in arb_media_type(),
        title in arb_non_empty_string(),
        download_url in arb_url(),
        source_url in arb_url(),
    ) {
        let result = MediaAsset::builder()
            .provider(provider)
            .media_type(media_type)
            .title(title)
            .download_url(download_url)
            .source_url(source_url)
            .build();
        
        match result {
            Err(DxError::BuilderValidation { field }) => {
                prop_assert_eq!(field, "id", "Missing id should report 'id' field");
            }
            _ => prop_assert!(false, "Expected BuilderValidation error for missing id"),
        }
    }

    /// Property 1 (missing provider): Builder without provider returns BuilderValidation error.
    #[test]
    fn prop_builder_missing_provider_fails(
        id in arb_non_empty_string(),
        media_type in arb_media_type(),
        title in arb_non_empty_string(),
        download_url in arb_url(),
        source_url in arb_url(),
    ) {
        let result = MediaAsset::builder()
            .id(id)
            .media_type(media_type)
            .title(title)
            .download_url(download_url)
            .source_url(source_url)
            .build();
        
        match result {
            Err(DxError::BuilderValidation { field }) => {
                prop_assert_eq!(field, "provider", "Missing provider should report 'provider' field");
            }
            _ => prop_assert!(false, "Expected BuilderValidation error for missing provider"),
        }
    }

    /// Property 1 (missing media_type): Builder without media_type returns BuilderValidation error.
    #[test]
    fn prop_builder_missing_media_type_fails(
        id in arb_non_empty_string(),
        provider in arb_non_empty_string(),
        title in arb_non_empty_string(),
        download_url in arb_url(),
        source_url in arb_url(),
    ) {
        let result = MediaAsset::builder()
            .id(id)
            .provider(provider)
            .title(title)
            .download_url(download_url)
            .source_url(source_url)
            .build();
        
        match result {
            Err(DxError::BuilderValidation { field }) => {
                prop_assert_eq!(field, "media_type", "Missing media_type should report 'media_type' field");
            }
            _ => prop_assert!(false, "Expected BuilderValidation error for missing media_type"),
        }
    }

    /// Property 1 (missing title): Builder without title returns BuilderValidation error.
    #[test]
    fn prop_builder_missing_title_fails(
        id in arb_non_empty_string(),
        provider in arb_non_empty_string(),
        media_type in arb_media_type(),
        download_url in arb_url(),
        source_url in arb_url(),
    ) {
        let result = MediaAsset::builder()
            .id(id)
            .provider(provider)
            .media_type(media_type)
            .download_url(download_url)
            .source_url(source_url)
            .build();
        
        match result {
            Err(DxError::BuilderValidation { field }) => {
                prop_assert_eq!(field, "title", "Missing title should report 'title' field");
            }
            _ => prop_assert!(false, "Expected BuilderValidation error for missing title"),
        }
    }

    /// Property 1 (missing download_url): Builder without download_url returns BuilderValidation error.
    #[test]
    fn prop_builder_missing_download_url_fails(
        id in arb_non_empty_string(),
        provider in arb_non_empty_string(),
        media_type in arb_media_type(),
        title in arb_non_empty_string(),
        source_url in arb_url(),
    ) {
        let result = MediaAsset::builder()
            .id(id)
            .provider(provider)
            .media_type(media_type)
            .title(title)
            .source_url(source_url)
            .build();
        
        match result {
            Err(DxError::BuilderValidation { field }) => {
                prop_assert_eq!(field, "download_url", "Missing download_url should report 'download_url' field");
            }
            _ => prop_assert!(false, "Expected BuilderValidation error for missing download_url"),
        }
    }

    /// Property 1 (missing source_url): Builder without source_url returns BuilderValidation error.
    #[test]
    fn prop_builder_missing_source_url_fails(
        id in arb_non_empty_string(),
        provider in arb_non_empty_string(),
        media_type in arb_media_type(),
        title in arb_non_empty_string(),
        download_url in arb_url(),
    ) {
        let result = MediaAsset::builder()
            .id(id)
            .provider(provider)
            .media_type(media_type)
            .title(title)
            .download_url(download_url)
            .build();
        
        match result {
            Err(DxError::BuilderValidation { field }) => {
                prop_assert_eq!(field, "source_url", "Missing source_url should report 'source_url' field");
            }
            _ => prop_assert!(false, "Expected BuilderValidation error for missing source_url"),
        }
    }

    /// Property 1 (empty builder): Completely empty builder returns BuilderValidation error.
    #[test]
    fn prop_empty_builder_fails(_seed in 0u32..100u32) {
        let result = MediaAsset::builder().build();
        
        match result {
            Err(DxError::BuilderValidation { field }) => {
                // First missing field should be "id" since that's checked first
                prop_assert_eq!(field, "id", "Empty builder should report 'id' as first missing field");
            }
            _ => prop_assert!(false, "Expected BuilderValidation error for empty builder"),
        }
    }
}
