# Requirements Document

## Introduction

This document specifies the requirements for enhancing the DX VS Code extension with comprehensive dx-style integration features. The enhancements include intelligent hover information with MDN references and browser compatibility, color picker support for CSS values, smart inline expansion of grouped classnames, and production-ready fixes for the dx-style crate. Additionally, the figlet fonts collection will be relocated from dx-style to dx-font crate for proper organization.

## Glossary

- **DX_Extension**: The VS Code extension that provides DX ecosystem integration including serializer, forge, and style features
- **DX_Style**: The Rust crate providing CSS utility generation, auto-grouping, and Binary Dawn format
- **DX_Font**: The Rust crate providing font search and download capabilities
- **Grouped_Classname**: A single classname (e.g., `dxg-a1b2c`) that represents multiple atomic CSS classnames
- **Atomic_Classname**: A single CSS utility class (e.g., `flex`, `p-4`, `text-center`)
- **MDN_Reference**: Mozilla Developer Network documentation for CSS properties
- **Browser_Compatibility**: Information about which browsers support specific CSS features
- **Output_File**: The generated CSS file produced by dx-style compilation
- **Hover_Provider**: VS Code component that displays information when hovering over code elements
- **Inline_Expansion**: Visual display of grouped classnames expanded to show constituent atomic classes
- **Color_Picker**: Interactive UI element for selecting and modifying color values
- **Figlet_Fonts**: ASCII art font files used for text rendering in terminal/CLI applications

## Requirements

### Requirement 1: Relocate Figlet Fonts Collection

**User Story:** As a developer, I want the figlet fonts collection to be in the dx-font crate, so that font-related assets are properly organized within the font management crate.

#### Acceptance Criteria

1. THE DX_Style crate SHALL have its fonts/ directory removed after migration
2. THE DX_Font crate SHALL contain a new figlet/ directory with all migrated font files
3. WHEN the fonts are migrated, THE DX_Font crate SHALL include documentation explaining the figlet fonts purpose and future usage plans
4. THE migration SHALL preserve all 400+ .dx font files without modification

### Requirement 2: MDN Reference and Browser Compatibility Hover

**User Story:** As a developer, I want to see MDN documentation and browser compatibility information when hovering over CSS classnames, so that I can understand CSS properties without leaving my editor.

#### Acceptance Criteria

1. WHEN a user hovers over a dx-style classname, THE DX_Extension SHALL display the corresponding CSS property documentation from MDN
2. WHEN a user hovers over a dx-style classname, THE DX_Extension SHALL display browser compatibility information for the CSS property
3. WHEN a user hovers over a dx-style classname, THE DX_Extension SHALL display a link to the full MDN documentation page
4. THE hover information SHALL include the CSS property name, description, and syntax
5. IF the CSS property has limited browser support, THEN THE DX_Extension SHALL highlight compatibility warnings

### Requirement 3: Mini CSS Code Viewer with Direct Inline Editing

**User Story:** As a developer, I want to see a mini CSS code viewer when hovering over classnames with the ability to directly edit the CSS, so that I can view and modify generated styles without leaving my current file.

#### Acceptance Criteria

1. WHEN a user hovers over a dx-style classname, THE DX_Extension SHALL display a mini CSS code viewer showing the generated CSS
2. THE mini CSS code viewer SHALL display the CSS code with syntax highlighting
3. THE mini CSS code viewer SHALL display the line numbers from the output file
4. THE mini CSS code viewer SHALL display the output file path
5. WHEN a user clicks on the mini CSS code viewer, THE DX_Extension SHALL open the output CSS file and navigate to the relevant line
6. THE mini CSS code viewer SHALL be directly editable without requiring a separate edit button
7. WHEN a user types in the mini CSS code viewer, THE DX_Extension SHALL immediately update the CSS content
8. WHEN a user finishes editing (blur or keyboard shortcut), THE DX_Extension SHALL save changes to the output CSS file
9. IF the output file does not exist, THEN THE DX_Extension SHALL indicate that the styles have not been compiled yet
10. THE mini CSS code viewer SHALL support copy-to-clipboard functionality for the displayed CSS

### Requirement 4: Color Picker Integration

**User Story:** As a developer, I want an interactive color picker when hovering over color-related classnames, so that I can visually select and modify colors like in Tailwind CSS.

#### Acceptance Criteria

1. WHEN a user hovers over a classname containing a color value, THE DX_Extension SHALL display a color swatch preview
2. WHEN a user clicks on the color swatch, THE DX_Extension SHALL open an interactive color picker
3. WHEN a user selects a new color from the picker, THE DX_Extension SHALL update the classname with the new color value
4. THE color picker SHALL support HEX, RGB, HSL, and OKLCH color formats
5. THE color swatch SHALL accurately represent the color defined by the classname

### Requirement 5: Smart Inline Expansion of Grouped Classnames

**User Story:** As a developer, I want grouped classnames to expand inline only on the line where my cursor is, so that I can see the atomic classes while editing without cluttering the entire document.

#### Acceptance Criteria

1. WHILE the cursor is on a line containing grouped classnames, THE DX_Extension SHALL display the expanded atomic classnames inline
2. WHILE the cursor is NOT on a line containing grouped classnames, THE DX_Extension SHALL display only the grouped classname for visual cleanliness
3. WHEN the cursor moves to a different line, THE DX_Extension SHALL collapse the previously expanded classnames and expand the new line's classnames
4. THE inline expansion SHALL only occur for valid dx-style grouped classnames (prefixed with `dxg-`)
5. THE inline expansion SHALL display atomic classnames in a visually distinct style (e.g., muted color, smaller font)
6. THE inline expansion SHALL NOT modify the actual document content

### Requirement 6: Preserve Grouping as Optional Optimization

**User Story:** As a developer, I want classname grouping to be optional and only applied when beneficial, so that I can choose between atomic classnames and grouped classnames based on my preference.

#### Acceptance Criteria

1. THE DX_Extension SHALL NOT automatically group classnames without user configuration
2. WHERE auto-grouping is enabled, THE DX_Style engine SHALL only group classnames when it reduces overall class attribute length
3. THE DX_Extension SHALL provide a configuration option to enable/disable auto-grouping
4. WHEN auto-grouping is disabled, THE DX_Extension SHALL preserve atomic classnames as written by the user

### Requirement 7: Fix Linear Search in BinaryDawnReader

**User Story:** As a developer, I want the Binary Dawn reader to use efficient binary search, so that style lookups are fast even with large CSS files.

#### Acceptance Criteria

1. THE BinaryDawnReader::get_css() method SHALL use binary search for ID lookup instead of linear search
2. THE binary search implementation SHALL maintain O(log n) time complexity
3. THE binary search SHALL require entries to be sorted by ID during writing
4. WHEN entries are not sorted, THE BinaryDawnWriter SHALL sort them before building the binary format

### Requirement 8: Handle UTF-8 in HTML Rewriting

**User Story:** As a developer, I want the HTML rewriter to correctly handle UTF-8 characters in class attributes, so that internationalized classnames work correctly.

#### Acceptance Criteria

1. WHEN HTML contains UTF-8 characters in class attributes, THE HTML rewriter SHALL preserve them correctly
2. WHEN HTML contains multi-byte UTF-8 characters, THE HTML rewriter SHALL NOT corrupt the output
3. THE HTML rewriter SHALL handle escaped quotes within class attribute values
4. THE HTML rewriter SHALL handle multi-line class attributes

### Requirement 9: Remove Unnecessary Dependencies

**User Story:** As a developer, I want dx-style to have minimal dependencies, so that compile times are fast and binary sizes are small.

#### Acceptance Criteria

1. IF reqwest is not required for core functionality, THEN THE DX_Style crate SHALL remove the reqwest dependency
2. IF tokio is not required for core functionality, THEN THE DX_Style crate SHALL remove the tokio dependency or make it optional
3. THE DX_Style crate SHALL document which features require async runtime
4. THE core style generation functionality SHALL work without async runtime

### Requirement 10: Add Integration Tests for Full Pipeline

**User Story:** As a developer, I want comprehensive integration tests for the dx-style pipeline, so that I can be confident the entire system works correctly.

#### Acceptance Criteria

1. THE DX_Style crate SHALL include integration tests that compile real HTML to CSS
2. THE DX_Style crate SHALL include integration tests that verify Binary Dawn format round-trip
3. THE integration tests SHALL cover the complete pipeline: HTML → CSS → Binary Dawn → CSS lookup
4. THE integration tests SHALL verify that auto-grouping produces valid HTML output
5. WHEN integration tests fail, THE error messages SHALL clearly indicate which pipeline stage failed

### Requirement 11: Document Core AppState and Engine Initialization

**User Story:** As a developer, I want clear documentation on how to initialize and use the dx-style engine, so that I can integrate it correctly into my projects.

#### Acceptance Criteria

1. THE DX_Style crate SHALL include documentation for AppState initialization
2. THE DX_Style crate SHALL include documentation for engine configuration options
3. THE DX_Style crate SHALL include example code for common usage patterns
4. THE compile() function SHALL use proper error types instead of String errors
