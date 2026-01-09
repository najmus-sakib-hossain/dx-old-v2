# Implementation Plan: dx-style Advanced Features

## Overview

This implementation plan transforms dx-style from a basic utility CSS generator into a comprehensive styling solution with native CSS property support, remote imports, intelligent grouping, programmatic animations, dynamic themes, and full DX ecosystem integration.

## Tasks

- [-] 1. TOML to DX Serializer Migration
  - [x] 1.1 Create TomlMigrator struct and detection logic
    - Implement `detect_toml_files()` to find all `.toml` files in `.dx/style/`
    - Add auto-detection on Style_Engine startup
    - _Requirements: 10.1, 10.2_

  - [x] 1.2 Implement TOML to DX Serializer conversion
    - Use `dx-serializer::converters::toml_to_dx()` for conversion
    - Generate `.dxs` source file from TOML content
    - Generate `.human` and `.machine` files in `.dx/serializer/`
    - _Requirements: 10.3, 10.4_

  - [x] 1.3 Write property test for migration value preservation
    - **Property 14: TOML Migration Value Preservation**
    - **Validates: Requirements 10.3**

  - [x] 1.4 Implement backup and manifest update
    - Rename original `.toml` to `.toml.bak`
    - Update `.dx/serializer/manifest.json` with new entries
    - _Requirements: 10.5, 10.9_

  - [ ] 1.5 Write property test for behavioral equivalence
    - **Property 15: TOML Migration Behavioral Equivalence**
    - **Validates: Requirements 10.8**

- [ ] 2. Checkpoint - TOML Migration Complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 3. CSS Property Registry
  - [ ] 3.1 Create CSS property database generator script
    - Fetch CSS property definitions from MDN/W3C
    - Generate `.dx/style/css-properties.dxs` with all properties
    - Include categories, valid values, units, browser support
    - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_

  - [ ] 3.2 Implement CssPropertyRegistry struct
    - Load from `.dx/serializer/css-properties.machine`
    - Implement `matches_property()` for class name matching
    - Support property-value patterns (e.g., `display-flex`)
    - _Requirements: 1.1, 1.2, 1.7, 1.8_

  - [ ] 3.3 Add numeric value parsing with units
    - Parse values like `width-100px`, `margin-2rem`
    - Validate units against property's valid_units list
    - _Requirements: 1.4_

  - [ ] 3.4 Add CSS custom property support
    - Handle `--my-var-value` class patterns
    - Generate CSS variable declarations
    - _Requirements: 1.5_

  - [ ] 3.5 Write property test for CSS generation correctness
    - **Property 1: CSS Property-Value Generation Correctness**
    - **Validates: Requirements 1.2, 1.3, 1.4, 1.5, 1.9**

  - [ ] 3.6 Implement unknown property warning
    - Emit warning for unknown property-value combinations
    - Still generate CSS (fail-open behavior)
    - _Requirements: 1.6_

  - [ ] 3.7 Write property test for unknown property handling
    - **Property 2: Unknown Property Warning with Generation**
    - **Validates: Requirements 1.6**

- [ ] 4. Checkpoint - CSS Property Registry Complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 5. Arbitrary Value Parser
  - [ ] 5.1 Implement ArbitraryValueParser struct
    - Parse bracket syntax (e.g., `w-[calc(100%-20px)]`)
    - Map prefixes to CSS properties
    - Handle underscore-to-space conversion
    - _Requirements: 7.1, 7.2, 7.3, 7.4_

  - [ ] 5.2 Implement selector escaping
    - Escape special characters in generated selectors
    - Handle brackets, parentheses, percent signs
    - _Requirements: 7.5_

  - [ ] 5.3 Write property test for arbitrary value parsing
    - **Property 11: Arbitrary Value Parsing Correctness**
    - **Validates: Requirements 7.1, 7.2, 7.3, 7.4**

  - [ ] 5.4 Write property test for selector escaping
    - **Property 12: Arbitrary Value Selector Escaping**
    - **Validates: Requirements 7.5**

  - [ ] 5.5 Add invalid value warning
    - Detect invalid CSS values
    - Emit warning but skip generation
    - _Requirements: 7.6_

- [ ] 6. Checkpoint - Arbitrary Value Parser Complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 7. Remote Style Importer
  - [ ] 7.1 Implement RemoteRef parsing
    - Parse `@username:stylename[@version]` syntax
    - Parse `@github:owner/repo:path[@ref]` syntax
    - _Requirements: 2.1, 2.2_

  - [ ] 7.2 Implement RemoteImporter with caching
    - Create HTTP client with rate limiting
    - Implement cache storage in `.dx/style/cache/` using DX Serializer
    - Check cache before network requests
    - _Requirements: 2.3, 2.4, 2.8_

  - [ ] 7.3 Write property test for caching
    - **Property 3: Remote Import Caching**
    - **Validates: Requirements 2.3, 8.2**

  - [ ] 7.4 Implement version pinning
    - Support `@version` suffix in remote refs
    - Cache versions separately
    - _Requirements: 2.6_

  - [ ] 7.5 Write property test for version pinning
    - **Property 4: Remote Import Version Pinning**
    - **Validates: Requirements 2.6**

  - [ ] 7.6 Implement style definition validation
    - Validate fetched style format
    - Reject invalid definitions with error
    - _Requirements: 2.7_

- [ ] 8. Checkpoint - Remote Importer Complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 9. Animation Engine
  - [ ] 9.1 Create animation presets database
    - Define presets in `.dx/style/animations.dxs`
    - Include fade, slide, scale, bounce, pulse, spin
    - _Requirements: 4.7_

  - [ ] 9.2 Implement AnimationEngine struct
    - Load presets from DX Serializer format
    - Parse animation class syntax
    - _Requirements: 4.1_

  - [ ] 9.3 Add timing parameter support
    - Parse duration (e.g., `500ms`, `1s`)
    - Parse delay (e.g., `delay-200ms`)
    - Parse easing (e.g., `ease-out`, `ease-in-out`)
    - _Requirements: 4.3, 4.4_

  - [ ] 9.4 Add iteration and direction support
    - Parse iteration count (e.g., `infinite`, `2`)
    - Parse direction (e.g., `alternate`, `reverse`)
    - _Requirements: 4.5, 4.6_

  - [ ] 9.5 Implement animation composition
    - Parse `+` syntax for combining animations
    - Merge keyframes from multiple animations
    - Generate single animation property
    - _Requirements: 4.2_

  - [ ] 9.6 Write property test for animation generation
    - **Property 7: Animation Generation Correctness**
    - **Validates: Requirements 4.1, 4.2, 4.3, 4.4, 4.5, 4.6**

  - [ ] 9.7 Write property test for animation merging
    - **Property 8: Animation Composition Merging**
    - **Validates: Requirements 4.8**

  - [ ] 9.8 Add custom keyframe support
    - Load custom keyframes from config
    - Allow user-defined animations
    - _Requirements: 4.9_

- [ ] 10. Checkpoint - Animation Engine Complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 11. Theme Generator
  - [ ] 11.1 Enhance ThemeGenerator with shadcn-ui output
    - Generate all semantic tokens (primary, secondary, accent, etc.)
    - Output in shadcn-ui compatible format
    - _Requirements: 5.3, 5.5_

  - [ ] 11.2 Implement image-to-theme generation
    - Extract dominant color from image
    - Generate theme from extracted color
    - _Requirements: 5.2_

  - [ ] 11.3 Add light/dark variant generation
    - Generate both light and dark mode tokens
    - Ensure visual consistency between variants
    - _Requirements: 5.4_

  - [ ] 11.4 Write property test for theme completeness
    - **Property 9: Theme Generation Completeness**
    - **Validates: Requirements 5.1, 5.4, 5.5, 5.6**

  - [ ] 11.5 Implement WCAG contrast verification
    - Calculate contrast ratios for all fg/bg pairs
    - Adjust colors if needed to meet AA (4.5:1)
    - _Requirements: 5.7_

  - [ ] 11.6 Write property test for contrast compliance
    - **Property 10: Theme Contrast Compliance**
    - **Validates: Requirements 5.7**

  - [ ] 11.7 Add theme customization support
    - Allow overrides via configuration
    - Merge custom tokens with generated ones
    - _Requirements: 5.8_

  - [ ] 11.8 Output theme in DX Serializer format
    - Generate `.dxs` file for theme
    - Generate `.human` and `.machine` files
    - _Requirements: 9.7_

- [ ] 12. Checkpoint - Theme Generator Complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 13. Grouping Optimizer
  - [ ] 13.1 Implement FileScanner for project analysis
    - Scan HTML, JSX, TSX, Vue files
    - Extract class patterns from all files
    - _Requirements: 3.1_

  - [ ] 13.2 Implement SizeCalculator
    - Calculate current size (ungrouped)
    - Calculate grouped size including CSS rule overhead
    - Determine byte savings
    - _Requirements: 3.2, 3.4_

  - [ ] 13.3 Implement GroupingOptimizer
    - Find grouping candidates
    - Filter to only beneficial groupings (savings > 0)
    - _Requirements: 3.3_

  - [ ] 13.4 Write property test for size invariant
    - **Property 5: Grouping Size Invariant**
    - **Validates: Requirements 3.3, 3.8**

  - [ ] 13.5 Implement analyze-only mode
    - Add `--analyze` flag support
    - Generate report without modifying files
    - _Requirements: 3.5, 3.6_

  - [ ] 13.6 Write property test for analyze-only mode
    - **Property 6: Grouping Analyze-Only Mode**
    - **Validates: Requirements 3.6**

  - [ ] 13.7 Implement incremental analysis
    - Track file modification times
    - Only re-analyze changed files
    - _Requirements: 3.7_

  - [ ] 13.8 Generate dx-markdown report
    - Output optimization report in dx-markdown format
    - Include savings summary and recommendations
    - _Requirements: 11.9_

- [ ] 14. Checkpoint - Grouping Optimizer Complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 15. DX Ecosystem Integration
  - [ ] 15.1 Update Style_Engine to use DX Serializer configs
    - Load config from `.dxs` files
    - Remove TOML loading code for new features
    - _Requirements: 9.1, 11.3, 11.7_

  - [ ] 15.2 Implement manifest tracking
    - Update `.dx/serializer/manifest.json` for all generated files
    - Include source path, hash, timestamp
    - _Requirements: 9.10, 11.10_

  - [ ] 15.3 Write property test for manifest tracking
    - **Property 17: Manifest Tracking**
    - **Validates: Requirements 9.10, 10.9, 11.10**

  - [ ] 15.4 Write property test for DX Serializer round-trip
    - **Property 13: DX Serializer Round-Trip**
    - **Validates: Requirements 9.9**

  - [ ] 15.5 Verify Binary Dawn integration
    - Ensure all new features output valid Binary Dawn format
    - Test with existing Binary Dawn reader
    - _Requirements: 11.1_

  - [ ] 15.6 Write property test for Binary Dawn integration
    - **Property 16: Binary Dawn Integration**
    - **Validates: Requirements 11.1**

  - [ ] 15.7 Verify auto-grouping integration
    - Ensure new features work with existing auto-grouping
    - Test combined workflows
    - _Requirements: 11.2_

  - [ ] 15.8 Add feature flags for new features
    - Allow disabling new features via config
    - Verify identical behavior when disabled
    - _Requirements: 11.6_

- [ ] 16. Final Checkpoint - All Features Complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 17. Remove TOML Dependency
  - [ ] 17.1 Remove `toml` crate from Cargo.toml
    - Remove from dependencies
    - Remove from build-dependencies
    - _Requirements: 9.4, 10.6_

  - [ ] 17.2 Update all imports and usages
    - Replace any remaining TOML code with DX Serializer
    - Verify no TOML references remain
    - _Requirements: 9.4_

- [ ] 18. Documentation and Cleanup
  - [ ] 18.1 Update README.md with new features
    - Document CSS property support
    - Document remote imports
    - Document animation syntax
    - Document theme generation

  - [ ] 18.2 Generate dx-markdown documentation
    - Create docs for each new feature
    - Include examples and usage guides
    - _Requirements: 6.8, 9.3_

## Notes

- All tasks including property-based tests are required
- Each checkpoint ensures incremental validation
- Property tests validate universal correctness properties with 100+ iterations
- Unit tests validate specific examples and edge cases
- All new files use DX Serializer format (`.dxs` source, `.human`/`.machine` in `.dx/serializer/`)
