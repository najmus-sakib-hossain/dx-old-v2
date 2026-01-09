# Requirements Document

## Introduction

This specification addresses critical architectural and safety issues in the `crates/style` codebase to make it truly production-ready and professional. The focus is on eliminating unsafe code patterns, breaking up monolithic functions, removing global mutable state, and establishing clean architecture patterns.

## Glossary

- **Style_Engine**: The core CSS generation engine that transforms utility class names into CSS rules
- **Rebuild_Pipeline**: The main processing pipeline that extracts classes from HTML and generates CSS
- **Configuration_Manager**: A structured configuration system replacing environment variable passing
- **CSS_Property_Converter**: Safe enum conversion system for binary CSS properties
- **Group_Analyzer**: Component responsible for analyzing and managing class groupings
- **HTML_Rewriter**: Component responsible for rewriting HTML with optimized class names
- **Cache_Manager**: Component managing CSS rule caching and incremental updates

## Requirements

### Requirement 1: Eliminate Unsafe Memory Transmutation

**User Story:** As a developer, I want the binary CSS property conversion to use safe Rust patterns, so that undefined behavior is impossible.

#### Acceptance Criteria

1. WHEN converting a byte to CssProperty enum, THE CSS_Property_Converter SHALL use a safe TryFrom implementation instead of std::mem::transmute
2. WHEN an invalid property byte is encountered, THE CSS_Property_Converter SHALL return a descriptive error rather than undefined behavior
3. THE CSS_Property_Converter SHALL implement From<CssProperty> for u8 for the reverse conversion
4. FOR ALL valid CssProperty variants, converting to u8 and back SHALL produce the original variant (round-trip property)

### Requirement 2: Replace Environment Variable Configuration

**User Story:** As a developer, I want configuration passed through typed structs, so that the code is thread-safe and testable.

#### Acceptance Criteria

1. THE Configuration_Manager SHALL define a RebuildConfig struct containing all runtime options
2. WHEN rebuild_styles is called, THE Rebuild_Pipeline SHALL accept configuration via RebuildConfig parameter instead of reading environment variables
3. THE Configuration_Manager SHALL provide a builder pattern for constructing RebuildConfig
4. WHEN environment variables are needed for CLI compatibility, THE Configuration_Manager SHALL convert them to RebuildConfig at the entry point only
5. THE Rebuild_Pipeline SHALL NOT read environment variables directly during processing

### Requirement 3: Decompose rebuild_styles Function

**User Story:** As a maintainer, I want the rebuild_styles function broken into focused components, so that the code is testable and maintainable.

#### Acceptance Criteria

1. THE Rebuild_Pipeline SHALL be decomposed into distinct phases: HTML parsing, group analysis, HTML rewriting, CSS generation, and output writing
2. WHEN processing HTML, THE HTML_Parser phase SHALL return an ExtractedContent struct containing classes and group events
3. WHEN analyzing groups, THE Group_Analyzer phase SHALL accept ExtractedContent and return a GroupAnalysis struct
4. WHEN rewriting HTML, THE HTML_Rewriter phase SHALL accept GroupAnalysis and return optional RewritePlan
5. WHEN generating CSS, THE CSS_Generator phase SHALL accept the class list and return generated CSS rules
6. WHEN writing output, THE Output_Writer phase SHALL accept CSS rules and write to the configured output
7. EACH phase function SHALL be independently unit-testable with mock inputs
8. THE main rebuild_styles function SHALL orchestrate phases and be less than 100 lines

### Requirement 4: Eliminate Global Mutable State

**User Story:** As a developer, I want all state passed explicitly, so that the code is predictable and testable.

#### Acceptance Criteria

1. THE Rebuild_Pipeline SHALL NOT use static AtomicBool flags for state management
2. WHEN tracking layer presence, THE Rebuild_Pipeline SHALL store state in the AppState struct
3. WHEN tracking logging state, THE Rebuild_Pipeline SHALL accept a LoggingConfig in RebuildConfig
4. WHEN suppressing logs after HTML rewrite, THE Rebuild_Pipeline SHALL return a RebuildResult indicating if HTML was modified
5. THE caller SHALL be responsible for deciding whether to suppress subsequent logs based on RebuildResult

### Requirement 5: Safe Mutex Handling

**User Story:** As a developer, I want mutex operations to handle poisoning gracefully, so that the application doesn't panic unexpectedly.

#### Acceptance Criteria

1. WHEN acquiring a mutex lock, THE Style_Engine SHALL handle PoisonError gracefully
2. IF a mutex is poisoned, THE Style_Engine SHALL log the error and attempt recovery or return a descriptive error
3. THE Style_Engine SHALL NOT use .unwrap() on mutex lock operations in library code
4. WHEN mutex recovery is not possible, THE Style_Engine SHALL return a MutexPoisonedError variant

### Requirement 6: Reduce Clippy Suppressions

**User Story:** As a maintainer, I want clippy warnings fixed rather than suppressed, so that code quality is genuinely high.

#### Acceptance Criteria

1. THE codebase SHALL reduce clippy suppressions from 35+ to fewer than 10
2. WHEN clippy suggests collapsible_if, THE code SHALL be refactored to use cleaner control flow
3. WHEN clippy suggests question_mark, THE code SHALL use the ? operator appropriately
4. WHEN clippy suggests manual_map, THE code SHALL use Option::map or similar combinators
5. THE remaining suppressions SHALL be documented with justification comments

### Requirement 7: Proper HTML Parsing

**User Story:** As a developer, I want HTML parsing to use established patterns, so that edge cases are handled correctly.

#### Acceptance Criteria

1. THE HTML_Parser SHALL extract class attributes using a well-tested parsing approach
2. WHEN parsing class attributes, THE HTML_Parser SHALL handle escaped quotes correctly
3. WHEN parsing class attributes, THE HTML_Parser SHALL preserve UTF-8 content
4. WHEN parsing class attributes, THE HTML_Parser SHALL handle multiline values
5. THE HTML_Parser SHALL be implemented as a separate, focused module

### Requirement 8: Consistent Error Handling

**User Story:** As a developer, I want consistent error types throughout the codebase, so that error handling is predictable.

#### Acceptance Criteria

1. THE Style_Engine SHALL define a comprehensive StyleError enum covering all error cases
2. WHEN an error occurs in any module, THE module SHALL return errors convertible to StyleError
3. THE StyleError SHALL include variants for: IO errors, parse errors, configuration errors, mutex errors, and binary format errors
4. EACH error variant SHALL include sufficient context for debugging (file paths, line numbers, operation descriptions)
5. THE main.rs SHALL NOT use Box<dyn std::error::Error> for error handling

### Requirement 9: Architecture Documentation

**User Story:** As a new contributor, I want clear architecture documentation, so that I can understand the codebase quickly.

#### Acceptance Criteria

1. THE codebase SHALL include an ARCHITECTURE.md file describing the module structure
2. THE ARCHITECTURE.md SHALL include a diagram showing data flow through the rebuild pipeline
3. EACH public module SHALL have a module-level doc comment explaining its purpose and key types
4. THE rebuild pipeline phases SHALL be documented with their inputs, outputs, and responsibilities

