/**
 * DX Serializer Token Efficiency Benchmark
 * 
 * Compares token counts between TOON and DX Serializer (.dsr) formats
 * across 4 different tokenizers: Claude, OpenAI, Gemini, and Other
 * 
 * Usage: node benchmark.js
 */

const fs = require('fs');
const path = require('path');

// Character-per-token ratios for different models
const TOKENIZERS = {
    claude: { name: 'Claude', ratio: 3.8 },
    openai: { name: 'OpenAI (GPT-4)', ratio: 4.0 },
    gemini: { name: 'Gemini', ratio: 3.5 },
    other: { name: 'Other Models', ratio: 3.7 },
};

function countTokens(content, ratio) {
    return Math.max(1, Math.ceil(content.length / ratio));
}

function createBar(value, maxValue, width = 20) {
    const filled = Math.round((value / maxValue) * width);
    return '█'.repeat(filled) + '░'.repeat(width - filled);
}

function runBenchmark() {
    const examples = [
        {
            name: 'Mixed structure (objects + arrays + tables)',
            emoji: '🎯',
            toon: 'example1_mixed.toon',
            dsr: 'example1_mixed.dsr'
        },
        {
            name: 'Nested objects in tables',
            emoji: '🔗',
            toon: 'example2_nested.toon',
            dsr: 'example2_nested.dsr'
        },
        {
            name: 'Deep nesting with embedded arrays',
            emoji: '📦',
            toon: 'example3_deep.toon',
            dsr: 'example3_deep.dsr'
        },
        {
            name: 'Simple configuration',
            emoji: '⚙️',
            toon: 'example4_config.toon',
            dsr: 'example4_config.dsr'
        },
    ];

    const results = [];

    for (const example of examples) {
        const toonPath = path.join(__dirname, example.toon);
        const dsrPath = path.join(__dirname, example.dsr);

        const toonContent = fs.readFileSync(toonPath, 'utf-8');
        const dsrContent = fs.readFileSync(dsrPath, 'utf-8');

        const tokensByModel = {};
        for (const [key, tokenizer] of Object.entries(TOKENIZERS)) {
            tokensByModel[key] = {
                toon: countTokens(toonContent, tokenizer.ratio),
                dsr: countTokens(dsrContent, tokenizer.ratio),
            };
            tokensByModel[key].savings = ((tokensByModel[key].toon - tokensByModel[key].dsr) / tokensByModel[key].toon) * 100;
        }

        results.push({
            name: example.name,
            emoji: example.emoji,
            toonChars: toonContent.length,
            dsrChars: dsrContent.length,
            tokensByModel,
        });
    }

    return results;
}

function generateMarkdownReport(results) {
    const lines = [];

    lines.push('# DX Serializer Token Efficiency Benchmark');
    lines.push('');
    lines.push('Comparing TOON format vs DX Serializer (.dsr) format on 4 example datasets.');
    lines.push('');
    lines.push('> **Key Rule:** Use commas as separators when text contains spaces, use spaces otherwise.');
    lines.push('');

    // Results by tokenizer
    for (const [tokenizerKey, tokenizer] of Object.entries(TOKENIZERS)) {
        lines.push(`## ${tokenizer.name} Tokenizer`);
        lines.push('');
        lines.push('```');

        const maxTokens = Math.max(...results.map(r => Math.max(r.tokensByModel[tokenizerKey].toon, r.tokensByModel[tokenizerKey].dsr)));

        for (const result of results) {
            const tm = result.tokensByModel[tokenizerKey];
            const savingsStr = tm.savings > 0
                ? `(−${tm.savings.toFixed(1)}% vs TOON)`
                : `(+${Math.abs(tm.savings).toFixed(1)}% vs TOON)`;

            lines.push(`${result.emoji} ${result.name}`);
            lines.push(`   │`);
            lines.push(`   TOON               ${createBar(tm.toon, maxTokens)}    ${String(tm.toon).padStart(5)} tokens`);
            lines.push(`   DX Serializer      ${createBar(tm.dsr, maxTokens)}    ${String(tm.dsr).padStart(5)} tokens   ${savingsStr}`);
            lines.push('');
        }

        // Total for this tokenizer
        const totalToon = results.reduce((sum, r) => sum + r.tokensByModel[tokenizerKey].toon, 0);
        const totalDsr = results.reduce((sum, r) => sum + r.tokensByModel[tokenizerKey].dsr, 0);
        const totalSavings = ((totalToon - totalDsr) / totalToon) * 100;

        lines.push('──────────────────────────────────────────────────────────────────────');
        lines.push(`📊 Total`);
        lines.push(`   │`);
        lines.push(`   TOON               ${createBar(totalToon, totalToon)}    ${String(totalToon).padStart(5)} tokens`);
        lines.push(`   DX Serializer      ${createBar(totalDsr, totalToon)}    ${String(totalDsr).padStart(5)} tokens   (−${totalSavings.toFixed(1)}% vs TOON)`);
        lines.push('```');
        lines.push('');
    }

    // Summary table across all tokenizers
    lines.push('## Summary: Average Savings by Tokenizer');
    lines.push('');
    lines.push('| Tokenizer | TOON Total | DX Serializer Total | Savings |');
    lines.push('|-----------|------------|---------------------|---------|');

    for (const [tokenizerKey, tokenizer] of Object.entries(TOKENIZERS)) {
        const totalToon = results.reduce((sum, r) => sum + r.tokensByModel[tokenizerKey].toon, 0);
        const totalDsr = results.reduce((sum, r) => sum + r.tokensByModel[tokenizerKey].dsr, 0);
        const totalSavings = ((totalToon - totalDsr) / totalToon) * 100;
        lines.push(`| ${tokenizer.name} | ${totalToon} tokens | ${totalDsr} tokens | **−${totalSavings.toFixed(1)}%** |`);
    }
    lines.push('');

    // Detailed per-example table
    lines.push('## Detailed Comparison (OpenAI Tokenizer)');
    lines.push('');
    lines.push('| Example | TOON | DX Serializer | Savings |');
    lines.push('|---------|------|---------------|---------|');

    for (const result of results) {
        const tm = result.tokensByModel.openai;
        const savingsStr = tm.savings > 0
            ? `−${tm.savings.toFixed(1)}%`
            : `+${Math.abs(tm.savings).toFixed(1)}%`;
        lines.push(`| ${result.emoji} ${result.name} | ${tm.toon} tokens | ${tm.dsr} tokens | **${savingsStr}** |`);
    }

    const totalToon = results.reduce((sum, r) => sum + r.tokensByModel.openai.toon, 0);
    const totalDsr = results.reduce((sum, r) => sum + r.tokensByModel.openai.dsr, 0);
    const totalSavings = ((totalToon - totalDsr) / totalToon) * 100;
    lines.push(`| **Total** | **${totalToon} tokens** | **${totalDsr} tokens** | **−${totalSavings.toFixed(1)}%** |`);
    lines.push('');

    // Format examples
    lines.push('## Format Examples');
    lines.push('');
    lines.push('<details>');
    lines.push('<summary><strong>Show side-by-side examples</strong></summary>');
    lines.push('');

    const examples = [
        { name: 'Mixed Structure', toon: 'example1_mixed.toon', dsr: 'example1_mixed.dsr' },
        { name: 'Simple Config', toon: 'example4_config.toon', dsr: 'example4_config.dsr' },
    ];

    for (const ex of examples) {
        const toonContent = fs.readFileSync(path.join(__dirname, ex.toon), 'utf-8').trim();
        const dsrContent = fs.readFileSync(path.join(__dirname, ex.dsr), 'utf-8').trim();

        lines.push(`### ${ex.name}`);
        lines.push('');
        lines.push('**TOON:**');
        lines.push('```yaml');
        lines.push(toonContent);
        lines.push('```');
        lines.push('');
        lines.push('**DX Serializer (.dsr):**');
        lines.push('```');
        lines.push(dsrContent);
        lines.push('```');
        lines.push('');
    }

    lines.push('</details>');
    lines.push('');

    // Key differences
    lines.push('## Key Differences');
    lines.push('');
    lines.push('| Feature | TOON | DX Serializer |');
    lines.push('|---------|------|---------------|');
    lines.push('| Separator (with spaces in text) | Comma `,` | Comma `,` |');
    lines.push('| Separator (no spaces in text) | Comma `,` | Space ` ` |');
    lines.push('| Array length | `[N]{fields}:` | `:N=` or `(schema)[` |');
    lines.push('| Object syntax | YAML-like indentation | `name[key=value]` |');
    lines.push('| Nested objects | `{key: value}` | `(value,value)` |');
    lines.push('| Quotes | Always for strings with commas | Only when ambiguous |');
    lines.push('');

    return lines.join('\n');
}

function printConsoleReport(results) {
    console.log('╔══════════════════════════════════════════════════════════════════════════════╗');
    console.log('║              DX SERIALIZER vs TOON TOKEN EFFICIENCY                          ║');
    console.log('╚══════════════════════════════════════════════════════════════════════════════╝');
    console.log('');

    // Print summary for each tokenizer
    console.log('┌─────────────────────────────┬────────────┬────────────┬────────────┬────────────┐');
    console.log('│ Example                     │ Claude     │ OpenAI     │ Gemini     │ Other      │');
    console.log('├─────────────────────────────┼────────────┼────────────┼────────────┼────────────┤');

    for (const result of results) {
        const name = result.name.substring(0, 27).padEnd(27);
        const claude = `−${result.tokensByModel.claude.savings.toFixed(1)}%`.padStart(10);
        const openai = `−${result.tokensByModel.openai.savings.toFixed(1)}%`.padStart(10);
        const gemini = `−${result.tokensByModel.gemini.savings.toFixed(1)}%`.padStart(10);
        const other = `−${result.tokensByModel.other.savings.toFixed(1)}%`.padStart(10);
        console.log(`│ ${name} │${claude} │${openai} │${gemini} │${other} │`);
    }

    console.log('├─────────────────────────────┼────────────┼────────────┼────────────┼────────────┤');

    // Calculate totals
    const totals = {};
    for (const tokenizerKey of Object.keys(TOKENIZERS)) {
        const totalToon = results.reduce((sum, r) => sum + r.tokensByModel[tokenizerKey].toon, 0);
        const totalDsr = results.reduce((sum, r) => sum + r.tokensByModel[tokenizerKey].dsr, 0);
        totals[tokenizerKey] = ((totalToon - totalDsr) / totalToon) * 100;
    }

    const totalClaude = `−${totals.claude.toFixed(1)}%`.padStart(10);
    const totalOpenai = `−${totals.openai.toFixed(1)}%`.padStart(10);
    const totalGemini = `−${totals.gemini.toFixed(1)}%`.padStart(10);
    const totalOther = `−${totals.other.toFixed(1)}%`.padStart(10);
    console.log(`│ ${'TOTAL SAVINGS'.padEnd(27)} │${totalClaude} │${totalOpenai} │${totalGemini} │${totalOther} │`);
    console.log('└─────────────────────────────┴────────────┴────────────┴────────────┴────────────┘');
    console.log('');
}

function main() {
    console.log('Running DX Serializer Token Efficiency Benchmark...\n');

    const results = runBenchmark();

    // Print console report
    printConsoleReport(results);

    // Generate and save markdown report
    const report = generateMarkdownReport(results);
    const reportPath = path.join(__dirname, 'token-efficiency.md');
    fs.writeFileSync(reportPath, report);

    console.log(`Report saved to: ${reportPath}`);
}

main();
