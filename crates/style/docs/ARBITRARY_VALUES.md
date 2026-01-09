# Arbitrary Value Syntax

## Overview

dx-style supports bracket syntax for arbitrary CSS values, providing escape hatches when predefined utility classes don't meet your needs. This is similar to Tailwind CSS's arbitrary value syntax.

## Basic Syntax

```html
<div class="prefix-[value]">
  Content
</div>
```

- **prefix**: Maps to a CSS property (e.g., `w` → `width`)
- **value**: Any valid CSS value

## Common Examples

### Sizing

```html
<!-- Width -->
<div class="w-[100px]">100 pixels wide</div>
<div class="w-[50vw]">50% viewport width</div>
<div class="w-[calc(100%-20px)]">Calculated width</div>

<!-- Height -->
<div class="h-[200px]">200 pixels tall</div>
<div class="h-[100vh]">Full viewport height</div>
<div class="h-[calc(100vh-60px)]">Viewport minus header</div>

<!-- Min/Max -->
<div class="min-w-[300px]">Minimum 300px wide</div>
<div class="max-w-[1200px]">Maximum 1200px wide</div>
<div class="min-h-[50vh]">Minimum 50% viewport height</div>
<div class="max-h-[500px]">Maximum 500px tall</div>
```

### Spacing

```html
<!-- Padding -->
<div class="p-[20px]">20px padding all sides</div>
<div class="px-[1.5rem]">1.5rem horizontal padding</div>
<div class="py-[2em]">2em vertical padding</div>
<div class="pt-[10px]">10px top padding</div>
<div class="pr-[15px]">15px right padding</div>
<div class="pb-[20px]">20px bottom padding</div>
<div class="pl-[25px]">25px left padding</div>

<!-- Margin -->
<div class="m-[auto]">Auto margin</div>
<div class="mx-[auto]">Centered horizontally</div>
<div class="my-[2rem]">2rem vertical margin</div>
<div class="mt-[10px]">10px top margin</div>
<div class="mr-[-5px]">Negative right margin</div>
<div class="mb-[1.5em]">1.5em bottom margin</div>
<div class="ml-[auto]">Auto left margin</div>
```

### Colors

```html
<!-- Hex colors -->
<div class="bg-[#ff5500]">Orange background</div>
<div class="text-[#333333]">Dark gray text</div>
<div class="border-[#e0e0e0]">Light gray border</div>

<!-- RGB/RGBA -->
<div class="bg-[rgb(255,100,50)]">RGB background</div>
<div class="bg-[rgba(0,0,0,0.5)]">Semi-transparent black</div>

<!-- HSL/HSLA -->
<div class="bg-[hsl(200,100%,50%)]">HSL blue</div>
<div class="bg-[hsla(200,100%,50%,0.8)]">Semi-transparent HSL</div>

<!-- OKLCH -->
<div class="bg-[oklch(0.7,0.15,200)]">OKLCH color</div>

<!-- CSS variables -->
<div class="bg-[var(--brand-color)]">CSS variable</div>
```

### CSS Functions

```html
<!-- calc() -->
<div class="w-[calc(100%-40px)]">Calculated width</div>
<div class="h-[calc(100vh-80px)]">Viewport minus header/footer</div>
<div class="p-[calc(1rem+5px)]">Calculated padding</div>

<!-- Gradients (use underscores for spaces) -->
<div class="bg-[linear-gradient(to_right,red,blue)]">
  Horizontal gradient
</div>
<div class="bg-[linear-gradient(45deg,#ff0000,#0000ff)]">
  Angled gradient
</div>
<div class="bg-[radial-gradient(circle,white,black)]">
  Radial gradient
</div>

<!-- clamp() -->
<div class="w-[clamp(200px,50%,800px)]">Responsive width</div>
<div class="text-size-[clamp(1rem,2vw,2rem)]">Fluid typography</div>

<!-- min()/max() -->
<div class="w-[min(100%,600px)]">Minimum of 100% or 600px</div>
<div class="h-[max(200px,20vh)]">Maximum of 200px or 20vh</div>
```

### Position

```html
<!-- Inset -->
<div class="top-[10px]">10px from top</div>
<div class="right-[20px]">20px from right</div>
<div class="bottom-[30px]">30px from bottom</div>
<div class="left-[40px]">40px from left</div>
<div class="inset-[10px]">10px inset all sides</div>
<div class="inset-x-[20px]">20px horizontal inset</div>
<div class="inset-y-[30px]">30px vertical inset</div>
```

### Layout

```html
<!-- Gap -->
<div class="gap-[20px]">20px gap</div>
<div class="gap-x-[10px]">10px column gap</div>
<div class="gap-y-[15px]">15px row gap</div>

<!-- Flex -->
<div class="basis-[200px]">200px flex basis</div>
<div class="grow-[2]">Flex grow 2</div>
<div class="shrink-[0]">No shrink</div>
<div class="order-[3]">Order 3</div>

<!-- Z-index -->
<div class="z-[100]">Z-index 100</div>
<div class="z-[-1]">Z-index -1</div>
```

### Grid

```html
<!-- Template columns -->
<div class="cols-[repeat(3,1fr)]">3 equal columns</div>
<div class="cols-[200px_1fr_200px]">Fixed-fluid-fixed</div>
<div class="cols-[minmax(200px,1fr)_2fr]">Responsive columns</div>

<!-- Template rows -->
<div class="rows-[auto_1fr_auto]">Header-content-footer</div>
<div class="rows-[repeat(3,100px)]">3 fixed rows</div>

<!-- Grid placement -->
<div class="col-[span_2]">Span 2 columns</div>
<div class="row-[1/3]">Row 1 to 3</div>
<div class="col-start-[2]">Start at column 2</div>
<div class="col-end-[4]">End at column 4</div>
```

### Effects

```html
<!-- Opacity -->
<div class="opacity-[0.75]">75% opacity</div>

<!-- Border radius -->
<div class="rounded-[20px]">20px border radius</div>
<div class="rounded-[50%]">Circular</div>

<!-- Border width -->
<div class="border-w-[3px]">3px border</div>
```

### Transform

```html
<!-- Rotate -->
<div class="rotate-[45deg]">Rotated 45 degrees</div>
<div class="rotate-[-15deg]">Rotated -15 degrees</div>

<!-- Scale -->
<div class="scale-[1.5]">Scaled 150%</div>
<div class="scale-[0.8]">Scaled 80%</div>

<!-- Translate -->
<div class="translate-x-[50px]">Translated 50px right</div>
<div class="translate-y-[-20px]">Translated 20px up</div>
```

### Transition

```html
<!-- Duration -->
<div class="duration-[250ms]">250ms transition</div>
<div class="duration-[0.5s]">0.5s transition</div>

<!-- Delay -->
<div class="delay-[100ms]">100ms delay</div>

<!-- Timing function -->
<div class="ease-[cubic-bezier(0.4,0,0.2,1)]">Custom easing</div>
```

## Underscore to Space Conversion

Underscores in arbitrary values are converted to spaces:

```html
<!-- Input -->
<div class="bg-[linear-gradient(to_right,_red,_blue)]">

<!-- Generated CSS -->
.bg-\[linear-gradient\(to_right\,_red\,_blue\)\] {
  background: linear-gradient(to right, red, blue);
}
```

This is useful for:
- CSS functions with multiple arguments
- Font families with spaces
- Complex values

## Selector Escaping

Special characters in class names are automatically escaped:

| Character | Escaped |
|-----------|---------|
| `[` | `\[` |
| `]` | `\]` |
| `(` | `\(` |
| `)` | `\)` |
| `%` | `\%` |
| `/` | `\/` |
| `:` | `\:` |
| `#` | `\#` |
| `,` | `\,` |
| `+` | `\+` |
| `>` | `\>` |
| `~` | `\~` |
| `.` | `\.` |
| ` ` | `\ ` |

Example:
```html
<!-- Input -->
<div class="w-[calc(100%-20px)]">

<!-- Generated selector -->
.w-\[calc\(100\%-20px\)\] {
  width: calc(100%-20px);
}
```

## Supported Prefixes

### Sizing Prefixes

| Prefix | CSS Property |
|--------|--------------|
| `w` | `width` |
| `h` | `height` |
| `min-w` | `min-width` |
| `min-h` | `min-height` |
| `max-w` | `max-width` |
| `max-h` | `max-height` |
| `size` | `width` (also sets height) |

### Spacing Prefixes

| Prefix | CSS Property |
|--------|--------------|
| `p` | `padding` |
| `px` | `padding-inline` |
| `py` | `padding-block` |
| `pt` | `padding-top` |
| `pr` | `padding-right` |
| `pb` | `padding-bottom` |
| `pl` | `padding-left` |
| `m` | `margin` |
| `mx` | `margin-inline` |
| `my` | `margin-block` |
| `mt` | `margin-top` |
| `mr` | `margin-right` |
| `mb` | `margin-bottom` |
| `ml` | `margin-left` |

### Position Prefixes

| Prefix | CSS Property |
|--------|--------------|
| `top` | `top` |
| `right` | `right` |
| `bottom` | `bottom` |
| `left` | `left` |
| `inset` | `inset` |
| `inset-x` | `inset-inline` |
| `inset-y` | `inset-block` |

### Color Prefixes

| Prefix | CSS Property |
|--------|--------------|
| `bg` | `background` |
| `text` | `color` |
| `border` | `border-color` |
| `outline` | `outline-color` |
| `ring` | `--tw-ring-color` |
| `shadow` | `--tw-shadow-color` |
| `accent` | `accent-color` |
| `caret` | `caret-color` |
| `fill` | `fill` |
| `stroke` | `stroke` |

### Layout Prefixes

| Prefix | CSS Property |
|--------|--------------|
| `gap` | `gap` |
| `gap-x` | `column-gap` |
| `gap-y` | `row-gap` |
| `basis` | `flex-basis` |
| `grow` | `flex-grow` |
| `shrink` | `flex-shrink` |
| `order` | `order` |
| `z` | `z-index` |

### Grid Prefixes

| Prefix | CSS Property |
|--------|--------------|
| `cols` | `grid-template-columns` |
| `rows` | `grid-template-rows` |
| `col` | `grid-column` |
| `row` | `grid-row` |
| `col-start` | `grid-column-start` |
| `col-end` | `grid-column-end` |
| `row-start` | `grid-row-start` |
| `row-end` | `grid-row-end` |

### Effect Prefixes

| Prefix | CSS Property |
|--------|--------------|
| `opacity` | `opacity` |
| `rounded` | `border-radius` |
| `border-w` | `border-width` |
| `blur` | `filter` |
| `brightness` | `filter` |
| `contrast` | `filter` |

### Transform Prefixes

| Prefix | CSS Property |
|--------|--------------|
| `rotate` | `rotate` |
| `scale` | `scale` |
| `translate-x` | `--tw-translate-x` |
| `translate-y` | `--tw-translate-y` |
| `skew-x` | `--tw-skew-x` |
| `skew-y` | `--tw-skew-y` |

### Transition Prefixes

| Prefix | CSS Property |
|--------|--------------|
| `duration` | `transition-duration` |
| `delay` | `transition-delay` |
| `ease` | `transition-timing-function` |

## Validation

### Valid Values

The parser validates:
- Balanced parentheses
- Balanced brackets
- Non-empty values

### Invalid Values

Invalid values emit a warning and are skipped:

```html
<!-- Unbalanced parentheses - will warn and skip -->
<div class="w-[calc(100%]">

<!-- Empty value - will skip -->
<div class="w-[]">
```

Console output:
```
Warning: Invalid CSS value in 'w-[calc(100%]': unbalanced parentheses
```

## API Usage

### Parsing Arbitrary Values

```rust
use style::parser::arbitrary::ArbitraryValueParser;

let mut parser = ArbitraryValueParser::new();

if let Some(arb) = parser.parse("w-[calc(100%-20px)]") {
    println!("Property: {}", arb.property);  // "width"
    println!("Value: {}", arb.value);        // "calc(100%-20px)"
    println!("Original: {}", arb.original);  // "w-[calc(100%-20px)]"
}

// Check for warnings
for warning in parser.warnings() {
    println!("Warning: {} - {}", warning.class_name, warning.message);
}
```

### Generating CSS

```rust
use style::parser::arbitrary::{ArbitraryValueParser, ArbitraryValue};

let arb = ArbitraryValue {
    property: "width".to_string(),
    value: "calc(100% - 20px)".to_string(),
    original: "w-[calc(100%_-_20px)]".to_string(),
};

let css = ArbitraryValueParser::generate_css(&arb);
println!("{}", css);  // "width: calc(100% - 20px)"
```

### Escaping Selectors

```rust
use style::parser::arbitrary::ArbitraryValueParser;

let escaped = ArbitraryValueParser::escape_selector("w-[calc(100%-20px)]");
println!("{}", escaped);  // "w-\[calc\(100\%-20px\)\]"
```

## Best Practices

1. **Use utilities first** - Only use arbitrary values when utilities don't exist
2. **Extract repeated values** - Create custom utilities for frequently used arbitrary values
3. **Document complex values** - Add comments for non-obvious calculations
4. **Test responsiveness** - Ensure arbitrary values work across screen sizes
5. **Validate CSS** - Check that generated CSS is valid

## Related Documentation

- [CSS Property Support](./CSS_PROPERTY_SUPPORT.md)
- [Animation System](./ANIMATION_SYSTEM.md)
- [Theme Generation](./THEME_GENERATION.md)
