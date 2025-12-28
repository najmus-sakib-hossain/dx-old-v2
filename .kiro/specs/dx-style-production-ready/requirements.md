# Requirements Document

## Introduction

This specification defines the requirements for making the `dx-style` crate production-ready with full auto-grouping capabilities, dx-serializer integration (replacing FlatBuffers), and a complete Binary Dawn CSS system. The goal is to create a game-changing CSS engine that automatically detects similar classname patterns, generates optimized custom classnames, and uses the DX ecosystem's own serialization format.

## Glossary

- **Style_Engine**: The core CSS generation engine that processes utility classes and produces CSS output
- **Auto_Grouper**: The system that automatically detects similar classname patterns across HTML files
- **Binary_Dawn**: The binary CSS format using dx-serializer for zero-copy, ultra-fast style loading
- **Group_Registry**: The registry that tracks grouped class definitions and their CSS output
- **DX_Serializer**: The DX ecosystem's own serialization format (replacing FlatBuffers)
- **Similarity_Detector**: The component that finds frequently co-occurring class combinations
- **Classname_Generator**: The component that creates short, unique classnames for grouped patterns

## Requirements

### Requirement 1: Replace FlatBuffers with DX-Serializer

**User Story:** As a DX ecosystem developer, I want the style crate to use dx-serializer instead of FlatBuffers, so that we have a consistent serialization format across all DX crates.

#### Acceptance Criteria

1. WHEN the Style_Engine loads configuration, THE Style_Engine SHALL use DX_Serializer Machine format for binary data
2. WHEN the build script compiles style configuration, THE build script SHALL output DX Machine format instead of FlatBuffers
3. THE Style_Engine SHALL achieve field access performance within 10% of the current FlatBuffers implementation
4. WHEN serializing style data, THE DX_Serializer SHALL produce files at least 20% smaller than FlatBuffers equivalent
5. FOR ALL valid style configurations, serializing then deserializing SHALL produce an equivalent configuration (round-trip property)

### Requirement 2: Auto-Detection of Similar Classname Patterns

**User Story:** As a developer, I want the style engine to automatically detect frequently co-occurring class combinations, so that I can reduce HTML payload size without manual grouping.

#### Acceptance Criteria

1. WHEN the Similarity_Detector scans HTML files, THE Similarity_Detector SHALL identify class combinations appearing 3 or more times
2. WHEN a class combination appears in multiple elements, THE Similarity_Detector SHALL calculate a similarity score using Jaccard index
3. WHEN the similarity score exceeds 0.6 threshold, THE Auto_Grouper SHALL flag the combination for grouping
4. THE Similarity_Detector SHALL process HTML files at a rate of at least 1MB per 100ms
5. WHEN detecting patterns, THE Similarity_Detector SHALL ignore single-class occurrences and focus on 2+ class combinations

### Requirement 3: Automatic Classname Generation

**User Story:** As a developer, I want the style engine to automatically generate short, unique classnames for detected patterns, so that my HTML payload is minimized.

#### Acceptance Criteria

1. WHEN the Auto_Grouper creates a new group, THE Classname_Generator SHALL produce a classname of 5 characters or fewer
2. THE Classname_Generator SHALL ensure generated classnames do not conflict with existing CSS classes
3. WHEN generating classnames, THE Classname_Generator SHALL use a deterministic algorithm based on the grouped classes
4. THE Classname_Generator SHALL prefix auto-generated classnames with "dxg-" to distinguish from manual groups
5. FOR ALL generated classnames, the classname SHALL be valid CSS identifier (no special characters except hyphen)

### Requirement 4: HTML Rewriting with Auto-Groups

**User Story:** As a developer, I want the style engine to automatically rewrite my HTML to use the generated group classnames, so that I get size reduction without manual effort.

#### Acceptance Criteria

1. WHEN the Auto_Grouper detects a groupable pattern, THE Auto_Grouper SHALL rewrite the HTML class attribute to use the group classname
2. WHEN rewriting HTML, THE Auto_Grouper SHALL preserve all non-grouped classes in the attribute
3. WHEN rewriting HTML, THE Auto_Grouper SHALL maintain the original file's formatting and indentation
4. IF the user has disabled auto-rewriting via configuration, THEN THE Auto_Grouper SHALL only log suggestions without modifying files
5. WHEN HTML is rewritten, THE Auto_Grouper SHALL generate CSS for the new group classname

### Requirement 5: Binary Dawn CSS Format

**User Story:** As a developer, I want the style engine to produce a binary CSS format using dx-serializer, so that I get the fastest possible style loading in production.

#### Acceptance Criteria

1. THE Binary_Dawn format SHALL store style IDs as u16 integers with CSS text in a lookup table
2. THE Binary_Dawn format SHALL use DX_Serializer Machine format for zero-copy deserialization
3. WHEN loading Binary_Dawn CSS, THE Style_Engine SHALL achieve style lookup in under 1 microsecond
4. THE Binary_Dawn format SHALL support varint encoding for IDs under 128 to reduce payload size
5. THE Binary_Dawn format SHALL include a header with version, checksum, and entry count
6. FOR ALL valid Binary_Dawn files, loading then saving SHALL produce an identical file (round-trip property)

### Requirement 6: Group Registry Persistence

**User Story:** As a developer, I want the group registry to persist between builds, so that my auto-generated classnames remain stable across rebuilds.

#### Acceptance Criteria

1. WHEN the Auto_Grouper creates groups, THE Group_Registry SHALL persist group definitions to disk using DX_Serializer
2. WHEN the Style_Engine starts, THE Group_Registry SHALL load previously persisted groups
3. WHEN a group's underlying classes change, THE Group_Registry SHALL update the group's CSS while preserving the classname
4. THE Group_Registry SHALL support manual override of auto-generated classnames via configuration
5. WHEN persisting groups, THE Group_Registry SHALL include a timestamp and source file references

### Requirement 7: Configuration and Thresholds

**User Story:** As a developer, I want to configure the auto-grouping behavior, so that I can tune it for my project's needs.

#### Acceptance Criteria

1. THE Style_Engine SHALL read configuration from `.dx/style/config.toml`
2. THE configuration SHALL support setting the minimum occurrence threshold (default: 3)
3. THE configuration SHALL support setting the similarity threshold (default: 0.6)
4. THE configuration SHALL support disabling auto-grouping entirely
5. THE configuration SHALL support excluding specific class patterns from auto-grouping
6. WHEN configuration is invalid, THE Style_Engine SHALL log a warning and use defaults

### Requirement 8: Performance Requirements

**User Story:** As a developer, I want the style engine to be fast enough for development workflows, so that I don't experience lag during hot-reload.

#### Acceptance Criteria

1. THE Style_Engine SHALL process incremental HTML changes in under 50ms
2. THE Similarity_Detector SHALL complete pattern analysis on 10,000 class occurrences in under 100ms
3. THE Binary_Dawn loader SHALL deserialize a 1MB style file in under 10ms
4. THE Auto_Grouper SHALL rewrite HTML files at a rate of at least 10MB per second
5. THE Style_Engine SHALL use no more than 100MB of memory for a project with 100,000 unique classes
