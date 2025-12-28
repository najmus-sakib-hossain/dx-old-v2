# dx-icon

A high-performance icon library for Rust with 225+ icon sets and 297,000+ icons, powered by DX Serializer for efficient binary storage.

## Features

- **Massive Icon Collection**: Access 225 icon sets with over 297,000 icons including Material Design, Heroicons, Font Awesome, Lucide, and many more
- **SVGL Brand Icons**: 912 high-quality brand/logo SVG icons
- **Framework Components**: Generate ready-to-use components for React, Vue, Svelte, Solid, Qwik, and Astro
- **Efficient Storage**: DX Serializer format provides ~4.7% size reduction compared to JSON
- **Fast Lookups**: O(1) icon retrieval by prefix and ID
- **Search**: Full-text search across all icons and icon sets
- **Zero Runtime Dependencies**: All icons are embedded at compile time

## Quick Start

```rust
use dx_icon::{icons, Icon};

fn main() {
    // Initialize the icon reader
    let mut reader = icons();

    // Get a specific icon
    if let Some(icon) = reader.get("heroicons", "home") {
        // Generate SVG
        let svg = icon.to_svg(24);
        println!("{}", svg);

        // Generate React component
        let react = icon.to_react("HomeIcon", true);
        println!("{}", react);
    }

    // Search for icons
    let results = reader.search("arrow");
    for (prefix, icon) in results.iter().take(5) {
        println!("{}:{}", prefix, icon.id);
    }
}
```

## API Reference

### IconReader

The primary API for accessing icon sets.

```rust
use dx_icon::icons;

let mut reader = icons();

// Statistics
println!("Total sets: {}", reader.total_sets());   // 225
println!("Total icons: {}", reader.total_icons()); // 297,030

// Get a specific icon by prefix and ID
let icon = reader.get("mdi", "home");

// Get a full icon set
let set = reader.get_set("heroicons");

// List all available icon sets
let sets = reader.list_sets();

// Search across all icons
let results = reader.search("user");

// Search within a specific set
let results = reader.search_in_set("heroicons", "arrow");
```

### SvglReader

Access SVGL brand/logo icons.

```rust
use dx_icon::svgl;

let mut reader = svgl();

// Get a brand icon
let icon = reader.get("react");

// List all brand icons
let icons = reader.list_icons();

// Search brand icons
let results = reader.search("google");
```

### Icon

Represents a single icon with methods for component generation.

```rust
use dx_icon::Icon;

let icon = Icon {
    id: "star".to_string(),
    body: r#"<path d="M12 2l3.09 6.26L22 9.27l-5 4.87..."/>"#.to_string(),
    width: Some(24),
    height: Some(24),
};

// Generate SVG
let svg = icon.to_svg(24);

// Generate framework components
let react = icon.to_react("StarIcon", true);      // TypeScript
let react_js = icon.to_react("StarIcon", false);  // JavaScript
let vue = icon.to_vue(true);                       // TypeScript
let svelte = icon.to_svelte();
let solid = icon.to_solid("StarIcon");
let qwik = icon.to_qwik("StarIcon");
let astro = icon.to_astro();
```

## Framework Component Generation

### React (TypeScript)

```typescript
import type { SVGProps } from 'react';

export function HomeIcon(props: SVGProps<SVGSVGElement>) {
  return (
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" {...props}>
      <path d="M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z"/>
    </svg>
  );
}

export default HomeIcon;
```

### Vue (SFC)

```vue
<template>
  <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" v-bind="$attrs">
    <path d="M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z"/>
  </svg>
</template>

<script setup lang="ts">
defineOptions({ inheritAttrs: false });
</script>
```

### Svelte

```svelte
<script>
  // Props are spread via $restProps
</script>

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" {...$restProps}>
  <path d="M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z"/>
</svg>
```

### Solid

```typescript
import type { JSX } from 'solid-js';

export function HomeIcon(props: JSX.IntrinsicElements['svg']) {
  return (
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" {...props}>
      <path d="M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z"/>
    </svg>
  );
}

export default HomeIcon;
```

### Qwik

```typescript
import type { QwikIntrinsicElements } from '@builder.io/qwik';

export function HomeIcon(props: QwikIntrinsicElements['svg'], key: string) {
  return (
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" {...props} key={key}>
      <path d="M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z"/>
    </svg>
  );
}

export default HomeIcon;
```

### Astro

```astro
---
const props = Astro.props;
---

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" {...Astro.props}>
  <path d="M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z"/>
</svg>
```

## Available Icon Sets

The library includes 225 icon sets. Here are some popular ones:

| Prefix | Name | Icons |
|--------|------|-------|
| `mdi` | Material Design Icons | 7,638 |
| `heroicons` | Heroicons | 1,288 |
| `lucide` | Lucide | 1,691 |
| `fa6-solid` | Font Awesome 6 Solid | 1,407 |
| `tabler` | Tabler Icons | 6,011 |
| `fluent` | Fluent UI Icons | 19,118 |
| `material-symbols` | Material Symbols | 15,844 |
| `ph` | Phosphor Icons | 9,161 |
| `ri` | Remix Icons | 3,135 |
| `carbon` | Carbon Icons | 2,535 |

Use `reader.list_sets()` to get the complete list.

## DX Serializer Integration

This crate uses DX Serializer for efficient icon storage. The format provides:

- **LLM Format**: Human-readable text format for debugging
- **Machine Format**: Compact binary format for production
- **~4.7% Size Reduction**: Compared to equivalent JSON

### Advanced: Direct DX Format Access

```rust
use dx_icon::{iconset_to_llm, iconset_to_machine, llm_to_iconset, machine_to_iconset};
use dx_icon::{IconSet, IconSetInfo, Icon};

// Create an icon set
let iconset = IconSet {
    prefix: "custom".to_string(),
    info: IconSetInfo {
        name: "Custom Icons".to_string(),
        total: 1,
        version: Some("1.0.0".to_string()),
        author: None,
        license: None,
        height: 24,
        samples: vec![],
        category: None,
        palette: false,
    },
    icons: vec![Icon {
        id: "star".to_string(),
        body: r#"<path d="M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z"/>"#.to_string(),
        width: Some(24),
        height: Some(24),
    }],
};

// Serialize to DX LLM format (text)
let llm = iconset_to_llm(&iconset).unwrap();

// Serialize to DX Machine format (binary)
let machine = iconset_to_machine(&iconset).unwrap();

// Deserialize back
let restored = llm_to_iconset(&llm).unwrap();
```

## Performance

- **Build Time**: Icons are processed and embedded during compilation
- **Runtime**: O(1) lookups via HashMap indexing
- **Memory**: Lazy loading of icon sets on first access
- **Size**: ~4.7% smaller than JSON equivalent

## Examples

Run the examples to see the library in action:

```bash
# Icon sets usage
cargo run --package dx-icon --example iconsets_usage

# Framework component generation
cargo run --package dx-icon --example framework_usage
```

## License

This crate is part of the DX project. Individual icon sets retain their original licenses.
