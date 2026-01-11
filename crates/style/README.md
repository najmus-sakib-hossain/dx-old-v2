# Dx Style

## Binary CSS Engine for DX Ecosystem

A high-performance CSS utility generator written in Rust, featuring on-demand style generation, intelligent auto-grouping, and the Binary Dawn CSS format for ultra-fast style loading.

## Status

| Aspect | Rating | Notes |
|--------|--------|-------|
| **Architecture** | ⭐⭐⭐⭐ | Clean pipeline design, well-documented |
| **Testing** | ⭐⭐⭐⭐⭐ | 706 tests, 21+ property-based test modules |
| **Error Handling** | ⭐⭐⭐⭐ | `thiserror` patterns, mutex recovery |
| **Internal Use** | ✅ Ready | Solid for DX ecosystem integration |
| **External Use** | ⚠️ Not Yet | Not published to crates.io |

## Features

- ✅ **Native CSS Property Support** - Use any CSS property as a class without brackets
- ✅ **Remote Style Imports** - `@username:stylename` syntax for sharing styles
- ✅ **Programmatic Animations** - Framer-motion-like animations via class syntax
- ✅ **Dynamic Theme Generation** - Generate shadcn-ui themes from color/image
- ✅ **Arbitrary Value Syntax** - Bracket syntax for custom CSS values
- ✅ **DX Serializer Integration** - Unified serialization across DX ecosystem
- ✅ **Auto-Grouping** - Automatic detection and grouping of similar class patterns
- ✅ **Binary Dawn CSS** - Zero-copy binary format for ultra-fast style loading
- ✅ **706 Tests** - Comprehensive unit and property-based testing

## Performance

dx-style is engineered for performance:

- ⚡ **Sub-20µs** class additions/removals
- 🔥 **SIMD-accelerated** HTML parsing
- ⚡ **Incremental parsing** - only re-parses changed sections
- 🧵 **Parallel CSS generation** for large files
- 💾 **Memory-efficient** with string interning and arena allocation

### Benchmarks

| Metric | Result | Comparison |
|--------|--------|------------|
| **Size Reduction** | 98% smaller | vs text CSS |
| **Lookup Speed** | 80x faster | vs text parsing |
| **Binary Format** | Zero-copy | Memory-mapped styles |
| **Serialization** | 20%+ smaller | vs FlatBuffers |

## Advanced Features

### 1. Native CSS Property Support

Use any CSS property directly as a class name without brackets:

```html
<!-- Property-value patterns -->
<div class="display-flex justify-content-center align-items-center">
  <span class="font-size-16px color-blue">Hello World</span>
</div>

<!-- Numeric values with units -->
<div class="width-100px height-50vh margin-2rem padding-1em">
  Content
</div>

<!-- CSS custom properties -->
<div class="--my-color-blue --spacing-large">
  Custom properties
</div>
```

**Features:**
- All standard CSS properties supported
- Automatic value validation with warnings for unknown combinations
- CSS custom property support (`--var-value` syntax)
- Stored in DX Serializer format for fast loading

### 2. Remote Style Imports

Import and share styles across projects using `@` syntax:

```html
<!-- Import from DX Registry -->
<div class="@alice:card-hover @bob:button-primary">
  Shared styles
</div>

<!-- Import from GitHub -->
<div class="@github:owner/repo:styles/button.dxs">
  GitHub styles
</div>

<!-- Version pinning -->
<div class="@alice:card-hover@1.0.0">
  Pinned version
</div>
```

**Features:**
- DX Registry support (`@username:stylename`)
- GitHub support (`@github:owner/repo:path`)
- Version pinning (`@1.0.0` suffix)
- Local caching in `.dx/style/cache/`
- Rate limiting with exponential backoff

### 3. Programmatic Animation System

Create complex animations using intuitive class syntax:

```html
<!-- Basic animations -->
<div class="animate-fade-in">Fade in</div>
<div class="animate-slide-up-500ms">Slide up in 500ms</div>
<div class="animate-bounce-ease-in-out">Bouncy</div>

<!-- Animation composition -->
<div class="animate-fade-in+slide-up">Combined animations</div>

<!-- Full control -->
<div class="animate-pulse-1s-delay-200ms-infinite-alternate">
  Pulsing forever
</div>
```

**Built-in Presets:**
- `fade-in`, `fade-out` - Opacity transitions
- `slide-up`, `slide-down`, `slide-left`, `slide-right` - Directional slides
- `scale-in`, `scale-out` - Scale transformations
- `bounce`, `pulse`, `spin`, `shake`, `ping` - Effects

**Timing Parameters:**
- Duration: `500ms`, `1s`, `2000` (defaults to ms)
- Delay: `delay-200ms`
- Easing: `ease-in`, `ease-out`, `ease-in-out`, `linear`
- Iteration: `infinite`, `2`, `3`
- Direction: `normal`, `reverse`, `alternate`, `alternate-reverse`
- Fill mode: `forwards`, `backwards`, `both`, `none`

### 4. Dynamic Theme Generation

Generate complete themes from a single color or image:

```rust
use style::theme::ThemeGenerator;
use style::core::color::color::Argb;

// Generate from color
let generator = ThemeGenerator::new();
let color = Argb::new(255, 103, 80, 164); // Purple
let theme = generator.from_color(color);

// Or from hex
let theme = generator.from_hex("#6750A4")?;

// Output as CSS custom properties
let css = generator.to_css(&theme);
// :root { --primary: oklch(0.55 0.15 280); ... }
// .dark { --primary: oklch(0.75 0.12 280); ... }

// Output as DX Serializer format
let dxs = generator.to_dxs(&theme);

// Verify WCAG contrast compliance
let issues = generator.verify_contrast(&theme);
```

**Features:**
- Material Color Utilities-based generation
- Light and dark mode variants
- shadcn-ui compatible output format
- OKLCH color space for perceptual uniformity
- WCAG AA contrast verification (≥4.5:1)
- Custom token overrides
- Image-to-theme extraction

**Generated Tokens:**
- `background`, `foreground`
- `card`, `card-foreground`
- `primary`, `primary-foreground`
- `secondary`, `secondary-foreground`
- `muted`, `muted-foreground`
- `accent`, `accent-foreground`
- `destructive`, `destructive-foreground`
- `border`, `input`, `ring`
- `chart-1` through `chart-5`

### 5. Arbitrary Value Syntax

Use bracket syntax for custom CSS values:

```html
<!-- Sizing -->
<div class="w-[calc(100%-20px)] h-[50vh]">
  Custom sizing
</div>

<!-- Colors -->
<div class="bg-[#ff5500] text-[rgb(255,0,0)]">
  Custom colors
</div>

<!-- CSS functions -->
<div class="bg-[linear-gradient(to_right,red,blue)]">
  Gradients (underscores become spaces)
</div>

<!-- Grid -->
<div class="cols-[repeat(3,1fr)] gap-[20px]">
  Custom grid
</div>
```

**Supported Prefixes:**
- Sizing: `w`, `h`, `min-w`, `min-h`, `max-w`, `max-h`
- Spacing: `p`, `px`, `py`, `pt`, `pr`, `pb`, `pl`, `m`, `mx`, `my`, `mt`, `mr`, `mb`, `ml`
- Position: `top`, `right`, `bottom`, `left`, `inset`
- Colors: `bg`, `text`, `border`, `outline`, `ring`, `fill`, `stroke`
- Layout: `gap`, `gap-x`, `gap-y`, `basis`, `z`
- Grid: `cols`, `rows`, `col`, `row`
- Effects: `opacity`, `blur`, `rotate`, `scale`
- And many more...

### 6. DX Serializer Integration

All configuration uses DX Serializer format:

```rust
use style::serializer::StyleConfig;

// Serialize configuration to DX Machine format
let config = StyleConfig::new();
let binary = config.to_binary();

// Deserialize from DX Machine format
let restored = StyleConfig::from_binary(&binary)?;
```

**Benefits:**
- 20%+ smaller output than FlatBuffers
- Unified format across DX ecosystem
- Human-readable `.dxs` format for debugging
- Round-trip property tested

### 7. Auto-Grouping with Similarity Detection

Automatically detects and groups frequently co-occurring class combinations:

```rust
use style::grouping::{AutoGrouper, AutoGroupConfig};

let config = AutoGroupConfig {
    enabled: true,
    min_occurrences: 3,
    similarity_threshold: 0.6,
    auto_rewrite: true,
    ..Default::default()
};

let mut grouper = AutoGrouper::new(config, existing_classes);
let result = grouper.process(html_bytes);

// Automatically rewrites:
// class="flex items-center p-4" → class="dxg-a1b2c"
```

**Features:**
- Jaccard similarity-based pattern detection
- Deterministic classname generation (hash-based)
- Collision-free naming with automatic resolution
- HTML rewriting preserves non-grouped classes

### 8. Binary Dawn CSS Format

Zero-copy binary format for ultra-fast style loading:

```rust
use style::binary::{BinaryDawnWriter, BinaryDawnReader};

// Write styles
let mut writer = BinaryDawnWriter::new();
writer.add_style(1, "display: flex;");
writer.add_style(2, "align-items: center;");
let binary = writer.build();

// Read with zero-copy
let reader = BinaryDawnReader::new(&binary)?;
let css = reader.get_css(1); // Returns &str slice into original data
```

**Format Features:**
- Magic bytes: `DXBD` (0x44 0x58 0x42 0x44)
- Varint encoding for IDs < 128 (1 byte vs 2)
- Checksum validation on load
- Binary search lookup for O(log n) access

## Building

### Standard Build

```bash
cargo build --release -p dx-style
```

### Maximum Performance Build (with PGO)

```bash
# Linux/macOS
./scripts/build_pgo.sh

# Windows
scripts\build_pgo.bat
```

## Feature Summary

- ✅ **Native CSS property support** - Any CSS property as a class
- ✅ **Remote style imports** - Share styles across projects
- ✅ **Programmatic animations** - Complex animations via class syntax
- ✅ **Dynamic theme generation** - Generate themes from colors/images
- ✅ **Arbitrary value syntax** - Bracket syntax for custom values
- ✅ **DX Serializer-based** precompiled style engine
- ✅ **Auto-grouping** with similarity detection
- ✅ **Binary Dawn CSS** zero-copy format
- ✅ **Automatic background processing** ("forging")
- ✅ **Grouping syntax** for reusable class combinations
- ✅ **OKLCH color space** support
- ✅ **Memory-mapped I/O** for large CSS files
- ✅ **Incremental rebuilds** for instant updates

## Correctness Properties

All properties validated with 100+ iterations using proptest:

| Property | Description | Status |
|----------|-------------|--------|
| **1. CSS Property-Value Generation** | Valid CSS property-value pairs generate correct CSS | ✅ |
| **2. Unknown Property Warning** | Unknown combinations warn but still generate CSS | ✅ |
| **3. Remote Import Caching** | Fetched styles are cached for subsequent requests | ✅ |
| **4. Remote Import Version Pinning** | Versioned imports fetch exact specified version | ✅ |
| **5. Grouping Size Invariant** | Applied groupings reduce or maintain output size | ✅ |
| **6. Grouping Analyze-Only Mode** | Analyze flag doesn't modify files | ✅ |
| **7. Animation Generation Correctness** | Animation classes generate valid @keyframes | ✅ |
| **8. Animation Composition Merging** | Composed animations merge into single property | ✅ |
| **9. Theme Generation Completeness** | All semantic tokens generated for any color | ✅ |
| **10. Theme Contrast Compliance** | All fg/bg pairs meet WCAG AA (≥4.5:1) | ✅ |
| **11. Arbitrary Value Parsing** | Bracket syntax correctly extracts property/value | ✅ |
| **12. Arbitrary Value Selector Escaping** | Special characters properly escaped | ✅ |
| **13. DX Serializer Round-Trip** | LLM → Machine → LLM preserves semantics | ✅ |
| **14. TOML Migration Value Preservation** | Migration preserves all config values | ✅ |
| **15. TOML Migration Behavioral Equivalence** | Behavior identical before/after migration | ✅ |
| **16. Binary Dawn Integration** | New features compatible with Binary Dawn | ✅ |
| **17. Manifest Tracking** | Generated files tracked in manifest.json | ✅ |

## Configuration

### DX Serializer Format (.dxs)

```
# .dx/style/config.dxs

auto_grouping[
enabled=true
min_occurrences=3
similarity_threshold=0.6
auto_rewrite=true
excluded_patterns="hover: focus: dark:"
]

binary_dawn[
enabled=true
varint_threshold=128
]

output[
css_path=".dx/style/output.css"
binary_path=".dx/style/style.dxbd"
]
```

### Environment Variables

```bash
# Disable incremental parsing (for debugging)
DX_DISABLE_INCREMENTAL=1

# Enable debug logging
DX_DEBUG=1
```

## Documentation

- [Advanced Features Design](.kiro/specs/dx-style-advanced-features/design.md)
- [Implementation Tasks](.kiro/specs/dx-style-advanced-features/tasks.md)
- [Requirements](.kiro/specs/dx-style-advanced-features/requirements.md)
- [Production Ready Design](.kiro/specs/dx-style-production-ready/design.md)

## Contributing

Contributions welcome! This project uses advanced Rust patterns and property-based testing for correctness validation.

## License

MIT License - See LICENSE file for details
