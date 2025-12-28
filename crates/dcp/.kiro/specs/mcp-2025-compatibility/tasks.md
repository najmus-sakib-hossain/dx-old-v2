# Implementation Plan: MCP 2025 Compatibility

## Overview

This plan adds support for MCP 2025 specification features (2025-03-26 and 2025-06-18) to DCP. Tasks are ordered to build foundational components first (version negotiation, data types) before feature-specific handlers, ensuring incremental progress with no orphaned code.

## Tasks

- [x] 1. Implement Protocol Version Negotiation
  - [x] 1.1 Create ProtocolVersion enum with version parsing and comparison
    - Implement V2024_11_05, V2025_03_26, V2025_06_18 variants
    - Add from_str, as_str, and feature check methods
    - _Requirements: 6.1, 6.2_

  - [x] 1.2 Write property test for version negotiation
    - **Property 1: Protocol Version Negotiation**
    - **Validates: Requirements 6.1, 6.2, 6.3, 6.4, 6.5**

  - [x] 1.3 Update initialize handler with version negotiation
    - Parse protocolVersion from request
    - Negotiate to supported version or fallback
    - Include negotiated version in response
    - _Requirements: 6.3, 6.5_

  - [x] 1.4 Write property test for capability declaration
    - **Property 2: Capability Declaration**
    - **Validates: Requirements 1.1, 2.1, 7.4**

- [-] 2. Implement Roots Support
  - [x] 2.1 Create Root struct and RootsRegistry
    - Root with uri and optional name fields
    - Registry with add, remove, list methods
    - _Requirements: 1.4_

  - [x] 2.2 Implement roots/list method handler
    - Return configured roots
    - Gate behind version check (2025-03-26+)
    - _Requirements: 1.2, 1.5_

  - [x] 2.3 Write property test for roots list round-trip
    - **Property 3: Roots List Round-Trip**
    - **Validates: Requirements 1.2, 1.4**

  - [x] 2.4 Implement roots change notifications
    - Emit notifications/roots/list_changed on add/remove
    - _Requirements: 1.3_

  - [x] 2.5 Write property test for roots change notification
    - **Property 4: Roots Change Notification**
    - **Validates: Requirements 1.3**

- [ ] 3. Checkpoint - Version Negotiation and Roots
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 4. Implement Elicitation Support
  - [ ] 4.1 Create ElicitationRequest and ElicitationSchema types
    - Support message and requestedSchema fields
    - Schema supports string, number, boolean, enum types
    - _Requirements: 2.3, 2.4_

  - [ ] 4.2 Create ElicitationResponse with three-action model
    - Accept, Decline, Cancel actions
    - Content field for accept responses
    - _Requirements: 2.5, 2.6_

  - [ ] 4.3 Implement ElicitationHandler with schema validation
    - Validate responses against provided schema
    - Handle timeout and cancellation
    - _Requirements: 2.2, 2.7_

  - [ ] 4.4 Implement elicitation/create method handler
    - Gate behind version check (2025-06-18+)
    - _Requirements: 2.2_

  - [ ] 4.5 Write property test for elicitation request handling
    - **Property 5: Elicitation Request Handling**
    - **Validates: Requirements 2.2, 2.3, 2.4, 2.5, 2.6, 2.7**

- [ ] 5. Implement Resource Templates
  - [ ] 5.1 Create ResourceTemplate struct with URI pattern support
    - Support placeholder syntax {param}
    - Include metadata fields (uriTemplate, name, description, mimeType)
    - _Requirements: 3.2, 3.4_

  - [ ] 5.2 Create ResourceTemplateRegistry with pattern matching
    - Register templates with handlers
    - Match URIs to templates and extract parameters
    - _Requirements: 3.1, 3.5_

  - [ ] 5.3 Update resources/list to include templates
    - Include templates in resource listing
    - _Requirements: 3.3_

  - [ ] 5.4 Write property test for resource template registration and matching
    - **Property 6: Resource Template Registration and Matching**
    - **Validates: Requirements 3.1, 3.2, 3.3, 3.4, 3.5**

- [ ] 6. Implement Resource Unsubscribe
  - [ ] 6.1 Implement resources/unsubscribe method handler
    - Remove subscription for specified URI
    - Return success even if subscription doesn't exist (idempotent)
    - _Requirements: 4.1, 4.2, 4.4_

  - [ ] 6.2 Update subscription tracking to support unsubscribe
    - Stop notifications after unsubscribe
    - _Requirements: 4.3_

  - [ ] 6.3 Write property test for unsubscribe idempotence
    - **Property 7: Unsubscribe Idempotence**
    - **Validates: Requirements 4.1, 4.2, 4.3**

- [ ] 7. Checkpoint - Elicitation and Resources
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 8. Implement Enhanced Structured Output
  - [ ] 8.1 Create Annotations struct with audience and priority fields
    - Audience as list of role strings
    - Priority as 0.0-1.0 float
    - _Requirements: 5.2_

  - [ ] 8.2 Create AnnotatedContent wrapping Content with annotations
    - Preserve annotations in serialization
    - _Requirements: 5.1_

  - [ ] 8.3 Update EnhancedToolResult with isError field
    - Support error indication in tool results
    - _Requirements: 5.4_

  - [ ] 8.4 Ensure annotation preservation in MCP/DCP translation
    - Round-trip annotations through adapter
    - _Requirements: 5.3_

  - [ ] 8.5 Write property test for annotation preservation
    - **Property 8: Annotation Preservation**
    - **Validates: Requirements 5.1, 5.2, 5.3, 5.4**

- [ ] 9. Implement List Changed Notifications
  - [ ] 9.1 Create NotificationManager with broadcast support
    - Support tools, resources, prompts list_changed
    - _Requirements: 7.1, 7.2, 7.3_

  - [ ] 9.2 Wire notification emission to registry changes
    - Emit on tool/resource/prompt add/remove
    - _Requirements: 7.5_

  - [ ] 9.3 Update capability declaration with listChanged indicators
    - Include listChanged: true for each feature
    - _Requirements: 7.4_

  - [ ] 9.4 Write property test for list changed notifications
    - **Property 9: List Changed Notifications**
    - **Validates: Requirements 7.1, 7.2, 7.3, 7.5**

- [ ] 10. Implement Cancellation Support
  - [ ] 10.1 Create CancellationToken and CancellationManager
    - Track cancellation state per request
    - Support cancellation notification
    - _Requirements: 8.1, 8.3_

  - [ ] 10.2 Implement notifications/cancelled handler
    - Abort in-progress requests
    - Include optional reason field
    - _Requirements: 8.2, 8.4_

  - [ ] 10.3 Handle cancellation of completed requests gracefully
    - Ignore cancellation if request already completed
    - _Requirements: 8.5_

  - [ ] 10.4 Write property test for cancellation handling
    - **Property 10: Cancellation Handling**
    - **Validates: Requirements 8.1, 8.2, 8.3, 8.4**

- [ ] 11. Checkpoint - Notifications and Cancellation
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 12. Implement Progress Notifications
  - [ ] 12.1 Create ProgressNotification and ProgressTracker
    - Track progress per progressToken
    - Support progress (0.0-1.0) and optional total
    - _Requirements: 9.2_

  - [ ] 12.2 Implement progress notification emission
    - Send notifications when progress updates
    - Send final notification on completion
    - _Requirements: 9.1, 9.4_

  - [ ] 12.3 Wire progressToken from request _meta to tracker
    - Extract progressToken from request metadata
    - Enable progress tracking for requests with token
    - _Requirements: 9.3_

  - [ ] 12.4 Write property test for progress notifications
    - **Property 11: Progress Notifications**
    - **Validates: Requirements 9.1, 9.2, 9.3, 9.4**

- [ ] 13. Implement Ping/Pong Keep-Alive
  - [ ] 13.1 Implement ping method handler
    - Return empty result object
    - _Requirements: 10.1, 10.2_

  - [ ] 13.2 Add configurable ping timeout
    - Timeout for ping response
    - _Requirements: 10.3_

  - [ ] 13.3 Write property test for ping response
    - **Property 12: Ping Response**
    - **Validates: Requirements 10.1, 10.2, 10.3**

- [ ] 14. Create ExtendedMcpAdapter
  - [ ] 14.1 Create ExtendedMcpAdapter integrating all new handlers
    - Compose base adapter with new feature handlers
    - Route methods based on negotiated version
    - _Requirements: All_

  - [ ] 14.2 Update main dispatch to use ExtendedMcpAdapter
    - Replace CompleteMcpAdapter with ExtendedMcpAdapter
    - Maintain backward compatibility
    - _Requirements: All_

- [ ] 15. Update Python SDK
  - [ ] 15.1 Add roots support to Python client
    - list_roots() method
    - roots_changed callback
    - _Requirements: 1.2, 1.3_

  - [ ] 15.2 Add elicitation support to Python client
    - Handle elicitation requests
    - _Requirements: 2.2_

  - [ ] 15.3 Add resource template support to Python client
    - Template parameter substitution
    - _Requirements: 3.5_

  - [ ] 15.4 Update Python client version negotiation
    - Support all protocol versions
    - _Requirements: 6.1, 6.2_

- [ ] 16. Update TypeScript SDK
  - [ ] 16.1 Add roots support to TypeScript client
    - listRoots() method
    - onRootsChanged callback
    - _Requirements: 1.2, 1.3_

  - [ ] 16.2 Add elicitation support to TypeScript client
    - Handle elicitation requests
    - _Requirements: 2.2_

  - [ ] 16.3 Add resource template support to TypeScript client
    - Template parameter substitution
    - _Requirements: 3.5_

  - [ ] 16.4 Update TypeScript client version negotiation
    - Support all protocol versions
    - _Requirements: 6.1, 6.2_

- [ ] 17. Final Checkpoint - MCP 2025 Compatibility Complete
  - Ensure all tests pass, ask the user if questions arise.
  - Run full conformance suite with all MCP versions
  - Verify all 12 correctness properties pass

## Notes

- All tasks including property-based tests are required for comprehensive coverage
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- The implementation order ensures no orphaned code - each component is wired in as it's built
- Backward compatibility with MCP 2024-11-05 is maintained throughout
