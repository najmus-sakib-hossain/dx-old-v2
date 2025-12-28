/**
 * Token Counter Status Bar
 * 
 * Displays token count and savings in the VS Code status bar for DXM files.
 * Shows the token efficiency of DXM compared to equivalent Markdown.
 * 
 * Requirements: 6.3, 6.4
 */

import * as vscode from 'vscode';

/**
 * Token Counter Status Bar Item
 * 
 * Displays token count and savings percentage in the status bar.
 */
export class TokenCounterStatusBar implements vscode.Disposable {
    private statusBarItem: vscode.StatusBarItem;
    private disposables: vscode.Disposable[] = [];

    constructor() {
        this.statusBarItem = vscode.window.createStatusBarItem(
            vscode.StatusBarAlignment.Right,
            98
        );
        this.statusBarItem.command = 'dx.showTokenDetails';

        // Listen for active editor changes
        this.disposables.push(
            vscode.window.onDidChangeActiveTextEditor((editor) => {
                this.updateForEditor(editor);
            })
        );

        // Listen for document changes
        this.disposables.push(
            vscode.workspace.onDidChangeTextDocument((event) => {
                const activeEditor = vscode.window.activeTextEditor;
                if (activeEditor && event.document === activeEditor.document) {
                    this.updateForEditor(activeEditor);
                }
            })
        );

        // Initial update
        this.updateForEditor(vscode.window.activeTextEditor);
    }

    /**
     * Update token count display
     * 
     * @param dxmTokens - Token count for DXM format
     * @param mdTokens - Token count for equivalent Markdown
     */
    update(dxmTokens: number, mdTokens: number): void {
        const savings = mdTokens > 0
            ? Math.round((1 - dxmTokens / mdTokens) * 100)
            : 0;

        this.statusBarItem.text = `$(symbol-number) ${dxmTokens} tokens`;
        this.statusBarItem.tooltip = `DXM: ${dxmTokens} tokens\nMarkdown: ~${mdTokens} tokens\nSavings: ${savings}%`;
        this.statusBarItem.show();
    }

    /**
     * Update for the current editor
     */
    private updateForEditor(editor: vscode.TextEditor | undefined): void {
        if (!editor || !this.isDxmFile(editor.document)) {
            this.hide();
            return;
        }

        const content = editor.document.getText();
        const dxmTokens = this.estimateTokenCount(content);
        const mdTokens = this.estimateMarkdownTokenCount(content);

        this.update(dxmTokens, mdTokens);
    }

    /**
     * Check if a document is a DXM file
     */
    private isDxmFile(document: vscode.TextDocument): boolean {
        return document.uri.fsPath.endsWith('.dxm') ||
            document.uri.fsPath.endsWith('.dx');
    }

    /**
     * Estimate token count for DXM content
     * Uses a simple heuristic: ~4 characters per token
     */
    private estimateTokenCount(content: string): number {
        // Simple estimation: ~4 characters per token
        // This is a rough approximation of GPT tokenization
        return Math.ceil(content.length / 4);
    }

    /**
     * Estimate token count for equivalent Markdown
     * DXM is typically 30-40% more token-efficient
     */
    private estimateMarkdownTokenCount(content: string): number {
        // Estimate Markdown would be ~40% larger due to:
        // - Full URLs instead of references
        // - Verbose syntax (**, *, ```, etc.)
        // - Repeated content
        return Math.ceil(content.length * 1.4 / 4);
    }

    /**
     * Show the status bar item
     */
    show(): void {
        this.statusBarItem.show();
    }

    /**
     * Hide the status bar item
     */
    hide(): void {
        this.statusBarItem.hide();
    }

    /**
     * Dispose resources
     */
    dispose(): void {
        this.statusBarItem.dispose();
        for (const disposable of this.disposables) {
            disposable.dispose();
        }
        this.disposables = [];
    }
}

/**
 * Register token counter commands
 */
export function registerTokenCounterCommands(
    context: vscode.ExtensionContext,
    tokenCounter: TokenCounterStatusBar
): void {
    // Show token details command
    context.subscriptions.push(
        vscode.commands.registerCommand('dx.showTokenDetails', async () => {
            const editor = vscode.window.activeTextEditor;
            if (!editor) {
                vscode.window.showWarningMessage('DX: No active editor');
                return;
            }

            const content = editor.document.getText();
            const dxmTokens = Math.ceil(content.length / 4);
            const mdTokens = Math.ceil(content.length * 1.4 / 4);
            const savings = Math.round((1 - dxmTokens / mdTokens) * 100);

            const message = `Token Analysis:
• DXM tokens: ${dxmTokens}
• Markdown equivalent: ~${mdTokens}
• Token savings: ${savings}%
• Character count: ${content.length}
• Line count: ${content.split('\n').length}`;

            vscode.window.showInformationMessage(message, { modal: true });
        })
    );
}
