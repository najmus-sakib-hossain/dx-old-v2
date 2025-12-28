# Design Document: DX Style Extension Enhancements

## Overview

This design document describes the architecture and implementation approach for enhancing the DX VS Code extension with comprehensive dx-style integration. The enhancements include intelligent hover information with MDN references, a mini CSS code viewer with inline editing, color picker support, smart inline expansion of grouped classnames, and production-ready fixes for the dx-style Rust crate.

The design follows a modular approach, separating concerns between:
1. **Extension Layer** (TypeScript) - VS Code integration, hover providers, decorations
2. **Style Engine Layer** (Rust/WASM) - CSS generation, grouping, Binary Dawn format
3. **Data Layer** - MDN reference data, output file mapping, configuration

## Architecture

```mermaid
graph TB
    subgraph "VS Code Extension"
        HP[StyleHoverProvider]
        CP[ColorPickerProvider]
        ID[InlineDecorationProvider]
        CM[CSSMiniViewer]
        CFG[ConfigurationManager]
    end
    
    subgraph "Data Sources"
        MDN[MDN Reference Data]
        OUT[Output CSS File]
        MAP[Classname-to-Line Map]
        GRP[Group Registry]
    end
    
    subgraph "dx-style Crate"
        ENG[StyleEngine]
        BDW[BinaryDawnWriter]
        BDR[BinaryDawnReader]
        HRW[HTMLRewriter]
        GEN[CSSGenerator]
    end
    
    HP --> MDN
    HP --> OUT
    HP --> MAP
    CP --> ENG
    ID --> GRP
    CM --> OUT
    CM --> MAP
    
    ENG --> GEN
    ENG --> BDW
    BDR --> OUT
    HRW --> GRP
```

## Components and Interfaces

### 1. StyleHoverProvider

Provides rich hover information for dx-style classnames including MDN documentation, browser compatibility, and generated CSS preview.

```typescript
interface StyleHoverProvider {
    // Provide hover information for a position in the document
    provideHover(
        document: TextDocument,
        position: Position,
        token: CancellationToken
    ): ProviderResult<Hover>;
}

interface StyleHoverContent {
    // CSS property information from MDN
    mdnInfo: MDNPropertyInfo | null;
    // Generated CSS code
    generatedCSS: GeneratedCSSInfo | null;
    // Color information if applicable
    colorInfo: ColorInfo | null;
}

interface MDNPropertyInfo {
    propertyName: string;
    description: string;
    syntax: string;
    mdnUrl: string;
    browserSupport: BrowserSupport;
}

interface BrowserSupport {
    chrome: string | null;  // Version or null if unsupported
    firefox: string | null;
    safari: string | null;
    edge: string | null;
    hasLimitedSupport: boolean;
}

interface GeneratedCSSInfo {
    css: string;
    outputFilePath: string;
    lineNumber: number;
    lineCount: number;
}
```

### 2. CSSMiniViewer

A webview-based component that displays generated CSS with syntax highlighting and inline editing capabilities.

```typescript
interface CSSMiniViewer {
    // Show the mini viewer for a classname
    show(classname: string, position: Position): void;
    
    // Update CSS content
    updateContent(css: string): void;
    
    // Save changes to output file
    saveChanges(): Promise<void>;
    
    // Navigate to line in output file
    navigateToLine(line: number): void;
}

interface MiniViewerOptions {
    // Enable inline editing
    editable: boolean;
    // Show line numbers
    showLineNumbers: boolean;
    // Show file path
    showFilePath: boolean;
    // Enable copy button
    enableCopy: boolean;
}
```

### 3. ColorPickerProvider

Provides color swatch preview and interactive color picker for color-related classnames.

```typescript
interface ColorPickerProvider {
    // Check if classname contains a color value
    isColorClass(classname: string): boolean;
    
    // Parse color from classname
    parseColor(classname: string): ColorValue | null;
    
    // Generate new classname with updated color
    updateColor(classname: string, newColor: ColorValue): string;
}

interface ColorValue {
    hex: string;
    rgb: { r: number; g: number; b: number };
    hsl: { h: number; s: number; l: number };
    oklch: { l: number; c: number; h: number } | null;
    alpha: number;
}
```

### 4. InlineDecorationProvider

Manages inline decorations that show expanded atomic classnames for grouped classnames on the current cursor line.

```typescript
interface InlineDecorationProvider {
    // Update decorations based on cursor position
    updateDecorations(editor: TextEditor): void;
    
    // Clear all decorations
    clearDecorations(): void;
    
    // Get expanded classnames for a grouped classname
    expandGroupedClass(groupedClass: string): string[];
}

interface DecorationStyle {
    // Text color for expanded classnames
    color: string;
    // Font size relative to editor
    fontSize: string;
    // Opacity
    opacity: string;
    // Font style
    fontStyle: string;
}
```

### 5. BinaryDawnReader (Rust - Fixed)

Updated implementation with proper binary search for O(log n) lookups.

```rust
impl<'a> BinaryDawnReader<'a> {
    /// Zero-copy lookup of CSS by ID using binary search.
    /// Requires entries to be sorted by ID.
    pub fn get_css(&self, id: u16) -> Option<&'a str> {
        // Binary search for the ID
        let idx = self.entries
            .binary_search_by_key(&id, |e| e.id)
            .ok()?;
        self.get_css_by_index(idx)
    }
}

impl BinaryDawnWriter {
    /// Build the binary output.
    /// Entries are automatically sorted by ID for binary search compatibility.
    pub fn build(&self) -> Vec<u8> {
        // Sort entries by ID before building
        let mut sorted_entries = self.entries.clone();
        sorted_entries.sort_by_key(|(id, _)| *id);
        
        // ... rest of build logic using sorted_entries
    }
}
```

### 6. HTMLRewriter (Rust - Fixed)

Updated implementation with proper UTF-8 handling.

```rust
impl HTMLRewriter {
    /// Replace class attributes in HTML, preserving UTF-8 characters.
    pub fn replace_class_attrs(&self, html: &str, replacements: &HashMap<String, String>) -> String {
        let mut result = String::with_capacity(html.len());
        let mut chars = html.char_indices().peekable();
        
        while let Some((i, c)) = chars.next() {
            // Handle class attribute detection with proper UTF-8 iteration
            // ...
        }
        
        result
    }
}
```

## Data Models

### MDN Reference Data

Static JSON data bundled with the extension containing CSS property information.

```typescript
interface MDNReferenceData {
    properties: Map<string, MDNPropertyInfo>;
    // Mapping from dx-style classname patterns to CSS properties
    classnameToProperty: Map<string, string>;
}

// Example mapping
const classnameToProperty = {
    'flex': 'display',
    'grid': 'display',
    'p-*': 'padding',
    'pt-*': 'padding-top',
    'm-*': 'margin',
    'text-*': 'color',
    'bg-*': 'background-color',
    // ... more mappings
};
```

### Output File Mapping

Tracks the relationship between classnames and their generated CSS locations.

```typescript
interface OutputFileMapping {
    // Path to the output CSS file
    outputPath: string;
    // Map from classname to line information
    classToLine: Map<string, LineInfo>;
    // Last modified timestamp
    lastModified: number;
}

interface LineInfo {
    startLine: number;
    endLine: number;
    css: string;
}
```

### Group Registry

Stores information about grouped classnames and their constituent atomic classes.

```typescript
interface GroupRegistry {
    // Map from grouped classname to atomic classnames
    groups: Map<string, string[]>;
    // Reverse map for lookup
    atomicToGroup: Map<string, string>;
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

Based on the prework analysis, the following properties have been identified for property-based testing:

### Property 1: Font Migration Integrity
*For any* font file in the original fonts/ directory, after migration to dx-font/figlet/, the file content SHALL be byte-for-byte identical.
**Validates: Requirements 1.4**

### Property 2: MDN Hover Content Completeness
*For any* valid dx-style classname that maps to a CSS property, the hover content SHALL include the property name, description, syntax, and MDN URL.
**Validates: Requirements 2.1, 2.2, 2.3, 2.4**

### Property 3: Generated CSS Display Accuracy
*For any* dx-style classname with generated CSS, the mini viewer SHALL display the exact CSS code that exists in the output file at the specified line numbers.
**Validates: Requirements 3.1, 3.2, 3.3, 3.4**

### Property 4: Color Parsing Round-Trip
*For any* color value in HEX, RGB, HSL, or OKLCH format, parsing and then formatting SHALL produce an equivalent color value.
**Validates: Requirements 4.4, 4.5**

### Property 5: Inline Expansion Correctness
*For any* grouped classname (prefixed with `dxg-`), the expanded atomic classnames SHALL match exactly the classnames stored in the group registry.
**Validates: Requirements 5.1, 5.4**

### Property 6: Document Content Preservation
*For any* document with inline decorations, the actual document content SHALL remain unchanged regardless of decoration state.
**Validates: Requirements 5.6**

### Property 7: Grouping Optimization Benefit
*For any* set of classnames where auto-grouping is applied, the resulting grouped class attribute length SHALL be less than or equal to the original atomic class attribute length.
**Validates: Requirements 6.2**

### Property 8: Binary Search Correctness
*For any* Binary Dawn file with sorted entries, looking up an ID that exists SHALL return the correct CSS, and looking up an ID that doesn't exist SHALL return None.
**Validates: Requirements 7.1, 7.2**

### Property 9: Entry Sorting Guarantee
*For any* set of entries added to BinaryDawnWriter in any order, the built binary SHALL have entries sorted by ID.
**Validates: Requirements 7.3, 7.4**

### Property 10: UTF-8 Preservation
*For any* HTML string containing UTF-8 characters in class attributes, the HTML rewriter SHALL preserve all UTF-8 characters correctly.
**Validates: Requirements 8.1, 8.2**

### Property 11: Pipeline Round-Trip
*For any* valid HTML input, the complete pipeline (HTML → CSS → Binary Dawn → CSS lookup) SHALL produce CSS that matches the original generated CSS.
**Validates: Requirements 10.3**

## Error Handling

### Extension Errors

| Error Type | Cause | Handling |
|------------|-------|----------|
| `OutputFileNotFound` | CSS output file doesn't exist | Show "Styles not compiled" message in hover |
| `MDNDataNotFound` | MDN reference data missing | Show CSS without MDN info |
| `GroupRegistryEmpty` | No group definitions loaded | Skip inline expansion |
| `ColorParseError` | Invalid color format | Skip color picker |
| `FileWriteError` | Cannot save CSS changes | Show error notification |

### Rust Crate Errors

```rust
#[derive(Debug, thiserror::Error)]
pub enum StyleError {
    #[error("Failed to read input file: {path}")]
    InputReadError { path: PathBuf, source: std::io::Error },
    
    #[error("Failed to write output file: {path}")]
    OutputWriteError { path: PathBuf, source: std::io::Error },
    
    #[error("Invalid HTML: {message}")]
    InvalidHTML { message: String },
    
    #[error("Binary Dawn format error: {0}")]
    BinaryDawnError(#[from] BinaryDawnError),
    
    #[error("Engine not initialized")]
    EngineNotInitialized,
}
```

## Testing Strategy

### Unit Tests

Unit tests will cover:
- MDN data lookup and classname-to-property mapping
- Color parsing and formatting for all supported formats
- Group registry operations (add, lookup, expand)
- Binary search implementation correctness
- UTF-8 string handling in HTML rewriter
- Configuration loading and validation

### Property-Based Tests

Property-based tests using `fast-check` (TypeScript) and `proptest` (Rust) will validate:
- Font migration integrity (Property 1)
- Color parsing round-trip (Property 4)
- Document content preservation (Property 6)
- Grouping optimization benefit (Property 7)
- Binary search correctness (Property 8)
- Entry sorting guarantee (Property 9)
- UTF-8 preservation (Property 10)
- Pipeline round-trip (Property 11)

Each property test will run minimum 100 iterations.

### Integration Tests

Integration tests will cover:
- Full hover provider flow with real documents
- Mini CSS viewer display and editing
- Color picker interaction
- Inline decoration lifecycle
- Complete HTML → CSS → Binary Dawn pipeline
- Auto-grouping with real HTML files

### Test Configuration

```typescript
// TypeScript property tests with fast-check
import fc from 'fast-check';

describe('Color Parsing', () => {
    it('Property 4: Color parsing round-trip', () => {
        fc.assert(
            fc.property(
                fc.hexaString({ minLength: 6, maxLength: 6 }),
                (hex) => {
                    const color = parseColor(`#${hex}`);
                    const formatted = formatColor(color, 'hex');
                    return formatted.toLowerCase() === `#${hex}`.toLowerCase();
                }
            ),
            { numRuns: 100 }
        );
    });
});
```

```rust
// Rust property tests with proptest
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    
    /// Property 9: Entry sorting guarantee
    #[test]
    fn prop_entries_sorted(entries in arb_style_entries()) {
        let mut writer = BinaryDawnWriter::new();
        for (id, css) in &entries {
            writer.add_style(*id, css);
        }
        let data = writer.build();
        let reader = BinaryDawnReader::new(&data).unwrap();
        
        // Verify entries are sorted
        let mut prev_id = 0u16;
        for i in 0..reader.entry_count() {
            let entry = reader.get_entry(i).unwrap();
            prop_assert!(entry.id >= prev_id, "Entries not sorted");
            prev_id = entry.id;
        }
    }
}
```
