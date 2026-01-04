//! Benchmark MARKDOWN.md with all tokenizers
//!
//! Run with: cargo run -p dx-markdown --example benchmark_markdown

use dx_markdown::{
    BenchmarkRunner, BenchmarkReporter, BenchmarkTokenizer, FileCategory,
};
use std::fs;

fn main() {
    println!("=== DX Markdown Multi-Tokenizer Benchmark ===\n");

    // Read MARKDOWN.md
    let content = fs::read_to_string("MARKDOWN.md")
        .expect("Failed to read MARKDOWN.md");

    println!("File: MARKDOWN.md");
    println!("Size: {} bytes ({:.1} KB)\n", content.len(), content.len() as f64 / 1024.0);

    // Create benchmark runner with all tokenizers
    let runner = BenchmarkRunner::new()
        .expect("Failed to create benchmark runner");

    // Run benchmark
    let result = runner.benchmark_content(&content, "MARKDOWN.md", FileCategory::Mixed)
        .expect("Benchmark failed");

    // Print results
    println!("=== Token Counts by Tokenizer ===\n");
    println!("{:<25} {:>12} {:>12} {:>10} {:>10}", 
        "Tokenizer", "Before", "After", "Saved", "Savings %");
    println!("{}", "-".repeat(75));

    for tok_result in &result.tokenizer_results {
        println!("{:<25} {:>12} {:>12} {:>10} {:>9.1}%",
            tok_result.tokenizer.name(),
            tok_result.tokens_before,
            tok_result.tokens_after,
            tok_result.tokens_saved,
            tok_result.savings_percent);
    }

    println!("\n=== Cost Savings (per 1M tokens at provider rates) ===\n");
    println!("{:<25} {:>15} {:>15}", "Tokenizer", "Cost/1M Input", "Savings/1M");
    println!("{}", "-".repeat(55));

    for tok_result in &result.tokenizer_results {
        let cost_per_million = tok_result.tokenizer.cost_per_million_input();
        println!("{:<25} ${:>14.2} ${:>14.4}",
            tok_result.tokenizer.name(),
            cost_per_million,
            tok_result.cost_savings_per_million);
    }

    // Print average
    println!("\n=== Summary ===\n");
    println!("Average savings: {:.1}%", result.average_savings());
    
    if let Some(best) = result.best_tokenizer() {
        println!("Best tokenizer: {} ({:.1}% savings)", 
            best.tokenizer.name(), best.savings_percent);
    }

    // Generate full markdown report
    println!("\n=== Full Markdown Report ===\n");
    
    // Create a suite result for the reporter
    let files = vec![("MARKDOWN.md".to_string(), content, FileCategory::Mixed)];
    let suite_result = runner.benchmark_suite(&files).expect("Suite failed");
    
    let report = BenchmarkReporter::to_markdown(&suite_result);
    println!("{}", report);

    // ASCII chart
    println!("\n=== ASCII Chart ===\n");
    let chart = BenchmarkReporter::to_ascii_chart(&suite_result);
    println!("{}", chart);
}
