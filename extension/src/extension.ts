/**
 * DX Extension - Universal Token Counter
 * 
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

// Character-per-token ratios for different tokenizers
const CHARS_PER_TOKEN: Record<string, number> = {
    'cl100k': 4.0,      // GPT-4, GPT-4o
    'o200k': 4.2,       // o1, o1-mini
    'claude': 3.8,      // Claude models
    'gemini': 3.5,      // Gemini models
    'llama': 3.7,       // Llama models
};

// Cost per 1000 input tokens (USD)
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
            model: 'Gemini 3',
            tokenizer: 'gemini',
            count: Math.max(1, Math.ceil(len / CHARS_PER_TOKEN['gemini'])),
            costPer1k: COST_PER_1K['gemini'],
        },
        {
            model: 'Llama 3',
            tokenizer: 'llama',
            count: Math.max(1, Math.ceil(len / CHARS_PER_TOKEN['llama'])),
            costPer1k: COST_PER_1K['llama'],
        },
    ];
}

function formatCost(tokens: number, costPer1k: number): string {
    const cost = (tokens / 1000) * costPer1k;
    if (cost < 0.0001) return '<$0.0001';
    if (cost < 0.01) return `$${cost.toFixed(4)}`;
    return `$${cost.toFixed(3)}`;
}

class TokenCounter implements vscode.Disposable {
    private statusBarItem: vscode.StatusBarItem;
    private disposables: vscode.Disposable[] = [];
    private panel: vscode.WebviewPanel | null = null;
    private currentCounts: ModelTokenCount[] = [];
    private currentFileName: string = '';

    constructor() {
        this.statusBarItem = vscode.window.createStatusBarItem(
            vscode.StatusBarAlignment.Right,
            1000
        );
        this.statusBarItem.text = '$(symbol-number) 0 tokens';
        this.statusBarItem.tooltip = 'Click to see token counts for all models';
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
            this.currentCounts = [];
            this.currentFileName = '';
            return;
        }

        const text = editor.document.getText();
        this.currentCounts = countTokens(text);
        this.currentFileName = editor.document.fileName.split(/[/\\]/).pop() || 'file';

        // Show GPT-4o count in status bar
        const gpt4oCount = this.currentCounts[0].count;
        const formatted = gpt4oCount >= 1000
            ? `${(gpt4oCount / 1000).toFixed(1)}k`
            : gpt4oCount.toString();

        this.statusBarItem.text = `$(symbol-number) ${formatted} tokens`;

        // Update tooltip with all counts
        const tooltipLines = ['Token Counts (click for details)', '─'.repeat(30)];
        for (const m of this.currentCounts) {
            tooltipLines.push(`${m.model.padEnd(16)} ${m.count.toLocaleString()} tokens`);
        }
        this.statusBarItem.tooltip = tooltipLines.join('\n');

        // Update panel if open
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
            'Token Count',
            vscode.ViewColumn.Beside,
            { enableScripts: true, retainContextWhenHidden: true }
        );

        this.panel.onDidDispose(() => { this.panel = null; });
        this.updatePanelContent();
    }

    private updatePanelContent(): void {
        if (!this.panel || this.currentCounts.length === 0) return;

        const rows = this.currentCounts.map(m => `
            <tr>
                <td>${m.model}</td>
                <td>${m.tokenizer}</td>
                <td class="count">${m.count.toLocaleString()}</td>
                <td class="cost">${formatCost(m.count, m.costPer1k)}</td>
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
    <title>Token Count</title>
    <style>
        body {
            font-family: var(--vscode-font-family);
            padding: 20px;
            color: var(--vscode-foreground);
            background-color: var(--vscode-editor-background);
        }
        h1 { 
            font-size: 1.4em; 
            margin-bottom: 5px; 
            border-bottom: 1px solid var(--vscode-panel-border); 
            padding-bottom: 10px; 
        }
        .filename { 
            font-size: 0.9em; 
            color: var(--vscode-descriptionForeground); 
            margin-bottom: 20px; 
        }
        .summary { 
            background-color: var(--vscode-editor-inactiveSelectionBackground); 
            padding: 15px; 
            border-radius: 4px; 
            margin-bottom: 20px; 
            text-align: center; 
        }
        .summary-count { 
            font-size: 2em; 
            font-weight: bold; 
            color: var(--vscode-textLink-foreground); 
        }
        .summary-label { 
            font-size: 0.9em; 
            color: var(--vscode-descriptionForeground); 
        }
        table { 
            width: 100%; 
            border-collapse: collapse; 
            margin-top: 10px; 
        }
        th, td { 
            padding: 10px 12px; 
            text-align: left; 
            border-bottom: 1px solid var(--vscode-panel-border); 
        }
        th { 
            font-weight: bold; 
            background-color: var(--vscode-editor-inactiveSelectionBackground); 
        }
        .count { 
            font-weight: bold; 
            text-align: right; 
            font-family: var(--vscode-editor-font-family); 
        }
        .cost { 
            text-align: right; 
            color: var(--vscode-descriptionForeground); 
            font-family: var(--vscode-editor-font-family); 
        }
        tr:hover { 
            background-color: var(--vscode-list-hoverBackground); 
        }
        .note { 
            margin-top: 20px; 
            font-size: 0.85em; 
            color: var(--vscode-descriptionForeground); 
        }
    </style>
</head>
<body>
    <h1>Token Count</h1>
    <div class="filename">${this.currentFileName}</div>
    
    <div class="summary">
        <div class="summary-count">${avgCount.toLocaleString()}</div>
        <div class="summary-label">Average tokens across models</div>
    </div>

    <table>
        <thead>
            <tr>
                <th>Model</th>
                <th>Tokenizer</th>
                <th style="text-align: right">Tokens</th>
                <th style="text-align: right">Est. Cost</th>
            </tr>
        </thead>
        <tbody>${rows}</tbody>
    </table>

    <div class="note">
        Token counts are estimates based on character-per-token ratios.<br>
        Costs are for input tokens only (as of Jan 2026).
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
