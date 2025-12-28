//! Example demonstrating the new IconReader API for accessing icon sets.
//!
//! This example shows how to:
//! - Initialize the IconReader
//! - List available icon sets
//! - Get specific icons by prefix and ID
//! - Search for icons by name
//! - Generate framework components

use dx_icon::{icons, Icon};

fn main() {
    println!("=== DX Icon Library - IconReader Example ===\n");

    // Initialize the icon reader
    let mut reader = icons();

    // Display statistics
    println!("📊 Library Statistics:");
    println!("   Total icon sets: {}", reader.total_sets());
    println!("   Total icons: {}", reader.total_icons());
    println!();

    // List available icon sets
    println!("📦 Available Icon Sets (first 10):");
    let sets = reader.list_sets();
    for (i, entry) in sets.iter().take(10).enumerate() {
        println!(
            "   {}. {} ({}) - {} icons",
            i + 1,
            entry.name,
            entry.prefix,
            entry.total
        );
    }
    if sets.len() > 10 {
        println!("   ... and {} more sets", sets.len() - 10);
    }
    println!();

    // Get a specific icon
    println!("🔍 Getting specific icons:");
    
    // Try to get an icon from mdi (Material Design Icons)
    if let Some(icon) = reader.get("mdi", "home") {
        println!("   Found mdi:home");
        println!("   Body length: {} chars", icon.body.len());
        print_icon_preview(icon);
    } else {
        // Try heroicons as fallback
        if let Some(icon) = reader.get("heroicons", "home") {
            println!("   Found heroicons:home");
            println!("   Body length: {} chars", icon.body.len());
            print_icon_preview(icon);
        }
    }
    println!();

    // Search for icons
    println!("🔎 Searching for 'arrow' icons:");
    let results = reader.search("arrow");
    println!("   Found {} matching icons", results.len());
    
    // Show first 5 results
    for (prefix, icon) in results.iter().take(5) {
        println!("   - {}:{}", prefix, icon.id);
    }
    if results.len() > 5 {
        println!("   ... and {} more results", results.len() - 5);
    }
    println!();

    // Search within a specific set
    println!("🔎 Searching for 'user' in heroicons:");
    let heroicons_results = reader.search_in_set("heroicons", "user");
    println!("   Found {} matching icons", heroicons_results.len());
    for icon in heroicons_results.iter().take(5) {
        println!("   - {}", icon.id);
    }
    println!();

    // Get a full icon set
    println!("📁 Loading full icon set:");
    if let Some(set) = reader.get_set("heroicons") {
        println!("   Set: {} ({})", set.info.name, set.prefix);
        println!("   Total icons: {}", set.info.total);
        println!("   Version: {}", set.info.version.as_deref().unwrap_or("N/A"));
        println!("   Default height: {}px", set.info.height);
        
        // Show first 5 icons
        println!("   First 5 icons:");
        for icon in set.icons.iter().take(5) {
            println!("      - {}", icon.id);
        }
    }
    println!();

    // Generate framework components
    println!("🎨 Framework Component Generation:");
    if let Some(icon) = reader.get("heroicons", "home") {
        // Generate SVG
        let svg = icon.to_svg(24);
        println!("   SVG ({} chars):", svg.len());
        println!("   {}", &svg[..svg.len().min(80)]);
        println!("   ...");
        println!();

        // Generate React component
        let react = icon.to_react("HomeIcon", true);
        println!("   React TypeScript component ({} chars):", react.len());
        for line in react.lines().take(5) {
            println!("   {}", line);
        }
        println!("   ...");
    }

    println!("\n✅ Example complete!");
}

fn print_icon_preview(icon: &Icon) {
    let svg = icon.to_svg(24);
    let preview = if svg.len() > 60 {
        format!("{}...", &svg[..60])
    } else {
        svg
    };
    println!("   SVG preview: {}", preview);
}
