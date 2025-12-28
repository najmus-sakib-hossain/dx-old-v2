//! dx-js CLI entry point
//!
//! Unified runtime architecture - all execution goes through the JIT compiler.
//! The JIT compiler uses Cranelift for native code generation and supports
//! all JavaScript features including control flow, functions, classes, and async.

use std::env;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;
use std::time::Instant;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        // No file argument - start REPL mode
        return run_repl();
    }

    let file = &args[1];

    // Check for special flags
    if file == "--version" || file == "-v" {
        println!("dx-js-runtime {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    if file == "--help" || file == "-h" {
        println!("dx-js - The fastest JavaScript/TypeScript runtime");
        println!();
        println!("ARCHITECTURE:");
        println!("  • OXC parser (fastest JS/TS parser in existence)");
        println!("  • Cranelift JIT (native code generation, no bytecode)");
        println!("  • Arena-based memory (zero GC pauses)");
        println!("  • Persistent code cache (instant cold starts)");
        println!("  • NaN-boxing (efficient primitive values)");
        println!();
        println!("USAGE:");
        println!("  dx-js                  Start interactive REPL");
        println!("  dx-js <file>           Run a JavaScript or TypeScript file");
        println!("  dx-js script.js        Run JavaScript");
        println!("  dx-js app.ts           Run TypeScript (no separate compilation!)");
        println!();
        println!("OPTIONS:");
        println!("  -v, --version          Print version information");
        println!("  -h, --help             Print this help message");
        println!();
        println!("REPL COMMANDS:");
        println!("  .exit                  Exit the REPL");
        println!("  .clear                 Clear the current input buffer");
        println!("  .help                  Show REPL help");
        println!();
        println!("ENVIRONMENT VARIABLES:");
        println!("  DX_DEBUG=1             Show execution timing and cache status");
        println!("  DX_CACHE_DIR=<path>    Set custom cache directory (default: .dx/cache)");
        println!("  DX_NO_CACHE=1          Disable the persistent code cache");
        println!();
        println!("EXAMPLES:");
        println!("  dx-js                             Start interactive REPL");
        println!("  dx-js hello.js                    Run a simple script");
        println!("  dx-js src/index.ts                Run TypeScript entry point");
        println!("  DX_DEBUG=1 dx-js benchmark.js    Run with timing info");
        println!();
        println!("For more information, visit: https://github.com/dx-tools/dx-javascript");
        return ExitCode::SUCCESS;
    }

    // Get the actual file path (skip flags)
    let file = args.iter()
        .skip(1)
        .find(|arg| !arg.starts_with("--"))
        .map(|s| s.as_str())
        .unwrap_or(file);

    // Check if file exists
    if !std::path::Path::new(file).exists() {
        eprintln!("Error: File not found: {}", file);
        return ExitCode::from(1);
    }

    // Run the file
    let start = Instant::now();

    match std::fs::read_to_string(file) {
        Ok(source) => {
            // All execution goes through the JIT compiler
            run_with_jit(&source, file, start)
        }
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            ExitCode::from(1)
        }
    }
}

/// Run the interactive REPL
fn run_repl() -> ExitCode {
    println!(
        "dx-js v{} - The fastest JavaScript/TypeScript runtime",
        env!("CARGO_PKG_VERSION")
    );
    println!("Type \".help\" for more information, \".exit\" to quit.");
    println!();

    let mut runtime = match dx_js_runtime::DxRuntime::new() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Failed to initialize runtime: {}", e);
            return ExitCode::from(1);
        }
    };

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut input_buffer = String::new();
    let mut line_count = 0;

    loop {
        // Show prompt
        let prompt = if input_buffer.is_empty() { "> " } else { "... " };
        print!("{}", prompt);
        if stdout.flush().is_err() {
            break;
        }

        // Read line
        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => {
                // EOF
                println!();
                break;
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("Error reading input: {}", e);
                break;
            }
        }

        let trimmed = line.trim();

        // Handle REPL commands
        if input_buffer.is_empty() {
            match trimmed {
                ".exit" | ".quit" => {
                    println!("Goodbye!");
                    break;
                }
                ".clear" => {
                    input_buffer.clear();
                    println!("Input buffer cleared.");
                    continue;
                }
                ".help" => {
                    println!("REPL Commands:");
                    println!("  .exit, .quit    Exit the REPL");
                    println!("  .clear          Clear the current input buffer");
                    println!("  .help           Show this help message");
                    println!();
                    println!("Tips:");
                    println!("  - Multi-line input: incomplete statements continue on next line");
                    println!("  - Variables persist between evaluations");
                    println!("  - Press Ctrl+C to cancel current input");
                    println!("  - Press Ctrl+D to exit");
                    continue;
                }
                "" => continue,
                _ => {}
            }
        }

        // Add line to buffer
        input_buffer.push_str(&line);
        line_count += 1;

        // Try to evaluate the input
        // Check if the input looks complete (simple heuristic)
        if is_input_complete(&input_buffer) {
            let source = input_buffer.trim();
            if !source.is_empty() {
                match runtime.run_sync(source, &format!("repl:{}", line_count)) {
                    Ok(result) => {
                        // Print result if not undefined
                        if !matches!(result, dx_js_runtime::Value::Undefined) {
                            println!("{}", result);
                        }
                    }
                    Err(e) => {
                        // Check if it's a parse error that might be fixed with more input
                        let err_str = e.to_string();
                        if err_str.contains("Unexpected end of file") || 
                           err_str.contains("Expected") {
                            // Might be incomplete, continue reading
                            continue;
                        }
                        eprintln!("Error: {}", e);
                    }
                }
            }
            input_buffer.clear();
        }
    }

    ExitCode::SUCCESS
}

/// Check if the input looks complete (simple heuristic)
fn is_input_complete(input: &str) -> bool {
    let trimmed = input.trim();
    
    // Empty input is complete
    if trimmed.is_empty() {
        return true;
    }
    
    // Count brackets
    let mut brace_count = 0i32;
    let mut bracket_count = 0i32;
    let mut paren_count = 0i32;
    let mut in_string = false;
    let mut string_char = ' ';
    let mut in_template = false;
    let mut escape_next = false;
    
    for ch in trimmed.chars() {
        if escape_next {
            escape_next = false;
            continue;
        }
        
        if ch == '\\' {
            escape_next = true;
            continue;
        }
        
        if in_string {
            if ch == string_char {
                in_string = false;
            }
            continue;
        }
        
        if in_template {
            if ch == '`' {
                in_template = false;
            }
            continue;
        }
        
        match ch {
            '"' | '\'' => {
                in_string = true;
                string_char = ch;
            }
            '`' => {
                in_template = true;
            }
            '{' => brace_count += 1,
            '}' => brace_count -= 1,
            '[' => bracket_count += 1,
            ']' => bracket_count -= 1,
            '(' => paren_count += 1,
            ')' => paren_count -= 1,
            _ => {}
        }
    }
    
    // Input is complete if all brackets are balanced and we're not in a string
    brace_count == 0 && bracket_count == 0 && paren_count == 0 && !in_string && !in_template
}

/// Run with JIT compiler (unified execution path for all JavaScript)
fn run_with_jit(source: &str, filename: &str, start: Instant) -> ExitCode {
    match dx_js_runtime::DxRuntime::new() {
        Ok(mut runtime) => {
            match runtime.run_sync(source, filename) {
                Ok(result) => {
                    // Print result if not undefined
                    if !matches!(result, dx_js_runtime::Value::Undefined) {
                        println!("{}", result);
                    }
                    
                    let elapsed = start.elapsed();
                    if env::var("DX_DEBUG").is_ok() {
                        let stats = runtime.cache_stats();
                        eprintln!("\n─── Performance ───");
                        eprintln!("  Mode: JIT (Cranelift)");
                        eprintln!("  Cache: {} hits, {} misses", stats.hits, stats.misses);
                        eprintln!("  Total time: {:?}", elapsed);
                    }
                    
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Runtime error: {}", e);
                    ExitCode::from(1)
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to initialize runtime: {}", e);
            ExitCode::from(1)
        }
    }
}
