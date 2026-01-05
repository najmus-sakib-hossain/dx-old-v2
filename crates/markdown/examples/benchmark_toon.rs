//! Benchmark TOON.md and MARKDOWN.md with all tokenizers
//!
//! Run with: cargo run -p dx-markdown --example benchmark_toon

use dx_markdown::{
    compiler::DxMarkdown, 
    types::CompilerConfig,
    BenchmarkRunner, 
    FileCategory,
};
use std::fs;

fn main() {
    println!("=== DX Markdown Multi-Tokenizer Benchmark ===\n");

    // Benchmark both files
    let files = vec![
        ("TOON.md", "DX_MARKDOWN.md", FileCategory::Mixed),
        ("MARKDOWN.md", "DX_MARKDOWN_SIMPLE.md", FileCategory::Mixed),
    ];

    // Create benchmark runner with all tokenizers
    let runner = BenchmarkRunner::new()
        .expect("Failed to create benchmark runner");

    // Compile and save outputs first
    let config = CompilerConfig::default();
    let compiler = DxMarkdown::new(config.clone())
        .expect("Failed to create compiler");

    for (input_file, output_file, _) in &files {
        if let Ok(content) = fs::read_to_string(input_file) {
            if let Ok(result) = compiler.compile(&content) {
                let _ = fs::write(output_file, &result.output);
            }
        }
    }

    // Benchmark each file with all tokenizers
    for (input_file, output_file, category) in &files {
        let content = match fs::read_to_string(input_file) {
            Ok(c) => c,
            Err(_) => {
                println!("Skipping {} (file not found)\n", input_file);
                continue;
            }
        };

        println!("=== {} ===\n", input_file);
        println!("Size: {} bytes ({:.1} KB)", content.len(), content.len() as f64 / 1024.0);
        println!("Output: {}\n", output_file);

        // Run benchmark with all tokenizers
        let result = runner.benchmark_content(&content, input_file, *category)
            .expect("Benchmark failed");

        // Print TOON-style efficiency ranking
        println!("Token Efficiency Ranking:");
        println!("```");
        
        // Find max savings for bar scaling
        let max_savings = result.tokenizer_results.iter()
            .map(|r| r.savings_percent)
            .fold(0.0f64, f64::max);

        for tok_result in &result.tokenizer_results {
            let bar_width = 20;
            let filled = ((tok_result.savings_percent / max_savings) * bar_width as f64).round() as usize;
            let empty = bar_width - filled;
            
            let bar: String = "█".repeat(filled) + &"░".repeat(empty);
            
            println!("{:<14} {}   {:.1}% saved  │  {} → {} tokens",
                tok_result.tokenizer.name(),
                bar,
                tok_result.savings_percent,
                tok_result.tokens_before,
                tok_result.tokens_after);
        }
        
        println!("```\n");

        // Print detailed table
        println!("Detailed Token Counts:");
        println!("{:<20} {:>10} {:>10} {:>8} {:>10}", 
            "Tokenizer", "Before", "After", "Saved", "Savings");
        println!("{}", "-".repeat(62));

        for tok_result in &result.tokenizer_results {
            println!("{:<20} {:>10} {:>10} {:>8} {:>9.1}%",
                tok_result.tokenizer.name(),
                tok_result.tokens_before,
                tok_result.tokens_after,
                tok_result.tokens_saved,
                tok_result.savings_percent);
        }

        println!("\nAverage savings: {:.1}%\n", result.average_savings());
        println!("{}", "=".repeat(62));
        println!();
    }

    println!("Output files saved.");
}
