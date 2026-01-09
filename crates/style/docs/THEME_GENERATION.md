# Dynamic Theme Generation

## Overview

dx-style includes a powerful theme generator that creates complete color themes from a single source color or image. Generated themes are compatible with shadcn-ui and include both light and dark mode variants.

## Quick Start

### Generate from Color

```rust
use style::theme::ThemeGenerator;
use style::core::color::color::Argb;

// Create generator
let generator = ThemeGenerator::new();

// Generate from ARGB color
let color = Argb::new(255, 103, 80, 164); // Purple
let theme = generator.from_color(color);

// Output as CSS
let css = generator.to_css(&theme);
println!("{}", css);
```

### Generate from Hex

```rust
let generator = ThemeGenerator::new();

// From hex string (with or without #)
let theme = generator.from_hex("#6750A4")?;
// or
let theme = generator.from_hex("FF5733")?;
```

### Generate from Image

```rust
let generator = ThemeGenerator::new();

// Read image bytes
let image_bytes = std::fs::read("brand-logo.png")?;

// Extract dominant color and generate theme
let theme = generator.from_image(&image_bytes)?;
```

## Output Formats

### CSS Custom Properties

```rust
let css = generator.to_css(&theme);
```

Output:
```css
:root {
  --background: oklch(0.99 0.00 0);
  --foreground: oklch(0.15 0.02 280);
  --card: oklch(0.98 0.00 0);
  --card-foreground: oklch(0.15 0.02 280);
  --popover: oklch(0.98 0.00 0);
  --popover-foreground: oklch(0.15 0.02 280);
  --primary: oklch(0.55 0.15 280);
  --primary-foreground: oklch(0.99 0.00 0);
  --secondary: oklch(0.92 0.03 280);
  --secondary-foreground: oklch(0.25 0.02 280);
  --muted: oklch(0.95 0.01 280);
  --muted-foreground: oklch(0.45 0.02 280);
  --accent: oklch(0.65 0.12 320);
  --accent-foreground: oklch(0.15 0.02 320);
  --destructive: oklch(0.55 0.20 25);
  --destructive-foreground: oklch(0.99 0.00 0);
  --border: oklch(0.85 0.02 280);
  --input: oklch(0.90 0.01 280);
  --ring: oklch(0.55 0.15 280);
  --chart-1: oklch(0.55 0.15 280);
  --chart-2: oklch(0.60 0.10 200);
  --chart-3: oklch(0.65 0.12 320);
  --chart-4: oklch(0.85 0.08 280);
  --chart-5: oklch(0.88 0.06 200);
}

.dark {
  --background: oklch(0.15 0.02 280);
  --foreground: oklch(0.95 0.01 280);
  /* ... dark mode tokens ... */
}
```

### DX Serializer Format

```rust
let dxs = generator.to_dxs(&theme);
```

Output:
```
source=ff6750a4
light[
background="oklch(0.99 0.00 0)"
foreground="oklch(0.15 0.02 280)"
primary="oklch(0.55 0.15 280)"
...
]
dark[
background="oklch(0.15 0.02 280)"
foreground="oklch(0.95 0.01 280)"
primary="oklch(0.75 0.12 280)"
...
]
```

## Generated Tokens

### Semantic Tokens

| Token | Description | Usage |
|-------|-------------|-------|
| `background` | Page background | Main content area |
| `foreground` | Default text color | Body text |
| `card` | Card background | Cards, panels |
| `card-foreground` | Card text | Text on cards |
| `popover` | Popover background | Dropdowns, tooltips |
| `popover-foreground` | Popover text | Text in popovers |
| `primary` | Primary brand color | Buttons, links |
| `primary-foreground` | Text on primary | Button text |
| `secondary` | Secondary color | Secondary buttons |
| `secondary-foreground` | Text on secondary | Secondary button text |
| `muted` | Muted background | Disabled states |
| `muted-foreground` | Muted text | Placeholder text |
| `accent` | Accent color | Highlights |
| `accent-foreground` | Text on accent | Highlighted text |
| `destructive` | Error/danger color | Delete buttons |
| `destructive-foreground` | Text on destructive | Error button text |
| `border` | Border color | Dividers, borders |
| `input` | Input border | Form inputs |
| `ring` | Focus ring | Focus indicators |

### Chart Colors

| Token | Description |
|-------|-------------|
| `chart-1` | Primary chart color |
| `chart-2` | Secondary chart color |
| `chart-3` | Tertiary chart color |
| `chart-4` | Quaternary chart color |
| `chart-5` | Quinary chart color |

## OKLCH Color Space

All colors are output in OKLCH format for perceptual uniformity:

```
oklch(L C H)
```

- **L** (Lightness): 0-1, perceptually uniform
- **C** (Chroma): 0-0.4+, color intensity
- **H** (Hue): 0-360, color angle

### Benefits of OKLCH

1. **Perceptual uniformity** - Equal steps in L appear equally different
2. **Predictable lightening/darkening** - Just adjust L value
3. **Consistent saturation** - C value works across all hues
4. **Modern browser support** - Supported in all modern browsers

## Custom Overrides

### Global Overrides

Apply overrides to both light and dark modes:

```rust
let generator = ThemeGenerator::new()
    .with_override("primary", "oklch(0.5 0.2 280)")
    .with_override("destructive", "oklch(0.5 0.25 25)");

let theme = generator.from_hex("#6750A4")?;
// Both light.primary and dark.primary will be overridden
```

### Mode-Specific Overrides

Override only light or dark mode:

```rust
let generator = ThemeGenerator::new()
    .with_override("light.primary", "oklch(0.6 0.2 280)")
    .with_override("dark.primary", "oklch(0.4 0.2 280)");

let theme = generator.from_hex("#6750A4")?;
```

### Bulk Overrides

```rust
use ahash::AHashMap;

let mut overrides = AHashMap::new();
overrides.insert("primary".to_string(), "oklch(0.5 0.2 280)".to_string());
overrides.insert("secondary".to_string(), "oklch(0.7 0.1 200)".to_string());

let generator = ThemeGenerator::new()
    .with_overrides(overrides);
```

## WCAG Contrast Verification

### Automatic Verification

```rust
let generator = ThemeGenerator::new();
let theme = generator.from_hex("#6750A4")?;

// Check contrast ratios
let issues = generator.verify_contrast(&theme);

for issue in &issues {
    println!(
        "Warning: {}/{} in {} mode has contrast ratio {:.2} (required: {:.1})",
        issue.bg, issue.fg, issue.mode, issue.ratio, issue.required
    );
}
```

### Contrast Requirements

| Pair | Required Ratio | Standard |
|------|----------------|----------|
| background/foreground | ≥4.5:1 | WCAG AA |
| card/card-foreground | ≥4.5:1 | WCAG AA |
| primary/primary-foreground | ≥4.5:1 | WCAG AA |
| secondary/secondary-foreground | ≥4.5:1 | WCAG AA |
| muted/muted-foreground | ≥4.5:1 | WCAG AA |
| accent/accent-foreground | ≥4.5:1 | WCAG AA |
| destructive/destructive-foreground | ≥4.5:1 | WCAG AA |

### Handling Contrast Issues

```rust
let issues = generator.verify_contrast(&theme);

if !issues.is_empty() {
    // Option 1: Adjust source color
    let adjusted_theme = generator.from_hex("#5040A4")?;
    
    // Option 2: Apply manual overrides
    let generator = ThemeGenerator::new()
        .with_override("primary-foreground", "oklch(1.0 0.0 0)");
    
    // Option 3: Accept and document
    println!("Note: {} contrast issues found", issues.len());
}
```

## Integration with shadcn-ui

### Direct Usage

The generated CSS is directly compatible with shadcn-ui:

```tsx
// globals.css
@tailwind base;
@tailwind components;
@tailwind utilities;

/* Paste generated CSS here */
:root {
  --background: oklch(0.99 0.00 0);
  /* ... */
}

.dark {
  --background: oklch(0.15 0.02 280);
  /* ... */
}
```

### With Tailwind Config

```js
// tailwind.config.js
module.exports = {
  theme: {
    extend: {
      colors: {
        background: 'oklch(var(--background))',
        foreground: 'oklch(var(--foreground))',
        primary: {
          DEFAULT: 'oklch(var(--primary))',
          foreground: 'oklch(var(--primary-foreground))',
        },
        // ... other tokens
      },
    },
  },
}
```

## Material Color Utilities

The theme generator uses Material Color Utilities internally:

1. **Source color** → Tonal palette generation
2. **Tonal palette** → Light/dark scheme extraction
3. **Scheme colors** → Semantic token mapping
4. **Token values** → OKLCH conversion

### Color Roles Mapping

| Material Role | Theme Token |
|---------------|-------------|
| primary | primary |
| onPrimary | primary-foreground |
| secondary | secondary |
| onSecondary | secondary-foreground |
| tertiary | accent |
| onTertiary | accent-foreground |
| error | destructive |
| onError | destructive-foreground |
| surface | card |
| onSurface | card-foreground |
| background | background |
| onBackground | foreground |
| surfaceVariant | muted |
| onSurfaceVariant | muted-foreground |
| outline | border |
| outlineVariant | input |

## Common Use Cases

### Brand Theme

```rust
// Extract from brand color
let brand_color = "#FF6B35"; // Orange brand
let theme = generator.from_hex(brand_color)?;
```

### Dark Mode First

```rust
// Generate and use dark mode as default
let theme = generator.from_hex("#1a1a2e")?;
let css = generator.to_css(&theme);

// Swap :root and .dark in CSS output
```

### Multiple Themes

```rust
// Generate multiple themes
let themes = vec![
    ("ocean", "#0077B6"),
    ("forest", "#2D6A4F"),
    ("sunset", "#E76F51"),
];

for (name, color) in themes {
    let theme = generator.from_hex(color)?;
    let css = generator.to_css(&theme);
    std::fs::write(format!("themes/{}.css", name), css)?;
}
```

## API Reference

### ThemeGenerator

```rust
impl ThemeGenerator {
    fn new() -> Self;
    fn with_override(self, token: &str, value: &str) -> Self;
    fn with_overrides(self, overrides: AHashMap<String, String>) -> Self;
    fn from_color(&self, color: Argb) -> GeneratedTheme;
    fn from_hex(&self, hex: &str) -> Result<GeneratedTheme, ThemeError>;
    fn from_image(&self, bytes: &[u8]) -> Result<GeneratedTheme, ThemeError>;
    fn to_css(&self, theme: &GeneratedTheme) -> String;
    fn to_dxs(&self, theme: &GeneratedTheme) -> String;
    fn verify_contrast(&self, theme: &GeneratedTheme) -> Vec<ContrastIssue>;
    fn token_names() -> Vec<&'static str>;
}
```

### GeneratedTheme

```rust
pub struct GeneratedTheme {
    pub source: Argb,
    pub light: ThemeTokens,
    pub dark: ThemeTokens,
    pub overrides: AHashMap<String, String>,
}
```

### ThemeTokens

```rust
pub struct ThemeTokens {
    pub background: String,
    pub foreground: String,
    pub card: String,
    pub card_foreground: String,
    pub popover: String,
    pub popover_foreground: String,
    pub primary: String,
    pub primary_foreground: String,
    pub secondary: String,
    pub secondary_foreground: String,
    pub muted: String,
    pub muted_foreground: String,
    pub accent: String,
    pub accent_foreground: String,
    pub destructive: String,
    pub destructive_foreground: String,
    pub border: String,
    pub input: String,
    pub ring: String,
    pub chart_1: String,
    pub chart_2: String,
    pub chart_3: String,
    pub chart_4: String,
    pub chart_5: String,
}
```

## Related Documentation

- [CSS Property Support](./CSS_PROPERTY_SUPPORT.md)
- [Animation System](./ANIMATION_SYSTEM.md)
- [Remote Imports](./REMOTE_IMPORTS.md)
