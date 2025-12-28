//! Example demonstrating framework component generation with the new Icon API.
//!
//! This example shows how to generate framework-specific components
//! for React, Vue, Svelte, Solid, Qwik, and Astro from icons.

use dx_icon::{icons, Icon};

fn main() {
    println!("=== Framework Code Generation Example ===\n");

    // Initialize the icon reader
    let mut reader = icons();

    // Get an icon to demonstrate component generation
    let icon = get_home_icon(&mut reader);

    println!("📦 Using icon: {}", icon.id);
    println!("   Body length: {} chars", icon.body.len());
    println!();

    // 1. Generate SVG
    println!("1. SVG Output");
    println!("   -----------");
    let svg = icon.to_svg(24);
    print_preview(&svg, 3);

    // 2. Generate React Component (TypeScript)
    println!("\n2. React Component (TypeScript)");
    println!("   -----------------------------");
    let react_ts = icon.to_react("HomeIcon", true);
    print_preview(&react_ts, 10);

    // 3. Generate React Component (JavaScript)
    println!("\n3. React Component (JavaScript)");
    println!("   -----------------------------");
    let react_js = icon.to_react("HomeIcon", false);
    print_preview(&react_js, 8);

    // 4. Generate Vue Component (TypeScript)
    println!("\n4. Vue Component (TypeScript)");
    println!("   ---------------------------");
    let vue_ts = icon.to_vue(true);
    print_preview(&vue_ts, 10);

    // 5. Generate Vue Component (JavaScript)
    println!("\n5. Vue Component (JavaScript)");
    println!("   ---------------------------");
    let vue_js = icon.to_vue(false);
    print_preview(&vue_js, 10);

    // 6. Generate Svelte Component
    println!("\n6. Svelte Component");
    println!("   -----------------");
    let svelte = icon.to_svelte();
    print_preview(&svelte, 8);

    // 7. Generate Solid Component
    println!("\n7. Solid Component");
    println!("   ----------------");
    let solid = icon.to_solid("HomeIcon");
    print_preview(&solid, 10);

    // 8. Generate Qwik Component
    println!("\n8. Qwik Component");
    println!("   ---------------");
    let qwik = icon.to_qwik("HomeIcon");
    print_preview(&qwik, 10);

    // 9. Generate Astro Component
    println!("\n9. Astro Component");
    println!("   ----------------");
    let astro = icon.to_astro();
    print_preview(&astro, 8);

    // Demonstrate with a different icon
    println!("\n=== Additional Example: Arrow Icon ===\n");
    
    if let Some(arrow_icon) = get_arrow_icon(&mut reader) {
        println!("📦 Using icon: {}", arrow_icon.id);
        
        // Show React component
        println!("\n   React Component:");
        let arrow_react = arrow_icon.to_react("ArrowRightIcon", true);
        print_preview(&arrow_react, 8);
    }

    // Demonstrate creating an Icon manually
    println!("\n=== Manual Icon Creation ===\n");
    
    let custom_icon = Icon {
        id: "custom-star".to_string(),
        body: r#"<path d="M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z"/>"#.to_string(),
        width: Some(24),
        height: Some(24),
    };

    println!("📦 Custom icon: {}", custom_icon.id);
    println!("\n   SVG:");
    let custom_svg = custom_icon.to_svg(24);
    print_preview(&custom_svg, 2);
    
    println!("\n   React Component:");
    let custom_react = custom_icon.to_react("StarIcon", true);
    print_preview(&custom_react, 8);

    println!("\n✅ Framework generation example complete!");
}

/// Get a home icon from available icon sets
fn get_home_icon(reader: &mut dx_icon::IconReader) -> Icon {
    // Try heroicons first, then mdi, then create a fallback
    if let Some(icon) = reader.get("heroicons", "home") {
        return icon.clone();
    }
    if let Some(icon) = reader.get("mdi", "home") {
        return icon.clone();
    }
    // Fallback icon
    Icon {
        id: "home".to_string(),
        body: r#"<path d="M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z"/>"#.to_string(),
        width: Some(24),
        height: Some(24),
    }
}

/// Get an arrow icon from available icon sets
fn get_arrow_icon(reader: &mut dx_icon::IconReader) -> Option<Icon> {
    if let Some(icon) = reader.get("heroicons", "arrow-right") {
        return Some(icon.clone());
    }
    if let Some(icon) = reader.get("mdi", "arrow-right") {
        return Some(icon.clone());
    }
    None
}

/// Print a preview of the generated code (first N lines)
fn print_preview(code: &str, max_lines: usize) {
    let lines: Vec<&str> = code.lines().collect();
    let show_lines = lines.len().min(max_lines);
    
    for line in lines.iter().take(show_lines) {
        println!("   {}", line);
    }
    
    if lines.len() > max_lines {
        println!("   ... ({} more lines)", lines.len() - max_lines);
    }
}
