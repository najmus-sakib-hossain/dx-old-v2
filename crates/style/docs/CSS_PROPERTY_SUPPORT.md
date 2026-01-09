# Native CSS Property Support

## Overview

dx-style supports using any CSS property directly as a class name without brackets. This provides the full power of CSS with the convenience of utility classes.

## Basic Usage

### Property-Value Patterns

Use CSS properties directly with their values separated by a dash:

```html
<!-- Layout -->
<div class="display-flex flex-direction-column justify-content-center">
  Content
</div>

<!-- Typography -->
<p class="font-weight-bold text-align-center text-transform-uppercase">
  Styled text
</p>

<!-- Colors -->
<div class="background-color-blue color-white">
  Colored content
</div>
```

### Numeric Values with Units

Specify numeric values with their units:

```html
<!-- Pixels -->
<div class="width-100px height-50px margin-10px padding-20px">
  Pixel values
</div>

<!-- Rem units -->
<div class="font-size-1rem line-height-1.5rem gap-2rem">
  Rem values
</div>

<!-- Viewport units -->
<div class="width-100vw height-100vh min-height-50vh">
  Viewport units
</div>

<!-- Percentages -->
<div class="width-50% max-width-100%">
  Percentage values
</div>

<!-- Em units -->
<div class="padding-1em margin-0.5em">
  Em values
</div>
```

### CSS Custom Properties

Define and use CSS custom properties:

```html
<!-- Define custom properties -->
<div class="--primary-color-blue --spacing-large --border-radius-8px">
  Custom properties
</div>

<!-- Use in other contexts -->
<style>
  .component {
    color: var(--primary-color);
    padding: var(--spacing);
    border-radius: var(--border-radius);
  }
</style>
```

## Supported Properties

### Layout Properties

| Class Pattern | CSS Output |
|--------------|------------|
| `display-flex` | `display: flex` |
| `display-grid` | `display: grid` |
| `display-block` | `display: block` |
| `display-inline` | `display: inline` |
| `display-none` | `display: none` |
| `flex-direction-row` | `flex-direction: row` |
| `flex-direction-column` | `flex-direction: column` |
| `justify-content-center` | `justify-content: center` |
| `justify-content-space-between` | `justify-content: space-between` |
| `align-items-center` | `align-items: center` |
| `align-items-stretch` | `align-items: stretch` |
| `flex-wrap-wrap` | `flex-wrap: wrap` |
| `position-relative` | `position: relative` |
| `position-absolute` | `position: absolute` |
| `position-fixed` | `position: fixed` |

### Sizing Properties

| Class Pattern | CSS Output |
|--------------|------------|
| `width-100px` | `width: 100px` |
| `height-50vh` | `height: 50vh` |
| `min-width-200px` | `min-width: 200px` |
| `max-width-100%` | `max-width: 100%` |
| `min-height-100vh` | `min-height: 100vh` |
| `max-height-500px` | `max-height: 500px` |

### Spacing Properties

| Class Pattern | CSS Output |
|--------------|------------|
| `margin-10px` | `margin: 10px` |
| `margin-top-20px` | `margin-top: 20px` |
| `padding-1rem` | `padding: 1rem` |
| `padding-left-2em` | `padding-left: 2em` |
| `gap-16px` | `gap: 16px` |
| `row-gap-10px` | `row-gap: 10px` |
| `column-gap-20px` | `column-gap: 20px` |

### Typography Properties

| Class Pattern | CSS Output |
|--------------|------------|
| `font-size-16px` | `font-size: 16px` |
| `font-weight-bold` | `font-weight: bold` |
| `font-weight-700` | `font-weight: 700` |
| `line-height-1.5` | `line-height: 1.5` |
| `text-align-center` | `text-align: center` |
| `text-transform-uppercase` | `text-transform: uppercase` |
| `letter-spacing-0.05em` | `letter-spacing: 0.05em` |
| `white-space-nowrap` | `white-space: nowrap` |

### Color Properties

| Class Pattern | CSS Output |
|--------------|------------|
| `color-red` | `color: red` |
| `background-color-blue` | `background-color: blue` |
| `border-color-gray` | `border-color: gray` |
| `outline-color-black` | `outline-color: black` |

### Border Properties

| Class Pattern | CSS Output |
|--------------|------------|
| `border-radius-8px` | `border-radius: 8px` |
| `border-width-1px` | `border-width: 1px` |
| `border-style-solid` | `border-style: solid` |
| `border-top-width-2px` | `border-top-width: 2px` |

### Effects Properties

| Class Pattern | CSS Output |
|--------------|------------|
| `opacity-0.5` | `opacity: 0.5` |
| `box-shadow-none` | `box-shadow: none` |
| `cursor-pointer` | `cursor: pointer` |
| `pointer-events-none` | `pointer-events: none` |
| `overflow-hidden` | `overflow: hidden` |
| `overflow-x-auto` | `overflow-x: auto` |

### Transform Properties

| Class Pattern | CSS Output |
|--------------|------------|
| `transform-none` | `transform: none` |
| `rotate-45deg` | `rotate: 45deg` |
| `scale-1.5` | `scale: 1.5` |

### Transition Properties

| Class Pattern | CSS Output |
|--------------|------------|
| `transition-all` | `transition: all` |
| `transition-duration-300ms` | `transition-duration: 300ms` |
| `transition-timing-function-ease` | `transition-timing-function: ease` |

## Unknown Property Handling

When an unknown property-value combination is used, dx-style:

1. Emits a warning to the console
2. Still generates the CSS (fail-open behavior)

```html
<!-- This will generate CSS but emit a warning -->
<div class="unknown-property-value">
  Content
</div>
```

Console output:
```
Warning: Unknown CSS property-value combination: 'unknown-property-value'
```

## CSS Property Registry

The CSS Property Registry is stored in DX Serializer format:

- Source: `.dx/style/css-properties.dxs`
- Machine format: `.dx/serializer/css-properties.machine`
- Human format: `.dx/serializer/css-properties.human`

### Registry Structure

```
properties(name category accepts_numeric)[
display layout -
flex-direction layout -
width sizing +
height sizing +
padding spacing +
margin spacing +
font-size typography +
color typography -
]

values(property values)[
display "block flex grid inline inline-block none"
flex-direction "row row-reverse column column-reverse"
]

units(property units)[
width "px rem em % vw vh"
height "px rem em % vw vh"
padding "px rem em"
margin "px rem em"
font-size "px rem em"
]
```

## Performance

- Registry lookup: < 1 microsecond
- Loaded from binary format at startup
- Hash-based property matching for O(1) lookups

## Best Practices

1. **Use semantic classes when possible** - For common patterns, use semantic utility classes
2. **Reserve for edge cases** - Use native CSS properties for values not covered by utilities
3. **Combine with arbitrary values** - For complex values, use bracket syntax: `w-[calc(100%-20px)]`
4. **Check warnings** - Review console warnings for typos or unsupported combinations

## Related Documentation

- [Arbitrary Value Syntax](./ARBITRARY_VALUES.md)
- [Theme Generation](./THEME_GENERATION.md)
- [Animation System](./ANIMATION_SYSTEM.md)
