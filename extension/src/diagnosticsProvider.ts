/**
 * Diagnostics Provider for DX Serializer VS Code Extension
 * 
 * Provides inline error diagnostics for DX files:
 * - Parse errors with line/column information
 * - Undefined reference errors with suggestions
 * - Syntax errors (unclosed quotes, invalid section headers)
 * 
 * Requirements: 5.8, 10.6
 */

import * as vscode from 'vscode';
import { parseHumanV3, ParseErrorInfo } from './humanParserV3';
import { parseLlm } from './llmParser';
import { detectFormat } from './formatDetector';
import { isExactlyDxFile } from './utils';

/**
 * Diagnostic collection for DX files
 */
let diagnosticCollection: vscode.DiagnosticCollection | undefined;

/**
 * Disposables for event subscriptions
 */
const disposables: vscode.Disposable[] = [];

/**
 * Convert ParseErrorInfo to VS Code Diagnostic
 */
function errorToDiagnostic(error: ParseErrorInfo): vscode.Diagnostic {
    // Convert 1-indexed line/column to 0-indexed
    const line = Math.max(0, (error.line || 1) - 1);
    const column = Math.max(0, (error.column || 1) - 1);

    // Create range - highlight the error location
    const range = new vscode.Range(
        new vscode.Position(line, column),
        new vscode.Position(line, column + 10) // Highlight ~10 chars
    );

    // Build diagnostic message
    let message = error.message;
    if (error.hint) {
        message += `\n\nHint: ${error.hint}`;
    }

    const diagnostic = new vscode.Diagnostic(
        range,
        message,
        vscode.DiagnosticSeverity.Error
    );

    diagnostic.source = 'DX';

    // Add code for specific error types (for code actions)
    if (error.message.includes('Undefined reference')) {
        diagnostic.code = 'undefined-reference';
    } else if (error.message.includes('Unclosed')) {
        diagnostic.code = 'unclosed-delimiter';
    } else if (error.message.includes('Invalid section')) {
        diagnostic.code = 'invalid-section';
    }

    return diagnostic;
}

/**
 * Parse document and collect all errors
 */
function collectErrors(content: string): ParseErrorInfo[] {
    const errors: ParseErrorInfo[] = [];
    const detection = detectFormat(content);

    if (detection.format === 'llm') {
        // Parse LLM format
        const result = parseLlm(content);
        if (!result.success && result.error) {
            errors.push({
                message: result.error.message,
                line: result.error.line,
                column: result.error.column,
                hint: result.error.hint,
            });
        }
    } else {
        // Parse Human V3 format with all errors collected
        const result = parseHumanV3(content, true);
        if (result.errors && result.errors.length > 0) {
            errors.push(...result.errors);
        } else if (!result.success && result.error) {
            errors.push(result.error);
        }
    }

    return errors;
}

/**
 * Update diagnostics for a document
 */
function updateDiagnostics(document: vscode.TextDocument): void {
    if (!diagnosticCollection) {
        return;
    }

    // Only process DX files
    if (!isExactlyDxFile(document.uri)) {
        return;
    }

    const content = document.getText();

    // Skip empty documents
    if (!content.trim()) {
        diagnosticCollection.delete(document.uri);
        return;
    }

    // Collect errors
    const errors = collectErrors(content);

    // Convert to diagnostics
    const diagnostics = errors.map(errorToDiagnostic);

    // Update the diagnostic collection
    diagnosticCollection.set(document.uri, diagnostics);
}

/**
 * Clear diagnostics for a document
 */
function clearDiagnostics(document: vscode.TextDocument): void {
    if (!diagnosticCollection) {
        return;
    }
    diagnosticCollection.delete(document.uri);
}

/**
 * Register the diagnostics provider
 * 
 * Requirements: 5.8, 10.6
 */
export function registerDiagnosticsProvider(context: vscode.ExtensionContext): void {
    // Create diagnostic collection
    diagnosticCollection = vscode.languages.createDiagnosticCollection('dx-errors');
    context.subscriptions.push(diagnosticCollection);

    // Update diagnostics when document is opened
    disposables.push(
        vscode.workspace.onDidOpenTextDocument((document) => {
            updateDiagnostics(document);
        })
    );

    // Update diagnostics when document content changes
    disposables.push(
        vscode.workspace.onDidChangeTextDocument((event) => {
            updateDiagnostics(event.document);
        })
    );

    // Clear diagnostics when document is closed
    disposables.push(
        vscode.workspace.onDidCloseTextDocument((document) => {
            clearDiagnostics(document);
        })
    );

    // Update diagnostics for all currently open documents
    for (const document of vscode.workspace.textDocuments) {
        updateDiagnostics(document);
    }

    // Add disposables to context
    context.subscriptions.push(...disposables);

    console.log('DX: Diagnostics provider registered');
}

/**
 * Dispose of the diagnostics provider
 */
export function disposeDiagnosticsProvider(): void {
    if (diagnosticCollection) {
        diagnosticCollection.clear();
        diagnosticCollection.dispose();
        diagnosticCollection = undefined;
    }

    for (const disposable of disposables) {
        disposable.dispose();
    }
    disposables.length = 0;
}
