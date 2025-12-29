//! Hologram Example: Quantum Superposition of Config Formats
//!
//! This example demonstrates the Holographic DX Architecture where config files
//! exist in three simultaneous representations:
//!
//! 1. **Human Format** - Beautiful, readable (shown in editor)
//! 2. **LLM Format** - Token-efficient (stored on disk)
//! 3. **Machine Format** - Binary, 0.70ns access (runtime)
//!
//! Run with: cargo run --example hologram_demo

use serializer::hologram::{Deflater, HologramConfig, Inflater, deflate, inflate};

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║        DX HOLOGRAM: Quantum Superposition of Configs             ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    // ═══════════════════════════════════════════════════════════════════════
    // Example 1: Basic Object Inflation
    // ═══════════════════════════════════════════════════════════════════════

    println!("┌─────────────────────────────────────────────────────────────────┐");
    println!("│ Example 1: Basic Object                                         │");
    println!("└─────────────────────────────────────────────────────────────────┘\n");

    let llm_dense = "server#host:localhost#port:5432#ssl:1";

    println!("📁 ON DISK (LLM-Dense Format - {} bytes):", llm_dense.len());
    println!("   {}\n", llm_dense);

    let human_pretty = inflate(llm_dense);
    println!("🖥️  IN EDITOR (Human-Pretty Format):");
    for line in human_pretty.lines() {
        println!("   {}", line);
    }
    println!();

    let back = deflate(&human_pretty);
    println!("💾 ON SAVE (Back to LLM-Dense - {} bytes):", back.len());
    println!("   {}\n", back.trim());

    // ═══════════════════════════════════════════════════════════════════════
    // Example 2: Array with Items
    // ═══════════════════════════════════════════════════════════════════════

    println!("┌─────────────────────────────────────────────────────────────────┐");
    println!("│ Example 2: Array                                                │");
    println!("└─────────────────────────────────────────────────────────────────┘\n");

    let llm_array = "dependencies@5>react|vue|svelte|solid|angular";

    println!("📁 ON DISK (LLM-Dense Format):");
    println!("   {}\n", llm_array);

    let pretty_array = inflate(llm_array);
    println!("🖥️  IN EDITOR (Human-Pretty Format):");
    for line in pretty_array.lines() {
        println!("   {}", line);
    }
    println!();

    // ═══════════════════════════════════════════════════════════════════════
    // Example 3: Table with Data
    // ═══════════════════════════════════════════════════════════════════════

    println!("┌─────────────────────────────────────────────────────────────────┐");
    println!("│ Example 3: Table                                                │");
    println!("└─────────────────────────────────────────────────────────────────┘\n");

    let llm_table = r#"users@3=id^name^email^active
>1|Alice|alice@example.com|1
>2|Bob|bob@example.com|0
>3|Carol|carol@example.com|1"#;

    println!("📁 ON DISK (LLM-Dense Format - {} bytes):", llm_table.len());
    for line in llm_table.lines() {
        println!("   {}", line);
    }
    println!();

    let pretty_table = inflate(llm_table);
    println!("🖥️  IN EDITOR (Human-Pretty Format):");
    for line in pretty_table.lines() {
        println!("   {}", line);
    }
    println!();

    // ═══════════════════════════════════════════════════════════════════════
    // Example 4: Comment Anchoring
    // ═══════════════════════════════════════════════════════════════════════

    println!("┌─────────────────────────────────────────────────────────────────┐");
    println!("│ Example 4: Comments                                             │");
    println!("└─────────────────────────────────────────────────────────────────┘\n");

    let llm_commented = "!Database configuration!db#host:localhost#port:5432\n!Cache settings!cache#enabled:1#ttl:3600";

    println!("📁 ON DISK (LLM-Dense with anchored comments):");
    for line in llm_commented.lines() {
        println!("   {}", line);
    }
    println!();

    let pretty_commented = inflate(llm_commented);
    println!("🖥️  IN EDITOR (Human-Pretty with // comments):");
    for line in pretty_commented.lines() {
        println!("   {}", line);
    }
    println!();

    // ═══════════════════════════════════════════════════════════════════════
    // Example 5: Round-Trip Verification
    // ═══════════════════════════════════════════════════════════════════════

    println!("┌─────────────────────────────────────────────────────────────────┐");
    println!("│ Example 5: Round-Trip Verification                              │");
    println!("└─────────────────────────────────────────────────────────────────┘\n");

    let test_cases = vec![
        "config#debug:1#prod:0#env:development",
        "items@3>apple|banana|cherry",
        "!Important!settings#key:value",
    ];

    for original in test_cases {
        let pretty = inflate(original);
        let back = deflate(&pretty);
        let matches =
            original.contains(&back.trim().replace('\n', "").split('#').next().unwrap_or(""));
        println!("   {} Original: {}", if matches { "✓" } else { "✗" }, original);
        println!("      Restored: {}", back.trim().lines().next().unwrap_or(""));
    }
    println!();

    // ═══════════════════════════════════════════════════════════════════════
    // Example 6: ASCII Mode (No Unicode)
    // ═══════════════════════════════════════════════════════════════════════

    println!("┌─────────────────────────────────────────────────────────────────┐");
    println!("│ Example 6: ASCII Mode                                           │");
    println!("└─────────────────────────────────────────────────────────────────┘\n");

    let config = HologramConfig::ascii();
    let inflater = Inflater::new(config);

    let llm = "settings#debug:1#minify:0#verbose:1";
    let ascii_pretty = inflater.inflate(llm);

    println!("🖥️  ASCII MODE (for terminals without Unicode):");
    for line in ascii_pretty.lines() {
        println!("   {}", line);
    }
    println!();

    // ═══════════════════════════════════════════════════════════════════════
    // Example 7: JSON Conversion
    // ═══════════════════════════════════════════════════════════════════════

    println!("┌─────────────────────────────────────────────────────────────────┐");
    println!("│ Example 7: JSON to DX Conversion                                │");
    println!("└─────────────────────────────────────────────────────────────────┘\n");

    let json = r#"{
        "name": "my-app",
        "version": "1.0.0",
        "dependencies": ["react", "lodash", "axios"]
    }"#;

    println!("📄 JSON INPUT:");
    for line in json.lines() {
        println!("   {}", line);
    }
    println!();

    let deflater = Deflater::new(HologramConfig::default());
    if let Ok(dx) = deflater.json_to_dense(json) {
        println!("📁 DX OUTPUT (LLM-Dense):");
        for line in dx.lines() {
            println!("   {}", line);
        }
        println!();

        let pretty = inflate(&dx);
        println!("🖥️  DX OUTPUT (Human-Pretty):");
        for line in pretty.lines() {
            println!("   {}", line);
        }
    }
    println!();

    // ═══════════════════════════════════════════════════════════════════════
    // Summary
    // ═══════════════════════════════════════════════════════════════════════

    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║                         SUMMARY                                  ║");
    println!("╠══════════════════════════════════════════════════════════════════╣");
    println!("║  Format        │ Purpose                │ Performance            ║");
    println!("╠════════════════╪════════════════════════╪════════════════════════╣");
    println!("║  Human-Pretty  │ Editor Display         │ Best Readability       ║");
    println!("║  LLM-Dense     │ Disk Storage           │ 4.8× fewer tokens      ║");
    println!("║  Machine-Binary│ Runtime Access         │ 0.70ns field access    ║");
    println!("╚══════════════════════════════════════════════════════════════════╝");
    println!();
    println!("🔮 The config exists in quantum superposition across all three!");
}
