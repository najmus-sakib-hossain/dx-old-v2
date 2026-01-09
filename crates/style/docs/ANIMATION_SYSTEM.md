# Programmatic Animation System

## Overview

dx-style provides a powerful animation system that enables creating complex animations using intuitive class syntax, similar to framer-motion but without JavaScript.

## Basic Usage

### Simple Animations

```html
<!-- Fade animations -->
<div class="animate-fade-in">Fades in</div>
<div class="animate-fade-out">Fades out</div>

<!-- Slide animations -->
<div class="animate-slide-up">Slides up</div>
<div class="animate-slide-down">Slides down</div>
<div class="animate-slide-left">Slides left</div>
<div class="animate-slide-right">Slides right</div>

<!-- Scale animations -->
<div class="animate-scale-in">Scales in</div>
<div class="animate-scale-out">Scales out</div>

<!-- Effect animations -->
<div class="animate-bounce">Bounces</div>
<div class="animate-pulse">Pulses</div>
<div class="animate-spin">Spins</div>
<div class="animate-shake">Shakes</div>
<div class="animate-ping">Pings</div>
```

## Animation Parameters

### Duration

Specify animation duration:

```html
<!-- Milliseconds -->
<div class="animate-fade-in-300ms">300ms</div>
<div class="animate-fade-in-500ms">500ms</div>
<div class="animate-fade-in-1000ms">1 second</div>

<!-- Seconds -->
<div class="animate-fade-in-1s">1 second</div>
<div class="animate-fade-in-2s">2 seconds</div>

<!-- Numeric (defaults to ms) -->
<div class="animate-fade-in-750">750ms</div>
```

### Delay

Add animation delay:

```html
<!-- Delay before animation starts -->
<div class="animate-fade-in-delay-200ms">200ms delay</div>
<div class="animate-fade-in-500ms-delay-100ms">500ms duration, 100ms delay</div>
<div class="animate-slide-up-delay-500ms">Half second delay</div>
```

### Easing Functions

Control animation timing:

```html
<!-- Standard easing -->
<div class="animate-fade-in-ease-in">Ease in</div>
<div class="animate-fade-in-ease-out">Ease out</div>
<div class="animate-fade-in-ease-in-out">Ease in-out</div>
<div class="animate-fade-in-linear">Linear</div>

<!-- Combined with duration -->
<div class="animate-slide-up-500ms-ease-out">500ms ease-out</div>
<div class="animate-bounce-1s-ease-in-out">1s ease-in-out</div>
```

### Iteration Count

Control how many times animation plays:

```html
<!-- Infinite loop -->
<div class="animate-spin-infinite">Spins forever</div>
<div class="animate-pulse-infinite">Pulses forever</div>

<!-- Specific count -->
<div class="animate-bounce-2">Bounces twice</div>
<div class="animate-shake-3">Shakes 3 times</div>
```

### Direction

Control animation direction:

```html
<!-- Normal (default) -->
<div class="animate-fade-in-normal">Normal direction</div>

<!-- Reverse -->
<div class="animate-fade-in-reverse">Plays in reverse</div>

<!-- Alternate -->
<div class="animate-bounce-infinite-alternate">Alternates direction</div>

<!-- Alternate reverse -->
<div class="animate-pulse-infinite-alternate-reverse">Starts reversed, alternates</div>
```

### Fill Mode

Control element state before/after animation:

```html
<!-- Forwards - keeps final state -->
<div class="animate-fade-in-forwards">Stays visible</div>

<!-- Backwards - applies initial state during delay -->
<div class="animate-fade-in-delay-500ms-backwards">Hidden during delay</div>

<!-- Both -->
<div class="animate-slide-up-both">Both behaviors</div>

<!-- None (default) -->
<div class="animate-fade-in-none">Resets after animation</div>
```

## Animation Composition

Combine multiple animations with `+`:

```html
<!-- Fade + Slide -->
<div class="animate-fade-in+slide-up">Fades and slides up</div>

<!-- Multiple combinations -->
<div class="animate-fade-in+scale-in">Fades and scales</div>
<div class="animate-slide-left+fade-in">Slides left and fades</div>

<!-- With parameters -->
<div class="animate-fade-in+slide-up-500ms-ease-out">
  Combined with timing
</div>
```

### How Composition Works

When animations are composed:

1. Keyframes are merged at matching percentages
2. First animation's properties take precedence for conflicts
3. Single `animation` property is generated
4. Unique keyframe name is created (e.g., `dx-fade-in-slide-up`)

## Built-in Presets

### Fade Animations

| Preset | Description | Default Duration | Default Easing |
|--------|-------------|------------------|----------------|
| `fade-in` | Opacity 0 → 1 | 300ms | ease-out |
| `fade-out` | Opacity 1 → 0 | 300ms | ease-in |

### Slide Animations

| Preset | Description | Default Duration | Default Easing |
|--------|-------------|------------------|----------------|
| `slide-up` | Translate Y 20px → 0, fade in | 400ms | ease-out |
| `slide-down` | Translate Y -20px → 0, fade in | 400ms | ease-out |
| `slide-left` | Translate X 20px → 0, fade in | 400ms | ease-out |
| `slide-right` | Translate X -20px → 0, fade in | 400ms | ease-out |

### Scale Animations

| Preset | Description | Default Duration | Default Easing |
|--------|-------------|------------------|----------------|
| `scale-in` | Scale 0.9 → 1, fade in | 300ms | ease-out |
| `scale-out` | Scale 1 → 0.9, fade out | 300ms | ease-in |

### Effect Animations

| Preset | Description | Default Duration | Default Easing |
|--------|-------------|------------------|----------------|
| `bounce` | Scale 1 → 1.1 → 1 | 600ms | ease-in-out |
| `pulse` | Opacity 1 → 0.5 → 1 | 1000ms | ease-in-out |
| `spin` | Rotate 0 → 360deg | 1000ms | linear |
| `shake` | Translate X oscillation | 500ms | ease-in-out |
| `ping` | Scale + fade out | 1000ms | cubic-bezier |

## Custom Keyframes

### Defining Custom Animations

```rust
use style::animation::{AnimationEngine, Keyframe};

let mut engine = AnimationEngine::new();

// Add custom keyframes
engine.add_custom_keyframes("wiggle", vec![
    Keyframe {
        percent: 0,
        properties: vec![("transform".to_string(), "rotate(0deg)".to_string())],
    },
    Keyframe {
        percent: 25,
        properties: vec![("transform".to_string(), "rotate(-5deg)".to_string())],
    },
    Keyframe {
        percent: 75,
        properties: vec![("transform".to_string(), "rotate(5deg)".to_string())],
    },
    Keyframe {
        percent: 100,
        properties: vec![("transform".to_string(), "rotate(0deg)".to_string())],
    },
]);
```

### Using Custom Animations

```html
<!-- After registering custom keyframes -->
<div class="animate-wiggle">Wiggles</div>
<div class="animate-wiggle-500ms-infinite">Wiggles forever</div>
```

## Generated CSS

### Simple Animation

Input:
```html
<div class="animate-fade-in-500ms-ease-out">
```

Output:
```css
@keyframes dx-fade-in {
  0% {
    opacity: 0;
  }
  100% {
    opacity: 1;
  }
}

animation: dx-fade-in 500ms ease-out 0ms 1 normal none;
```

### Composed Animation

Input:
```html
<div class="animate-fade-in+slide-up">
```

Output:
```css
@keyframes dx-fade-in-slide-up {
  0% {
    opacity: 0;
    transform: translateY(20px);
  }
  100% {
    opacity: 1;
    transform: translateY(0);
  }
}

animation: dx-fade-in-slide-up 300ms ease-out 0ms 1 normal none;
```

## API Usage

### Parsing Animation Classes

```rust
use style::animation::AnimationEngine;

let engine = AnimationEngine::new();

// Parse animation class
if let Some(anim) = engine.parse("animate-fade-in-500ms-ease-out") {
    println!("Name: {}", anim.name);           // "fade-in"
    println!("Duration: {:?}", anim.duration); // Some("500ms")
    println!("Easing: {:?}", anim.easing);     // Some("ease-out")
}
```

### Generating CSS

```rust
use style::animation::{AnimationEngine, AnimationClass};

let engine = AnimationEngine::new();

let anim = AnimationClass {
    name: "fade-in".to_string(),
    duration: Some("500ms".to_string()),
    easing: Some("ease-out".to_string()),
    ..Default::default()
};

let css = engine.generate_css(&anim);
println!("{}", css);
```

### Getting Keyframes

```rust
let engine = AnimationEngine::new();

let anim = AnimationClass {
    name: "bounce".to_string(),
    ..Default::default()
};

let keyframes = engine.get_keyframes(&anim);
for kf in keyframes {
    println!("{}%: {:?}", kf.percent, kf.properties);
}
```

## Common Patterns

### Page Load Animation

```html
<main class="animate-fade-in-500ms">
  <h1 class="animate-slide-down-delay-100ms">Title</h1>
  <p class="animate-slide-up-delay-200ms">Content</p>
  <button class="animate-scale-in-delay-300ms">Action</button>
</main>
```

### Loading Spinner

```html
<div class="animate-spin-infinite">
  <svg><!-- spinner icon --></svg>
</div>
```

### Attention Grabber

```html
<button class="animate-pulse-infinite">
  Click me!
</button>
```

### Notification

```html
<div class="animate-slide-right+fade-in-300ms-forwards">
  New notification
</div>
```

### Hover Effect (with CSS)

```html
<style>
  .card:hover .card-content {
    animation: dx-scale-in 200ms ease-out forwards;
  }
</style>
<div class="card">
  <div class="card-content">Hover me</div>
</div>
```

## Performance Tips

1. **Use `will-change`** - Add `will-change: transform, opacity` for animated elements
2. **Prefer transform/opacity** - These properties are GPU-accelerated
3. **Avoid layout thrashing** - Don't animate width/height if possible
4. **Use `forwards`** - Prevents layout recalculation after animation
5. **Limit infinite animations** - Use sparingly to save battery

## Browser Support

All animations use standard CSS animations, supported in:

- Chrome 43+
- Firefox 16+
- Safari 9+
- Edge 12+
- Opera 30+

## Related Documentation

- [CSS Property Support](./CSS_PROPERTY_SUPPORT.md)
- [Theme Generation](./THEME_GENERATION.md)
- [Arbitrary Values](./ARBITRARY_VALUES.md)
