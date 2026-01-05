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
    println!();
    println!("  +---------------------------------------------------------------------------+");
    println!("  |                  DX Markdown Context Compiler Benchmark                  |");
    println!("  +---------------------------------------------------------------------------+");
    println!();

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
                println!("  [!] Skipping {} (file not found)\n", input_file);
                continue;
            }
        };

        let size_kb = content.len() as f64 / 1024.0;
        println!("  +---------------------------------------------------------------------+");
        println!("  | {:67} |", format!("{} ({:.1} KB) -> {}", input_file, size_kb, output_file));
        println!("  +---------------------------------------------------------------------+");
        println!("  | {:<22} | {:^20} | {:>7} | {:>13} |", "Tokenizer", "Progress", "Saved", "Tokens");
        println!("  +------------------------+----------------------+---------+---------------+");

        // Run benchmark with all tokenizers
        let result = runner.benchmark_content(&content, input_file, *category)
            .expect("Benchmark failed");

        // Find max savings for bar scaling
        let max_savings = result.tokenizer_results.iter()
            .map(|r| r.savings_percent)
            .fold(0.0f64, f64::max);

        // Print efficiency ranking with ASCII bars in table format
        for tok_result in &result.tokenizer_results {
            let bar_width = 18;
            let filled = ((tok_result.savings_percent / max_savings) * bar_width as f64).round() as usize;
            let empty = bar_width - filled;
            
            let bar: String = "#".repeat(filled) + &"-".repeat(empty);
            
            println!("  | {:<22} | [{}] | {:>5.1}%  | {:>5} -> {:>5} |",
                tok_result.tokenizer.name(),
                bar,
                tok_result.savings_percent,
                tok_result.tokens_before,
                tok_result.tokens_after);
        }

        println!("  +------------------------+----------------------+---------+---------------+");
        println!("  | {:<22} | {:^20} | {:>5.1}%  | {:>13} |", "Average", "", result.average_savings(), "");
        println!("  +------------------------+----------------------+---------+---------------+");
        println!();
    }

    println!("  [OK] Output files saved.");
    println!();
}
