//! Property-based tests for MCP 2025 compatibility features.
//!
//! Tests for protocol version negotiation, roots, elicitation, resource templates,
//! and other MCP 2025 specification features.

use proptest::prelude::*;

use dcp::compat::{
    ProtocolVersion, VersionNegotiator,
    Root, RootsRegistry,
    ElicitationSchema, PropertySchema, ElicitationAction, ElicitationResponse,
    ResourceTemplate, ResourceTemplateRegistry,
    Annotations, Content, AnnotatedContent,
    SubscriptionTracker,
};

// ============================================================================
// Property 1: Protocol Version Negotiation
// **Validates: Requirements 6.1, 6.2, 6.3, 6.4, 6.5**
// For any initialize request with a protocolVersion field, the server SHALL
// negotiate to the requested version if supported, or fall back to the latest
// supported version.
// ============================================================================

/// Generate arbitrary supported version strings
fn arb_supported_version() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("2024-11-05".to_string()),
        Just("2025-03-26".to_string()),
        Just("2025-06-18".to_string()),
    ]
}

/// Generate arbitrary unsupported version strings
fn arb_unsupported_version() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("2023-01-01".to_string()),
        Just("2099-12-31".to_string()),
        Just("invalid".to_string()),
        Just("".to_string()),
        "[a-z0-9-]{1,20}".prop_filter("not a valid version", |s| {
            ProtocolVersion::from_str(s).is_none()
        }),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: mcp-2025-compatibility, Property 1: Protocol Version Negotiation
    /// For any supported version string, negotiation returns that exact version.
    #[test]
    fn prop_version_negotiation_supported(version in arb_supported_version()) {
        let negotiator = VersionNegotiator::new();
        let negotiated = negotiator.negotiate(&version);
        
        // Should return the exact requested version
        prop_assert_eq!(negotiated.as_str(), version.as_str(),
            "Supported version {} should negotiate to itself", version);
    }

    /// Feature: mcp-2025-compatibility, Property 1: Protocol Version Negotiation (fallback)
    /// For any unsupported version string, negotiation falls back to latest.
    #[test]
    fn prop_version_negotiation_fallback(version in arb_unsupported_version()) {
        let negotiator = VersionNegotiator::new();
        let negotiated = negotiator.negotiate(&version);
        
        // Should fall back to latest
        prop_assert_eq!(negotiated, ProtocolVersion::latest(),
            "Unsupported version {} should fall back to latest", version);
    }

    /// Feature: mcp-2025-compatibility, Property 1: Version round-trip
    /// For any protocol version, parsing its string representation returns the same version.
    #[test]
    fn prop_version_round_trip(_dummy in 0..3i32) {
        for version in ProtocolVersion::all_versions() {
            let version_str = version.as_str();
            let parsed = ProtocolVersion::from_str(version_str);
            
            prop_assert_eq!(parsed, Some(*version),
                "Version {} should round-trip through string", version_str);
        }
    }
}

// ============================================================================
// Property 2: Capability Declaration
// **Validates: Requirements 1.1, 2.1, 7.4**
// For any negotiated protocol version, the server SHALL declare capabilities
// appropriate for that version.
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: mcp-2025-compatibility, Property 2: Capability Declaration
    /// Version-specific features are only available in appropriate versions.
    #[test]
    fn prop_capability_declaration(_dummy in 0..10i32) {
        // V2024_11_05 - no roots, no elicitation
        let v1 = ProtocolVersion::V2024_11_05;
        prop_assert!(!v1.supports_roots(), "V2024_11_05 should not support roots");
        prop_assert!(!v1.supports_elicitation(), "V2024_11_05 should not support elicitation");
        
        // V2025_03_26 - roots, no elicitation
        let v2 = ProtocolVersion::V2025_03_26;
        prop_assert!(v2.supports_roots(), "V2025_03_26 should support roots");
        prop_assert!(!v2.supports_elicitation(), "V2025_03_26 should not support elicitation");
        prop_assert!(v2.supports_progress(), "V2025_03_26 should support progress");
        
        // V2025_06_18 - all features
        let v3 = ProtocolVersion::V2025_06_18;
        prop_assert!(v3.supports_roots(), "V2025_06_18 should support roots");
        prop_assert!(v3.supports_elicitation(), "V2025_06_18 should support elicitation");
        prop_assert!(v3.supports_progress(), "V2025_06_18 should support progress");
        prop_assert!(v3.supports_structured_output(), "V2025_06_18 should support structured output");
    }
}

// ============================================================================
// Property 3: Roots List Round-Trip
// **Validates: Requirements 1.2, 1.4**
// For any set of configured roots, calling roots/list SHALL return all
// configured roots with their uri and optional name fields preserved exactly.
// ============================================================================

/// Generate arbitrary root
fn arb_root() -> impl Strategy<Value = Root> {
    (
        "file:///[a-z/]{1,50}",
        prop::option::of("[A-Za-z ]{1,20}"),
    ).prop_map(|(uri, name)| {
        if let Some(n) = name {
            Root::with_name(uri, n)
        } else {
            Root::new(uri)
        }
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: mcp-2025-compatibility, Property 3: Roots List Round-Trip
    /// All added roots should be retrievable with exact field preservation.
    #[test]
    fn prop_roots_list_round_trip(roots in prop::collection::vec(arb_root(), 0..10)) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = RootsRegistry::new();
            
            // Add all roots
            for root in &roots {
                registry.add_root(root.clone()).await;
            }
            
            // List should return all roots
            let listed = registry.list().await;
            prop_assert_eq!(listed.len(), roots.len(),
                "Listed roots count should match added count");
            
            // Each root should be present with exact fields
            for root in &roots {
                let found = listed.iter().find(|r| r.uri == root.uri);
                prop_assert!(found.is_some(), "Root {} should be in list", root.uri);
                prop_assert_eq!(&found.unwrap().name, &root.name,
                    "Root name should be preserved");
            }
            
            Ok(())
        })?;
    }

    /// Feature: mcp-2025-compatibility, Property 3: Roots removal
    /// Removing a root should remove only that root.
    #[test]
    fn prop_roots_removal(roots in prop::collection::vec(arb_root(), 1..10)) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = RootsRegistry::new();
            
            // Add all roots
            for root in &roots {
                registry.add_root(root.clone()).await;
            }
            
            // Remove first root
            let removed_uri = &roots[0].uri;
            let was_removed = registry.remove_root(removed_uri).await;
            prop_assert!(was_removed, "Remove should return true for existing root");
            
            // List should have one fewer
            let listed = registry.list().await;
            prop_assert_eq!(listed.len(), roots.len() - 1,
                "List should have one fewer root after removal");
            
            // Removed root should not be in list
            let found = listed.iter().find(|r| r.uri == *removed_uri);
            prop_assert!(found.is_none(), "Removed root should not be in list");
            
            Ok(())
        })?;
    }
}


// ============================================================================
// Property 6: Resource Template Registration and Matching
// **Validates: Requirements 3.1, 3.2, 3.3, 3.4, 3.5**
// For any registered resource template with URI pattern containing placeholders,
// the template SHALL appear in resource listings with all metadata.
// ============================================================================

/// Generate arbitrary resource template
fn arb_resource_template() -> impl Strategy<Value = ResourceTemplate> {
    (
        "[a-z]+://\\{[a-z]+\\}",  // Simple URI template
        "[A-Za-z ]{1,20}",        // Name
        prop::option::of("[A-Za-z ]{1,50}"),  // Description
        prop::option::of("(text/plain|application/json|text/html)"),  // MIME type
    ).prop_map(|(uri, name, desc, mime)| {
        let mut template = ResourceTemplate::new(uri, name);
        if let Some(d) = desc {
            template = template.with_description(d);
        }
        if let Some(m) = mime {
            template = template.with_mime_type(m);
        }
        template
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: mcp-2025-compatibility, Property 6: Resource Template Registration
    /// All registered templates should be retrievable with metadata preserved.
    #[test]
    fn prop_resource_template_registration(templates in prop::collection::vec(arb_resource_template(), 0..10)) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = ResourceTemplateRegistry::new();
            
            // Register all templates
            for template in &templates {
                registry.register(template.clone()).await;
            }
            
            // List should return all templates
            let listed = registry.list().await;
            prop_assert_eq!(listed.len(), templates.len(),
                "Listed templates count should match registered count");
            
            // Each template should be present with exact metadata
            for template in &templates {
                let found = listed.iter().find(|t| t.uri_template == template.uri_template);
                prop_assert!(found.is_some(), "Template {} should be in list", template.uri_template);
                let found = found.unwrap();
                prop_assert_eq!(&found.name, &template.name, "Name should be preserved");
                prop_assert_eq!(&found.description, &template.description, "Description should be preserved");
                prop_assert_eq!(&found.mime_type, &template.mime_type, "MIME type should be preserved");
            }
            
            Ok(())
        })?;
    }

    /// Feature: mcp-2025-compatibility, Property 6: Template placeholder extraction
    /// Placeholders should be correctly extracted from templates.
    #[test]
    fn prop_template_placeholder_extraction(
        prefix in "[a-z]+://",
        placeholders in prop::collection::vec("[a-z]{1,10}", 1..5)
    ) {
        // Build template with placeholders
        let uri_template = format!("{}{}", prefix, 
            placeholders.iter().map(|p| format!("{{{}}}", p)).collect::<Vec<_>>().join("/"));
        
        let template = ResourceTemplate::new(&uri_template, "Test");
        let extracted = template.placeholders();
        
        prop_assert_eq!(extracted.len(), placeholders.len(),
            "Should extract correct number of placeholders");
        
        for (i, placeholder) in placeholders.iter().enumerate() {
            prop_assert_eq!(&extracted[i], placeholder,
                "Placeholder {} should match", i);
        }
    }
}

// ============================================================================
// Property 7: Unsubscribe Idempotence
// **Validates: Requirements 4.1, 4.2, 4.3**
// For any resources/unsubscribe request, the server SHALL return success
// regardless of whether the subscription exists.
// ============================================================================

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: mcp-2025-compatibility, Property 7: Unsubscribe Idempotence
    /// Unsubscribing should always succeed, even for non-existent subscriptions.
    #[test]
    fn prop_unsubscribe_idempotence(
        uri in "file:///[a-z]{1,20}",
        subscriber_id in "[a-z0-9-]{1,20}"
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let tracker = SubscriptionTracker::new();
            
            // Unsubscribe from non-existent subscription should succeed
            let result = tracker.unsubscribe(&uri, &subscriber_id).await;
            prop_assert!(result, "Unsubscribe should succeed for non-existent subscription");
            
            // Subscribe then unsubscribe should succeed
            tracker.subscribe(&uri, &subscriber_id).await;
            prop_assert!(tracker.is_subscribed(&uri, &subscriber_id).await,
                "Should be subscribed after subscribe");
            
            let result = tracker.unsubscribe(&uri, &subscriber_id).await;
            prop_assert!(result, "Unsubscribe should succeed for existing subscription");
            prop_assert!(!tracker.is_subscribed(&uri, &subscriber_id).await,
                "Should not be subscribed after unsubscribe");
            
            // Double unsubscribe should still succeed (idempotent)
            let result = tracker.unsubscribe(&uri, &subscriber_id).await;
            prop_assert!(result, "Double unsubscribe should succeed (idempotent)");
            
            Ok(())
        })?;
    }

    /// Feature: mcp-2025-compatibility, Property 7: Unsubscribe isolation
    /// Unsubscribing one subscriber should not affect others.
    #[test]
    fn prop_unsubscribe_isolation(
        uri in "file:///[a-z]{1,20}",
        subscribers in prop::collection::vec("[a-z0-9-]{1,10}", 2..5)
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let tracker = SubscriptionTracker::new();
            
            // Subscribe all
            for sub in &subscribers {
                tracker.subscribe(&uri, sub).await;
            }
            
            // Unsubscribe first
            tracker.unsubscribe(&uri, &subscribers[0]).await;
            
            // Others should still be subscribed
            for sub in &subscribers[1..] {
                prop_assert!(tracker.is_subscribed(&uri, sub).await,
                    "Subscriber {} should still be subscribed", sub);
            }
            
            Ok(())
        })?;
    }
}

// ============================================================================
// Property 8: Annotation Preservation
// **Validates: Requirements 5.1, 5.2, 5.3, 5.4**
// For any content with annotations, the annotations should be preserved.
// ============================================================================

/// Generate arbitrary annotations
fn arb_annotations() -> impl Strategy<Value = Annotations> {
    (
        prop::option::of(prop::collection::vec("[a-z]{1,10}", 0..5)),
        prop::option::of(0.0f64..=1.0f64),
    ).prop_map(|(audience, priority)| {
        let mut ann = Annotations::new();
        if let Some(a) = audience {
            ann = ann.with_audience(a);
        }
        if let Some(p) = priority {
            ann = ann.with_priority(p);
        }
        ann
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: mcp-2025-compatibility, Property 8: Annotation Preservation
    /// Annotations should be preserved through serialization.
    #[test]
    fn prop_annotation_preservation(annotations in arb_annotations()) {
        let content = AnnotatedContent::new(Content::text("test"))
            .with_annotations(annotations.clone());
        
        // Serialize and deserialize
        let json = serde_json::to_string(&content).unwrap();
        let deserialized: AnnotatedContent = serde_json::from_str(&json).unwrap();
        
        prop_assert_eq!(deserialized.annotations, Some(annotations),
            "Annotations should be preserved through serialization");
    }

    /// Feature: mcp-2025-compatibility, Property 8: Priority clamping
    /// Priority values should be clamped to [0.0, 1.0].
    #[test]
    fn prop_priority_clamping(priority in -10.0f64..10.0f64) {
        let ann = Annotations::new().with_priority(priority);
        
        if let Some(p) = ann.priority {
            prop_assert!(p >= 0.0 && p <= 1.0,
                "Priority {} should be clamped to [0.0, 1.0], got {}", priority, p);
        }
    }
}

// ============================================================================
// Additional unit tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_ordering() {
        assert!(ProtocolVersion::V2024_11_05 < ProtocolVersion::V2025_03_26);
        assert!(ProtocolVersion::V2025_03_26 < ProtocolVersion::V2025_06_18);
    }

    #[test]
    fn test_elicitation_schema_serialization() {
        let schema = ElicitationSchema::object()
            .with_property("name", PropertySchema::string())
            .with_property("age", PropertySchema::number().with_minimum(0.0))
            .with_required("name");
        
        let json = serde_json::to_string(&schema).unwrap();
        assert!(json.contains("\"type\":\"object\""));
        assert!(json.contains("\"name\""));
    }

    #[test]
    fn test_elicitation_response_serialization() {
        let accept = ElicitationResponse::accept(serde_json::json!({"name": "test"}));
        let json = serde_json::to_string(&accept).unwrap();
        assert!(json.contains("\"action\":\"accept\""));
        
        let decline = ElicitationResponse::decline();
        let json = serde_json::to_string(&decline).unwrap();
        assert!(json.contains("\"action\":\"decline\""));
    }

    #[test]
    fn test_content_types() {
        let text = Content::text("hello");
        let json = serde_json::to_string(&text).unwrap();
        assert!(json.contains("\"type\":\"text\""));
        
        let image = Content::image("base64data", "image/png");
        let json = serde_json::to_string(&image).unwrap();
        assert!(json.contains("\"type\":\"image\""));
        
        let resource = Content::resource("file:///test.txt");
        let json = serde_json::to_string(&resource).unwrap();
        assert!(json.contains("\"type\":\"resource\""));
    }
}
