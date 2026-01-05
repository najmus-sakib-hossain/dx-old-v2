//! Benchmark TOON.md with DX Markdown compiler
//!
//! Run with: cargo run -p dx-markdown --example benchmark_toon

use dx_markdown::{compiler::DxMarkdown, types::CompilerConfig};
use std::fs;

fn main() {
    println!("=== DX Markdown Benchmark ===\n");

    // Benchmark both files
    let files = vec![
        ("TOON.md", "DX_MARKDOWN.md"),
        ("MARKDOWN.md", "DX_MARKDOWN_SIMPLE.md"),
    ];

    let mut results = Vec::new();

    for (input_file, output_file) in &files {
        // Read input file
        let content = match fs::read_to_string(input_file) {
            Ok(c) => c,
            Err(_) => {
                println!("Skipping {} (file not found)", input_file);
                continue;
            }
        };

        // Create compiler with default config
        let config = CompilerConfig::default();
        let compiler = DxMarkdown::new(config)
            .expect("Failed to create compiler");

        // Compile
        let result = compiler.compile(&content)
            .expect("Compilation failed");

        // Save output
        fs::write(output_file, &result.output)
            .expect(&format!("Failed to write {}", output_file));

        results.push((
            input_file.to_string(),
            result.tokens_before,
            result.tokens_after,
            result.savings_percent(),
        ));
    }

    // Print TOON-style benchmark output
    println!("=== Token Efficiency Ranking ===\n");
    println!("```");
    
    // Sort by savings percentage (descending)
    results.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap());
    
    let max_savings = results.iter().map(|r| r.3).fold(0.0f64, f64::max);
    
    for (file, before, after, savings) in &results {
        let bar_width = 20;
        let filled = ((savings / max_savings) * bar_width as f64).round() as usize;
        let empty = bar_width - filled;
        
        let bar: String = "█".repeat(filled) + &"░".repeat(empty);
        
        // Format like TOON benchmarks
        let name = file.trim_end_matches(".md");
        let saved = before - after;
        
        println!("{:<14} {}   {:.1}% saved  │  {} → {} tokens  │  -{} tokens",
            name, bar, savings, before, after, saved);
    }
    
    println!("```");
    println!();
    
    // Print summary
    println!("=== Summary ===\n");
    for (file, before, after, savings) in &results {
        println!("{}: {} → {} tokens ({:.1}% savings)",
            file, before, after, savings);
    }
    
    println!("\nOutput files saved.");
}
