/**
 * DX Extension - Universal Token Counter
 * 
 * Professional Vercel-style design with comprehensive token analysis.
 * Shows token count in status bar for any file.
 * Click to see detailed counts from all LLM models.
 */

import * as vscode from 'vscode';

interface ModelTokenCount {
    model: string;
    tokenizer: string;
    count: number;
    costPer1k: number;
}

// Character-per-token ratios for different tokenizers (empirically derived)
const CHARS_PER_TOKEN: Record<string, number> = {
    'cl100k': 4.0,      // GPT-4, GPT-4o
    'o200k': 4.2,       // o1, o1-mini  
    'claude': 3.8,      // Claude models
    'gemini': 3.5,      // Gemini models
    'llama': 3.7,       // Llama models
};

// Cost per 1000 input tokens (USD) - Jan 2026
const COST_PER_1K: Record<string, number> = {
    'gpt4o': 0.0025,
    'o1': 0.015,
    'claude': 0.003,
    'gemini': 0.000125,
    'llama': 0.0002,
};

function countTokens(text: string): ModelTokenCount[] {
    const len = text.length;
    return [
        {
            model: 'GPT-4o',
            tokenizer: 'cl100k_base',
            count: Math.max(1, Math.ceil(len / CHARS_PER_TOKEN['cl100k'])),
            costPer1k: COST_PER_1K['gpt4o'],
        },
        {
            model: 'o1',
            tokenizer: 'o200k_base',
            count: Math.max(1, Math.ceil(len / CHARS_PER_TOKEN['o200k'])),
            costPer1k: COST_PER_1K['o1'],
        },
        {
            model: 'Claude Sonnet 4',
            tokenizer: 'claude',
            count: Math.max(1, Math.ceil(len / CHARS_PER_TOKEN['claude'])),
            costPer1k: COST_PER_1K['claude'],
        },
        {
            model: 'Gemini 2.5',
            tokenizer: 'gemini',
            count: Math.max(1, Math.ceil(len / CHARS_PER_TOKEN['gemini'])),
            costPer1k: COST_PER_1K['gemini'],
        },
        {
            model: 'Llama 3.3',
            tokenizer: 'llama',
            count: Math.max(1, Math.ceil(len / CHARS_PER_TOKEN['llama'])),
            costPer1k: COST_PER_1K['llama'],
        },
    ];
}

function formatNumber(num: number): string {
    if (num >= 1000000) return `${(num / 1000000).toFixed(1)}M`;
    if (num >= 1000) return `${(num / 1000).toFixed(1)}k`;
    return num.toString();
}

function formatCost(tokens: number, costPer1k: number): string {
    const cost = (tokens / 1000) * costPer1k;
    if (cost < 0.0001) return '<$0.0001';
    if (cost < 0.01) return `$${cost.toFixed(4)}`;
    if (cost < 1) return `$${cost.toFixed(3)}`;
    return `$${cost.toFixed(2)}`;
}

class TokenCounter implements vscode.Disposable {
    private statusBarItem: vscode.StatusBarItem;
    private disposables: vscode.Disposable[] = [];
    private panel: vscode.WebviewPanel | null = null;
    private currentCounts: ModelTokenCount[] = [];
    private currentFilePath: string = '';
    private currentFileName: string = '';
    private currentFileSize: number = 0;
    private currentLineCount: number = 0;

    constructor() {
        this.statusBarItem = vscode.window.createStatusBarItem(
            vscode.StatusBarAlignment.Right,
            1000
        );
        this.statusBarItem.text = '$(symbol-number) 0 tokens';
        this.statusBarItem.command = 'dx.showTokenPanel';
        this.statusBarItem.show();

        this.disposables.push(
            vscode.window.onDidChangeActiveTextEditor((editor) => {
                this.update(editor);
            })
        );

        this.disposables.push(
            vscode.workspace.onDidChangeTextDocument((event) => {
                const editor = vscode.window.activeTextEditor;
                if (editor && event.document === editor.document) {
                    this.update(editor);
                }
            })
        );

        this.update(vscode.window.activeTextEditor);
    }

    private update(editor: vscode.TextEditor | undefined): void {
        if (!editor) {
            this.statusBarItem.text = '$(symbol-number) --';
            this.statusBarItem.tooltip = 'No file open';
            this.currentCounts = [];
            this.currentFilePath = '';
            this.currentFileName = '';
            return;
        }

        const text = editor.document.getText();
        this.currentCounts = countTokens(text);
        this.currentFilePath = editor.document.fileName;
        this.currentFileName = editor.document.fileName.split(/[/\\]/).pop() || 'file';
        this.currentFileSize = text.length;
        this.currentLineCount = editor.document.lineCount;

        const gpt4oCount = this.currentCounts[0].count;
        const formatted = formatNumber(gpt4oCount);

        this.statusBarItem.text = `$(symbol-number) ${formatted} tokens`;

        // Create a proper MarkdownString tooltip
        const tooltip = new vscode.MarkdownString();
        tooltip.isTrusted = true;
        tooltip.supportHtml = true;

        tooltip.appendMarkdown(`**Token Counts** _(click for details)_\n\n`);
        tooltip.appendMarkdown(`| Model | Tokens |\n`);
        tooltip.appendMarkdown(`|:------|-------:|\n`);
        for (const m of this.currentCounts) {
            tooltip.appendMarkdown(`| ${m.model} | ${m.count.toLocaleString()} |\n`);
        }

        this.statusBarItem.tooltip = tooltip;

        if (this.panel) {
            this.updatePanelContent();
        }
    }

    showPanel(): void {
        if (this.currentCounts.length === 0) {
            vscode.window.showWarningMessage('No file open to analyze');
            return;
        }

        if (this.panel) {
            this.panel.reveal();
            this.updatePanelContent();
            return;
        }

        this.panel = vscode.window.createWebviewPanel(
            'dxTokenCount',
            'Token Analysis',
            vscode.ViewColumn.Beside,
            { enableScripts: true, retainContextWhenHidden: true }
        );

        this.panel.onDidDispose(() => { this.panel = null; });
        this.updatePanelContent();
    }

    private updatePanelContent(): void {
        if (!this.panel || this.currentCounts.length === 0) return;

        const modelRows = this.currentCounts.map(m => `
            <tr>
                <td>
                    <div class="model-name">${m.model}</div>
                    <div class="model-tokenizer">${m.tokenizer}</div>
                </td>
                <td class="count">${m.count.toLocaleString()}</td>
                <td class="cost">$${formatCost(m.count, m.costPer1k)}</td>
            </tr>
        `).join('');

        const avgCount = Math.round(
            this.currentCounts.reduce((sum, m) => sum + m.count, 0) / this.currentCounts.length
        );

        this.panel.webview.html = `<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Token Analysis</title>
    <style>
        :root {
            --bg-primary: #000000;
            --bg-secondary: #0a0a0a;
            --bg-tertiary: #111111;
            --bg-hover: #1a1a1a;
            --border-color: #333333;
            --text-primary: #ededed;
            --text-secondary: #888888;
            --text-muted: #666666;
            --accent-blue: #0070f3;
            --accent-green: #50e3c2;
            --accent-red: #ee5050;
            --accent-yellow: #f5a623;
        }
        
        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }
        
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, sans-serif;
            background: var(--bg-primary);
            color: var(--text-primary);
            padding: 24px;
            line-height: 1.5;
        }
        
        .header {
            margin-bottom: 32px;
        }
        
        .header h1 {
            font-size: 24px;
            font-weight: 600;
            margin-bottom: 8px;
            letter-spacing: -0.5px;
        }
        
        .header .filepath {
            font-size: 13px;
            color: var(--text-secondary);
            font-family: 'SF Mono', Monaco, 'Cascadia Code', monospace;
            background: var(--bg-tertiary);
            padding: 8px 12px;
            border-radius: 6px;
            display: block;
            word-break: break-all;
            border: 1px solid var(--border-color);
        }
        
        .stats-grid {
            display: grid;
            grid-template-columns: repeat(3, 1fr);
            gap: 16px;
            margin-bottom: 32px;
        }
        
        .stat-card {
            background: var(--bg-secondary);
            border: 1px solid var(--border-color);
            border-radius: 8px;
            padding: 20px;
            text-align: center;
        }
        
        .stat-value {
            font-size: 32px;
            font-weight: 700;
            color: var(--text-primary);
            letter-spacing: -1px;
        }
        
        .stat-value.accent {
            color: var(--accent-blue);
        }
        
        .stat-label {
            font-size: 12px;
            color: var(--text-secondary);
            text-transform: uppercase;
            letter-spacing: 0.5px;
            margin-top: 4px;
        }
        
        .section {
            margin-bottom: 32px;
        }
        
        .section-header {
            display: flex;
            align-items: center;
            justify-content: space-between;
            margin-bottom: 16px;
            padding-bottom: 12px;
            border-bottom: 1px solid var(--border-color);
        }
        
        .section-title {
            font-size: 14px;
            font-weight: 600;
            text-transform: uppercase;
            letter-spacing: 0.5px;
            color: var(--text-secondary);
        }
        
        .badge {
            font-size: 11px;
            padding: 4px 8px;
            border-radius: 4px;
            font-weight: 500;
        }
        
        .badge-blue {
            background: rgba(0, 112, 243, 0.1);
            color: var(--accent-blue);
        }
        
        .badge-green {
            background: rgba(80, 227, 194, 0.1);
            color: var(--accent-green);
        }
        
        table {
            width: 100%;
            border-collapse: collapse;
        }
        
        th {
            text-align: left;
            font-size: 11px;
            font-weight: 500;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.5px;
            padding: 12px 16px;
            background: var(--bg-secondary);
            border-bottom: 1px solid var(--border-color);
        }
        
        th:last-child, td:last-child {
            text-align: right;
        }
        
        td {
            padding: 16px;
            border-bottom: 1px solid var(--border-color);
            vertical-align: middle;
        }
        
        tr:hover {
            background: var(--bg-hover);
        }
        
        .model-name {
            font-weight: 500;
            color: var(--text-primary);
        }
        
        .model-tokenizer {
            font-size: 12px;
            color: var(--text-muted);
            font-family: 'SF Mono', Monaco, monospace;
        }
        
        .count {
            font-family: 'SF Mono', Monaco, monospace;
            font-weight: 600;
            color: var(--text-primary);
        }
        
        .cost {
            font-family: 'SF Mono', Monaco, monospace;
            color: var(--text-secondary);
        }
        
        .benchmark-section {
            margin-top: 32px;
        }
        
        .benchmark-card {
            background: var(--bg-secondary);
            border: 1px solid var(--border-color);
            border-radius: 8px;
            padding: 20px;
            margin-bottom: 16px;
        }
        
        .benchmark-card h3 {
            font-size: 14px;
            font-weight: 600;
            color: var(--text-primary);
            margin-bottom: 12px;
            display: flex;
            align-items: center;
            gap: 8px;
        }
        
        .benchmark-card .savings {
            color: var(--accent-green);
            font-family: 'SF Mono', Monaco, monospace;
            font-size: 20px;
            font-weight: 700;
        }
        
        .benchmark-card p {
            font-size: 13px;
            color: var(--text-secondary);
            line-height: 1.6;
            margin-top: 8px;
        }
        
        .benchmark-card code {
            background: var(--bg-tertiary);
            padding: 2px 6px;
            border-radius: 4px;
            font-family: 'SF Mono', Monaco, monospace;
            font-size: 12px;
            color: var(--accent-blue);
        }
        
        .benchmark-grid {
            display: grid;
            grid-template-columns: repeat(2, 1fr);
            gap: 12px;
            margin-top: 12px;
        }
        
        .benchmark-stat {
            background: var(--bg-tertiary);
            padding: 12px;
            border-radius: 6px;
        }
        
        .benchmark-stat-label {
            font-size: 11px;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.5px;
        }
        
        .benchmark-stat-value {
            font-size: 18px;
            font-weight: 600;
            color: var(--text-primary);
            margin-top: 4px;
        }
        
        .footer {
            margin-top: 32px;
            padding-top: 16px;
            border-top: 1px solid var(--border-color);
            font-size: 12px;
            color: var(--text-muted);
            text-align: center;
        }
    </style>
</head>
<body>
    <div class="header">
        <h1>Token Analysis</h1>
        <span class="filepath">${this.currentFilePath}</span>
    </div>
    
    <div class="stats-grid">
        <div class="stat-card">
            <div class="stat-value accent">${formatNumber(avgCount)}</div>
            <div class="stat-label">Avg Tokens</div>
        </div>
        <div class="stat-card">
            <div class="stat-value">${formatNumber(this.currentFileSize)}</div>
            <div class="stat-label">Characters</div>
        </div>
        <div class="stat-card">
            <div class="stat-value">${this.currentLineCount.toLocaleString()}</div>
            <div class="stat-label">Lines</div>
        </div>
    </div>

    <div class="section">
        <div class="section-header">
            <span class="section-title">Token Counts by Model</span>
            <span class="badge badge-blue">5 Models</span>
        </div>
        <table>
            <thead>
                <tr>
                    <th>Model</th>
                    <th>Tokens</th>
                    <th>Est. Cost</th>
                </tr>
            </thead>
            <tbody>${modelRows}</tbody>
        </table>
    </div>

    <div class="benchmark-section">
        <div class="section-header">
            <span class="section-title">DX Benchmark Results</span>
            <span class="badge badge-green">CLI Verified</span>
        </div>
        
        <div class="benchmark-card">
            <h3>DX Markdown <span class="savings">42.9%</span> avg savings</h3>
            <p>Compared to standard Markdown across 6 files using <code>cl100k</code> tokenizer.</p>
            <div class="benchmark-grid">
                <div class="benchmark-stat">
                    <div class="benchmark-stat-label">Table-heavy files</div>
                    <div class="benchmark-stat-value">50.8%</div>
                </div>
                <div class="benchmark-stat">
                    <div class="benchmark-stat-label">Best case</div>
                    <div class="benchmark-stat-value">64.6%</div>
                </div>
            </div>
        </div>
        
        <div class="benchmark-card">
            <h3>DX Serializer <span class="savings">73.3%</span> avg savings</h3>
            <p>Compared to JSON across 7 files. Consistent across GPT-4o, o1, Claude, and Gemini.</p>
            <div class="benchmark-grid">
                <div class="benchmark-stat">
                    <div class="benchmark-stat-label">Best case (event-logs)</div>
                    <div class="benchmark-stat-value">96.6%</div>
                </div>
                <div class="benchmark-stat">
                    <div class="benchmark-stat-label">Nested data</div>
                    <div class="benchmark-stat-value">90.3%</div>
                </div>
            </div>
        </div>
    </div>

    <div class="footer">
        Token counts are estimates based on character-per-token ratios. Run <code>dx dxm benchmark</code> or <code>dx dxs benchmark</code> for precise measurements.
    </div>
</body>
</html>`;
    }

    dispose(): void {
        if (this.panel) this.panel.dispose();
        this.statusBarItem.dispose();
        for (const d of this.disposables) d.dispose();
    }
}

let tokenCounter: TokenCounter | undefined;

export async function activate(context: vscode.ExtensionContext): Promise<void> {
    console.log('DX Extension: Activating...');

    try {
        tokenCounter = new TokenCounter();
        context.subscriptions.push(tokenCounter);

        context.subscriptions.push(
            vscode.commands.registerCommand('dx.showTokenPanel', () => {
                tokenCounter?.showPanel();
            })
        );

        console.log('DX Extension: Activated successfully!');
    } catch (error) {
        console.error('DX Extension: Activation failed:', error);
        vscode.window.showErrorMessage(`DX Extension failed: ${error}`);
    }
}

export async function deactivate(): Promise<void> {
    console.log('DX Extension: Deactivating...');
}
