/**
 * Universal Token Counter Status Bar
 * 
 * Displays token count for ANY open file in the VS Code status bar.
 * Click to see detailed token counts from all LLM models.
 * 
 * Supports:
 * - GPT-4o (cl100k_base)
 * - o1 (o200k_base)
 * - Claude Sonnet 4
 * - Gemini 3
 * - Llama 3
 */

import * as vscode from 'vscode';

/**
 * Token count result for a single model
 */
export interface ModelTokenCount {
  model: string;
  tokenizer: string;
  count: number;
  costPer1k?: number;
}

/**
 * All model token counts
 */
export interface AllModelTokenCounts {
  gpt4o: ModelTokenCount;
  o1: ModelTokenCount;
  claudeSonnet4: ModelTokenCount;
  gemini3: ModelTokenCount;
  llama3: ModelTokenCount;
}

/**
 * Character-per-token ratios for different tokenizers
 */
const CHARS_PER_TOKEN: Record<string, number> = {
  'cl100k': 4.0,
  'o200k': 4.2,
  'claude': 3.8,
  'gemini': 3.5,
  'llama': 3.7,
};

/**
 * Cost per 1000 input tokens (USD)
 */
const COST_PER_1K: Record<string, number> = {
  'gpt4o': 0.0025,
  'o1': 0.015,
  'claudeSonnet4': 0.003,
  'gemini3': 0.000125,
  'llama3': 0.0002,
};

function estimateTokenCount(text: string, tokenizer: string): number {
  const charsPerToken = CHARS_PER_TOKEN[tokenizer] || 4.0;
  return Math.max(1, Math.ceil(text.length / charsPerToken));
}

function countAllModelTokens(text: string): AllModelTokenCounts {
  return {
    gpt4o: {
      model: 'GPT-4o',
      tokenizer: 'cl100k_base',
      count: estimateTokenCount(text, 'cl100k'),
      costPer1k: COST_PER_1K['gpt4o'],
    },
    o1: {
      model: 'o1',
      tokenizer: 'o200k_base',
      count: estimateTokenCount(text, 'o200k'),
      costPer1k: COST_PER_1K['o1'],
    },
    claudeSonnet4: {
      model: 'Claude Sonnet 4',
      tokenizer: 'claude',
      count: estimateTokenCount(text, 'claude'),
      costPer1k: COST_PER_1K['claudeSonnet4'],
    },
    gemini3: {
      model: 'Gemini 3',
      tokenizer: 'gemini',
      count: estimateTokenCount(text, 'gemini'),
      costPer1k: COST_PER_1K['gemini3'],
    },
    llama3: {
      model: 'Llama 3',
      tokenizer: 'llama',
      count: estimateTokenCount(text, 'llama'),
      costPer1k: COST_PER_1K['llama3'],
    },
  };
}

function formatCost(tokens: number, costPer1k: number): string {
  const cost = (tokens / 1000) * costPer1k;
  if (cost < 0.0001) return '<$0.0001';
  if (cost < 0.01) return `$${cost.toFixed(4)}`;
  return `$${cost.toFixed(3)}`;
}

export class UniversalTokenCounterStatusBar implements vscode.Disposable {
  private statusBarItem: vscode.StatusBarItem;
  private disposables: vscode.Disposable[] = [];
  private currentCounts: AllModelTokenCounts | null = null;
  private currentFileName: string = '';
  private updateTimeout: NodeJS.Timeout | null = null;
  private panel: vscode.WebviewPanel | null = null;

  constructor() {
    this.statusBarItem = vscode.window.createStatusBarItem(
      vscode.StatusBarAlignment.Right,
      1000  // High priority to ensure visibility
    );
    this.statusBarItem.command = 'dx.showUniversalTokenPanel';
    this.statusBarItem.text = '$(symbol-number) tokens';
    this.statusBarItem.tooltip = 'Click to see token counts';
    this.statusBarItem.show();  // Show immediately

    this.disposables.push(
      vscode.window.onDidChangeActiveTextEditor((editor) => {
        this.updateForEditor(editor);
      })
    );

    this.disposables.push(
      vscode.workspace.onDidChangeTextDocument((event) => {
        const activeEditor = vscode.window.activeTextEditor;
        if (activeEditor && event.document === activeEditor.document) {
          this.debouncedUpdate(activeEditor);
        }
      })
    );

    this.updateForEditor(vscode.window.activeTextEditor);
  }

  private debouncedUpdate(editor: vscode.TextEditor): void {
    if (this.updateTimeout) clearTimeout(this.updateTimeout);
    this.updateTimeout = setTimeout(() => this.updateForEditor(editor), 300);
  }

  private updateForEditor(editor: vscode.TextEditor | undefined): void {
    if (!editor) {
      this.hide();
      return;
    }

    const content = editor.document.getText();
    const fileName = editor.document.fileName.split(/[/\\]/).pop() || 'file';

    this.currentCounts = countAllModelTokens(content);
    this.currentFileName = fileName;
    this.updateStatusBar();

    if (this.panel) this.updatePanelContent();
  }

  private updateStatusBar(): void {
    if (!this.currentCounts) {
      this.hide();
      return;
    }

    const count = this.currentCounts.gpt4o.count;
    const formattedCount = count >= 1000
      ? `${(count / 1000).toFixed(1)}k`
      : count.toString();

    this.statusBarItem.text = `$(symbol-number) ${formattedCount} tokens`;
    this.statusBarItem.tooltip = this.createTooltip();
    this.statusBarItem.show();
  }

  private createTooltip(): string {
    if (!this.currentCounts) return 'No file open';
    const c = this.currentCounts;
    return `Token Counts (click for details)
-----------------------------
GPT-4o:         ${c.gpt4o.count.toLocaleString()} tokens
o1:             ${c.o1.count.toLocaleString()} tokens
Claude Sonnet:  ${c.claudeSonnet4.count.toLocaleString()} tokens
Gemini 3:       ${c.gemini3.count.toLocaleString()} tokens
Llama 3:        ${c.llama3.count.toLocaleString()} tokens`;
  }

  showDetailPanel(): void {
    if (!this.currentCounts) {
      vscode.window.showWarningMessage('No file open to analyze');
      return;
    }

    if (this.panel) {
      this.panel.reveal();
      this.updatePanelContent();
      return;
    }

    this.panel = vscode.window.createWebviewPanel(
      'dxUniversalTokens',
      'Token Count',
      vscode.ViewColumn.Beside,
      { enableScripts: true, retainContextWhenHidden: true }
    );

    this.panel.onDidDispose(() => { this.panel = null; });
    this.updatePanelContent();
  }

  private updatePanelContent(): void {
    if (!this.panel || !this.currentCounts) return;
    this.panel.webview.html = this.getPanelHtml();
  }

  private getPanelHtml(): string {
    if (!this.currentCounts) return '';

    const c = this.currentCounts;
    const models = [c.gpt4o, c.o1, c.claudeSonnet4, c.gemini3, c.llama3];

    const rows = models.map(m => `
            <tr>
                <td>${m.model}</td>
                <td>${m.tokenizer}</td>
                <td class="count">${m.count.toLocaleString()}</td>
                <td class="cost">${formatCost(m.count, m.costPer1k || 0)}</td>
            </tr>
        `).join('');

    const avgCount = Math.round(
      (c.gpt4o.count + c.o1.count + c.claudeSonnet4.count + c.gemini3.count + c.llama3.count) / 5
    );

    return `<!DOCTYPE html>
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
        h1 { font-size: 1.4em; margin-bottom: 5px; border-bottom: 1px solid var(--vscode-panel-border); padding-bottom: 10px; }
        .filename { font-size: 0.9em; color: var(--vscode-descriptionForeground); margin-bottom: 20px; }
        .summary { background-color: var(--vscode-editor-inactiveSelectionBackground); padding: 15px; border-radius: 4px; margin-bottom: 20px; text-align: center; }
        .summary-count { font-size: 2em; font-weight: bold; color: var(--vscode-textLink-foreground); }
        .summary-label { font-size: 0.9em; color: var(--vscode-descriptionForeground); }
        table { width: 100%; border-collapse: collapse; margin-top: 10px; }
        th, td { padding: 10px 12px; text-align: left; border-bottom: 1px solid var(--vscode-panel-border); }
        th { font-weight: bold; background-color: var(--vscode-editor-inactiveSelectionBackground); }
        .count { font-weight: bold; text-align: right; font-family: var(--vscode-editor-font-family); }
        .cost { text-align: right; color: var(--vscode-descriptionForeground); font-family: var(--vscode-editor-font-family); }
        tr:hover { background-color: var(--vscode-list-hoverBackground); }
        .note { margin-top: 20px; font-size: 0.85em; color: var(--vscode-descriptionForeground); }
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
    <div class="note">Token counts are estimates based on character-per-token ratios. Costs are for input tokens only.</div>
</body>
</html>`;
  }

  hide(): void {
    this.statusBarItem.text = '$(symbol-number) --';
    this.statusBarItem.tooltip = 'No file open';
    this.currentCounts = null;
  }

  dispose(): void {
    if (this.updateTimeout) clearTimeout(this.updateTimeout);
    if (this.panel) this.panel.dispose();
    this.statusBarItem.dispose();
    for (const d of this.disposables) d.dispose();
    this.disposables = [];
  }
}

export function registerUniversalTokenCounterCommands(
  context: vscode.ExtensionContext,
  tokenCounter: UniversalTokenCounterStatusBar
): void {
  context.subscriptions.push(
    vscode.commands.registerCommand('dx.showUniversalTokenPanel', () => {
      tokenCounter.showDetailPanel();
    })
  );
}
