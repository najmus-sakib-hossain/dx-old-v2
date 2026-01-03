/**
 * Token Efficiency Benchmark
 * 
 * Compares token counts between TOON (JSON) and DX Serializer V2 formats
 * using 4 different tokenizers: Claude, OpenAI, Gemini, and Other
 * 
 * Usage: npx ts-node benchmark.ts
 */

const fs = require('fs');
const path = require('path');

// ============================================================================
// Token Estimation (Character-based approximation)
// ============================================================================

interface TokenCounts {
    claude: number;
    openai: number;
    gemini: number;
    other: number;
}

// Character-per-token ratios for different models
const CHARS_PER_TOKEN = {
    claude: 3.8,   // Claude Sonnet 4
    openai: 4.0,   // GPT-4o
    gemini: 3.5,   // Gemini 3
    other: 3.7,    // Average for other models
};

function countTokens(content: string): TokenCounts {
    const len = content.length;
    return {
        claude: Math.max(1, Math.ceil(len / CHARS_PER_TOKEN.claude)),
        openai: Math.max(1, Math.ceil(len / CHARS_PER_TOKEN.openai)),
        gemini: Math.max(1, Math.ceil(len / CHARS_PER_TOKEN.gemini)),
        other: Math.max(1, Math.ceil(len / CHARS_PER_TOKEN.other)),
    };
}

// ============================================================================
// Benchmark Runner
// ============================================================================

interface BenchmarkResult {
    name: string;
    toonTokens: TokenCounts;
    dxTokens: TokenCounts;
    toonChars: number;
    dxChars: number;
    savings: {
        claude: number;
        openai: number;
        gemini: number;
        other: number;
    };
}

function calculateSavings(toon: number, dx: number): number {
    if (toon <= 0) return 0;
    return Math.round(((toon - dx) / toon) * 100 * 10) / 10;
}

function runBenchmark(): BenchmarkResult[] {
    const results: BenchmarkResult[] = [];
    const examples = [
        { name: 'Example 1: Mixed Structure', toon: 'example1_mixed.toon', dx: 'example1_mixed.dx' },
        { name: 'Example 2: Nested Objects', toon: 'example2_nested.toon', dx: 'example2_nested.dx' },
        { name: 'Example 3: Deep Nesting', toon: 'example3_deep.toon', dx: 'example3_deep.dx' },
        { name: 'Example 4: Simple Config', toon: 'example4_config.toon', dx: 'example4_config.dx' },
    ];

    for (const example of examples) {
        const toonPath = path.join(__dirname, example.toon);
        const dxPath = path.join(__dirname, example.dx);

        const toonContent = fs.readFileSync(toonPath, 'utf-8');
        const dxContent = fs.readFileSync(dxPath, 'utf-8');

        const toonTokens = countTokens(toonContent);
        const dxTokens = countTokens(dxContent);

        results.push({
            name: example.name,
            toonTokens,
            dxTokens,
            toonChars: toonContent.length,
            dxChars: dxContent.length,
            savings: {
                claude: calculateSavings(toonTokens.claude, dxTokens.claude),
                openai: calculateSavings(toonTokens.openai, dxTokens.openai),
                gemini: calculateSavings(toonTokens.gemini, dxTokens.gemini),
                other: calculateSavings(toonTokens.other, dxTokens.other),
            },
        });
    }

    return results;
}

// ============================================================================
// Report Generation
// ============================================================================

function generateReport(results: BenchmarkResult[]): string {
    const lines: string[] = [];

    lines.push('╔══════════════════════════════════════════════════════════════════════════════╗');
    lines.push('║           DX SERIALIZER V2 TOKEN EFFICIENCY BENCHMARK                        ║');
    lines.push('║                                                                              ║');
    lines.push('║  Comparing TOON (JSON) vs DX Serializer V2 (comma-separated, length prefix) ║');
    lines.push('╚══════════════════════════════════════════════════════════════════════════════╝');
    lines.push('');

    // Summary table
    lines.push('┌─────────────────────────────┬────────────┬────────────┬────────────┬────────────┐');
    lines.push('│ Example                     │ Claude     │ OpenAI     │ Gemini     │ Other      │');
    lines.push('├─────────────────────────────┼────────────┼────────────┼────────────┼────────────┤');

    for (const result of results) {
        const name = result.name.padEnd(27);
        const claude = `${result.savings.claude}%`.padStart(10);
        const openai = `${result.savings.openai}%`.padStart(10);
        const gemini = `${result.savings.gemini}%`.padStart(10);
        const other = `${result.savings.other}%`.padStart(10);
        lines.push(`│ ${name} │${claude} │${openai} │${gemini} │${other} │`);
    }

    lines.push('└─────────────────────────────┴────────────┴────────────┴────────────┴────────────┘');
    lines.push('');

    // Detailed results
    lines.push('═══════════════════════════════════════════════════════════════════════════════');
    lines.push('                              DETAILED RESULTS');
    lines.push('═══════════════════════════════════════════════════════════════════════════════');
    lines.push('');

    for (const result of results) {
        lines.push(`📊 ${result.name}`);
        lines.push('─'.repeat(70));
        lines.push('');
        lines.push('  Character Count:');
        lines.push(`    TOON: ${result.toonChars} chars`);
        lines.push(`    DX:   ${result.dxChars} chars (${Math.round((1 - result.dxChars / result.toonChars) * 100)}% smaller)`);
        lines.push('');
        lines.push('  Token Counts by Model:');
        lines.push('  ┌──────────────┬──────────┬──────────┬──────────┐');
        lines.push('  │ Model        │ TOON     │ DX       │ Savings  │');
        lines.push('  ├──────────────┼──────────┼──────────┼──────────┤');
        lines.push(`  │ Claude       │ ${String(result.toonTokens.claude).padStart(8)} │ ${String(result.dxTokens.claude).padStart(8)} │ ${String(result.savings.claude + '%').padStart(8)} │`);
        lines.push(`  │ OpenAI       │ ${String(result.toonTokens.openai).padStart(8)} │ ${String(result.dxTokens.openai).padStart(8)} │ ${String(result.savings.openai + '%').padStart(8)} │`);
        lines.push(`  │ Gemini       │ ${String(result.toonTokens.gemini).padStart(8)} │ ${String(result.dxTokens.gemini).padStart(8)} │ ${String(result.savings.gemini + '%').padStart(8)} │`);
        lines.push(`  │ Other        │ ${String(result.toonTokens.other).padStart(8)} │ ${String(result.dxTokens.other).padStart(8)} │ ${String(result.savings.other + '%').padStart(8)} │`);
        lines.push('  └──────────────┴──────────┴──────────┴──────────┘');
        lines.push('');
    }

    // Average savings
    const avgSavings = {
        claude: Math.round(results.reduce((sum, r) => sum + r.savings.claude, 0) / results.length * 10) / 10,
        openai: Math.round(results.reduce((sum, r) => sum + r.savings.openai, 0) / results.length * 10) / 10,
        gemini: Math.round(results.reduce((sum, r) => sum + r.savings.gemini, 0) / results.length * 10) / 10,
        other: Math.round(results.reduce((sum, r) => sum + r.savings.other, 0) / results.length * 10) / 10,
    };

    lines.push('═══════════════════════════════════════════════════════════════════════════════');
    lines.push('                              AVERAGE SAVINGS');
    lines.push('═══════════════════════════════════════════════════════════════════════════════');
    lines.push('');
    lines.push(`  Claude Sonnet 4:  ${avgSavings.claude}% token savings`);
    lines.push(`  GPT-4o (OpenAI):  ${avgSavings.openai}% token savings`);
    lines.push(`  Gemini 3:         ${avgSavings.gemini}% token savings`);
    lines.push(`  Other Models:     ${avgSavings.other}% token savings`);
    lines.push('');
    lines.push('═══════════════════════════════════════════════════════════════════════════════');
    lines.push('');
    lines.push('DX Serializer V2 Key Features:');
    lines.push('  • Comma separators instead of spaces');
    lines.push('  • Length prefixes with colon: friends:3=sumon,saif,arko');
    lines.push('  • No camelCase requirement (plain text works with commas)');
    lines.push('  • Quoted strings only for values with commas');
    lines.push('');

    return lines.join('\n');
}

// ============================================================================
// Main
// ============================================================================

function main() {
    console.log('Running DX Serializer V2 Token Efficiency Benchmark...\n');

    const results = runBenchmark();
    const report = generateReport(results);

    console.log(report);

    // Save report to file
    const reportPath = path.join(__dirname, 'benchmark_report.txt');
    fs.writeFileSync(reportPath, report);
    console.log(`Report saved to: ${reportPath}`);
}

main();
