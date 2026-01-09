# Requirements Document

## Introduction

This specification defines the requirements for implementing advanced features in the `dx-style` crate that are currently missing or incomplete. The goal is to transform dx-style from a basic utility CSS generator into a comprehensive styling solution that surpasses Tailwind CSS by supporting any CSS property natively, remote style imports, intelligent project-wide grouping optimization, programmatic animations, and dynamic theme generation from colors or images.

## Glossary

- **Style_Engine**: The core CSS generation engine that processes utility classes and produces CSS output
- **CSS_Property_Registry**: A comprehensive database of all CSS properties, values, and their valid combinations
- **Remote_Importer**: The system that fetches and caches styles from remote URLs (GitHub, DX registry, etc.)
- **Grouping_Optimizer**: The system that analyzes entire projects to find optimal class groupings
- **Animation_Engine**: The programmatic animation system for creating complex animations via class syntax
- **Theme_Generator**: The system that generates complete themes from a source color or image
- **Arbitrary_Value_Parser**: The parser that handles CSS values written directly in class names

## Requirements

### Requirement 1: Native CSS Property Support (Any Property)

**User Story:** As a developer, I want to use any CSS property and value directly as a class name without brackets, so that I have the full power of CSS with the convenience of utility classes.

#### Acceptance Criteria

1. THE CSS_Property_Registry SHALL contain all standard CSS properties from the CSS specification
2. WHEN a class name matches a CSS property-value pattern, THE Style_Engine SHALL generate the corresponding CSS rule
3. THE Style_Engine SHALL support CSS property shorthand (e.g., `display-flex` → `display: flex`)
4. THE Style_Engine SHALL support CSS values with units (e.g., `width-100px`, `margin-2rem`)
5. THE Style_Engine SHALL support CSS custom properties (e.g., `--my-var-blue`)
6. WHEN an unknown property-value combination is used, THE Style_Engine SHALL emit a warning but still generate the CSS
7. THE CSS_Property_Registry SHALL be stored in DX Serializer format (`.dxs` source, `.machine` for runtime loading)
8. THE CSS_Property_Registry SHALL have corresponding `.human` file in `.dx/serializer/` for debugging
9. FOR ALL valid CSS property-value pairs, the generated CSS SHALL be valid according to CSS specification

### Requirement 2: Remote Style Imports

**User Story:** As a developer, I want to import styles from remote sources using @ syntax, so that I can share and reuse styles across projects and teams.

#### Acceptance Criteria

1. WHEN a class contains `@username:stylename`, THE Remote_Importer SHALL fetch the style definition from the DX registry
2. WHEN a class contains `@github:owner/repo:path`, THE Remote_Importer SHALL fetch the style from GitHub
3. THE Remote_Importer SHALL cache fetched styles locally in `.dx/style/cache/`
4. WHEN a remote style is unavailable, THE Style_Engine SHALL use the cached version if available
5. IF no cached version exists and remote is unavailable, THEN THE Style_Engine SHALL emit an error and skip the class
6. THE Remote_Importer SHALL support version pinning (e.g., `@username:stylename@1.0.0`)
7. WHEN fetching remote styles, THE Remote_Importer SHALL validate the style definition format
8. THE Remote_Importer SHALL respect rate limits and implement exponential backoff

### Requirement 3: Intelligent Project-Wide Grouping Optimization

**User Story:** As a developer, I want the style engine to analyze my entire project and automatically group classes when it reduces overall payload size, so that I get optimal CSS output without manual optimization.

#### Acceptance Criteria

1. WHEN the Grouping_Optimizer runs, THE Grouping_Optimizer SHALL scan all HTML/JSX/TSX/Vue files in the project
2. THE Grouping_Optimizer SHALL calculate the byte savings of grouping vs not grouping for each candidate
3. WHEN grouping would increase total payload size, THE Grouping_Optimizer SHALL NOT apply the grouping
4. THE Grouping_Optimizer SHALL consider CSS rule overhead when calculating savings
5. THE Grouping_Optimizer SHALL provide a report showing potential savings and applied optimizations
6. WHEN the `--analyze` flag is passed, THE Grouping_Optimizer SHALL only report without modifying files
7. THE Grouping_Optimizer SHALL support incremental analysis for changed files only
8. FOR ALL applied groupings, the total output size SHALL be smaller than or equal to ungrouped output

### Requirement 4: Programmatic Animation System

**User Story:** As a developer, I want to create complex animations using intuitive class syntax, so that I can achieve framer-motion-like animations without JavaScript.

#### Acceptance Criteria

1. THE Animation_Engine SHALL support keyframe animations via class syntax (e.g., `animate-fade-in-500ms`)
2. THE Animation_Engine SHALL support animation composition (e.g., `animate-slide-up+fade-in`)
3. THE Animation_Engine SHALL support easing functions (e.g., `animate-bounce-ease-out`)
4. THE Animation_Engine SHALL support animation delays and durations (e.g., `animate-pulse-1s-delay-200ms`)
5. THE Animation_Engine SHALL support animation iteration (e.g., `animate-spin-infinite`)
6. THE Animation_Engine SHALL support animation direction (e.g., `animate-slide-alternate`)
7. THE Animation_Engine SHALL provide a library of common animations (fade, slide, scale, rotate, bounce, pulse)
8. WHEN multiple animation classes are combined, THE Animation_Engine SHALL merge them into a single animation property
9. THE Animation_Engine SHALL support custom keyframe definitions via configuration

### Requirement 5: Dynamic Theme Generation

**User Story:** As a developer, I want to generate a complete theme from a single color or image, so that I can quickly create cohesive color schemes for my application.

#### Acceptance Criteria

1. WHEN a source color is provided, THE Theme_Generator SHALL generate a complete color palette using Material Color Utilities
2. WHEN an image is provided, THE Theme_Generator SHALL extract the dominant color and generate a theme
3. THE Theme_Generator SHALL output themes in shadcn-ui compatible format
4. THE Theme_Generator SHALL generate both light and dark mode variants
5. THE Theme_Generator SHALL generate semantic color tokens (primary, secondary, accent, destructive, etc.)
6. THE Theme_Generator SHALL output CSS custom properties for all generated colors
7. WHEN generating themes, THE Theme_Generator SHALL ensure WCAG AA contrast ratios for text colors
8. THE Theme_Generator SHALL support theme customization via configuration overrides
9. FOR ALL generated themes, the light and dark variants SHALL maintain visual consistency

### Requirement 6: CSS Property Database Generation

**User Story:** As a maintainer, I want an automated system to generate the CSS property database from the CSS specification, so that the database stays current with CSS evolution.

#### Acceptance Criteria

1. THE build system SHALL include a script to fetch CSS property definitions from MDN or W3C
2. THE script SHALL generate a DX Serializer source file (`.dxs`) with all CSS properties and their valid values
3. THE script SHALL also generate corresponding `.human` and `.machine` files in `.dx/serializer/`
4. THE script SHALL categorize properties (layout, typography, color, animation, etc.)
5. THE script SHALL include browser support information for each property
6. THE CSS_Property_Registry SHALL load directly from DX Serializer Machine format at runtime
7. WHEN the CSS specification is updated, THE script SHALL be re-runnable to update the database
8. THE documentation for CSS properties SHALL be generated using dx-markdown format
9. THE script SHALL update `.dx/serializer/manifest.json` with the generated file entry

### Requirement 7: Arbitrary Value Syntax

**User Story:** As a developer, I want to use arbitrary CSS values inline when the predefined values don't meet my needs, so that I have escape hatches for edge cases.

#### Acceptance Criteria

1. THE Arbitrary_Value_Parser SHALL support bracket syntax for arbitrary values (e.g., `w-[calc(100%-20px)]`)
2. THE Arbitrary_Value_Parser SHALL support arbitrary colors (e.g., `bg-[#ff5500]`, `text-[rgb(255,0,0)]`)
3. THE Arbitrary_Value_Parser SHALL support arbitrary spacing (e.g., `p-[17px]`, `m-[2.5rem]`)
4. THE Arbitrary_Value_Parser SHALL support CSS functions (e.g., `bg-[linear-gradient(to_right,red,blue)]`)
5. THE Arbitrary_Value_Parser SHALL escape special characters in generated class selectors
6. WHEN an arbitrary value is invalid CSS, THE Style_Engine SHALL emit a warning

### Requirement 8: Performance Requirements

**User Story:** As a developer, I want all new features to maintain the performance standards of dx-style, so that my development workflow remains fast.

#### Acceptance Criteria

1. THE CSS_Property_Registry lookup SHALL complete in under 1 microsecond
2. THE Remote_Importer SHALL cache lookups to avoid network requests during hot-reload
3. THE Grouping_Optimizer full project scan SHALL complete in under 5 seconds for projects with 1000 files
4. THE Animation_Engine CSS generation SHALL complete in under 100 microseconds per animation
5. THE Theme_Generator SHALL generate a complete theme in under 50 milliseconds
6. THE Arbitrary_Value_Parser SHALL parse values in under 10 microseconds

### Requirement 9: DX Ecosystem Integration

**User Story:** As a DX ecosystem developer, I want dx-style to fully leverage dx-serializer and dx-markdown, so that we have consistency across all DX tools and avoid external dependencies like TOML.

#### Acceptance Criteria

1. ALL configuration files SHALL use DX Serializer format with `.dxs` extension (LLM format on disk, human format in editor via dx extension)
2. ALL binary data files SHALL be stored in `.dx/serializer/` folder with `.machine` extension
3. ALL human-readable cache files SHALL be stored in `.dx/serializer/` folder with `.human` extension
4. ALL documentation and reports SHALL use dx-markdown format
5. THE Style_Engine SHALL NOT depend on the `toml` crate for any new features
6. THE Remote_Importer cache SHALL store style definitions in DX Serializer format
7. THE Theme_Generator output SHALL be available in DX Serializer format (`.dxs`)
8. THE Animation_Engine presets SHALL be defined in DX Serializer format (`.dxs`)
9. FOR ALL DX format files, round-trip serialization (LLM → Machine → LLM) SHALL preserve semantic equivalence
10. THE `.dx/serializer/manifest.json` SHALL track all serialized files with source paths, hashes, and timestamps

### Requirement 10: TOML to DX Serializer Migration

**User Story:** As a developer with existing dx-style configuration, I want my TOML files automatically migrated to DX Serializer format, so that I can benefit from the unified DX ecosystem without manual conversion.

#### Acceptance Criteria

1. THE Style_Engine SHALL include a migration tool to convert existing TOML configuration to DX Serializer format (`.dxs`)
2. WHEN the Style_Engine detects a `.toml` config file, THE Style_Engine SHALL offer to migrate it automatically
3. THE migration tool SHALL preserve all configuration values during conversion
4. THE migration tool SHALL generate both `.dxs` source files and corresponding `.human`/`.machine` files in `.dx/serializer/`
5. THE migration tool SHALL backup the original TOML file before migration (rename to `.toml.bak`)
6. WHEN migration is complete, THE Style_Engine SHALL remove the `toml` crate dependency
7. THE following files SHALL be migrated:
   - `.dx/style/config.toml` → `.dx/style/config.dxs`
   - `.dx/style/colors.toml` → `.dx/style/colors.dxs`
   - `.dx/style/screens.toml` → `.dx/style/screens.dxs`
   - `.dx/style/states.toml` → `.dx/style/states.dxs`
   - `.dx/style/generators.toml` → `.dx/style/generators.dxs`
   - Any other `.toml` files in `.dx/style/`
8. FOR ALL migrated configurations, the Style_Engine behavior SHALL be identical before and after migration
9. THE migration tool SHALL update `.dx/serializer/manifest.json` with entries for all migrated files

### Requirement 11: Integration Requirements

**User Story:** As a developer, I want the new features to integrate seamlessly with existing dx-style functionality and the broader DX ecosystem, so that I don't have to change my workflow.

#### Acceptance Criteria

1. THE new features SHALL work with the existing Binary Dawn format
2. THE new features SHALL work with the existing auto-grouping system
3. THE new features SHALL be configurable via DX Serializer format (`.dxs`) configuration files
4. THE new features SHALL emit telemetry compatible with the existing telemetry system
5. THE new features SHALL support the existing watch mode for hot-reload
6. WHEN new features are disabled, THE Style_Engine SHALL behave identically to the current version
7. ALL configuration files SHALL use DX Serializer format with `.dxs` extension
8. THE Remote_Importer cache SHALL use DX Serializer format for cached style definitions
9. THE Grouping_Optimizer reports SHALL be generated in dx-markdown format for rich documentation
10. ALL generated files SHALL be tracked in `.dx/serializer/manifest.json`
