/**
 * Human Format V3 Parser for DX Serializer VS Code Extension
 * 
 * Parses the vertical key-value human format back to DxDocument:
 * - Config values without section header (key = value at start)
 * - [section] headers for data sections
 * - [section] = Schema | Headers for multi-row sections
 * - Pipe (|) separated arrays
 * - Quoted strings
 * - GFM-style pipe tables (| col1 | col2 |)
 * 
 * Requirements: 1.5, 3.1, 7.5, 10.1, 10.2, 10.4, 10.5
 */

import {
    DxDocument,
    DxSection,
    DxValue,
    createDocument,
    createSection,
    strValue,
    numValue,
    boolValue,
    nullValue,
    arrValue,
    toFieldDefs,
    getFieldName,
    FieldDef,
} from './llmParser';
import { compressKey, compressSectionName, REVERSE_SECTION_NAMES } from './humanFormatterV3';

// ============================================================================
// Types
// ============================================================================

/**
 * Parse error with location and context information
 * Requirements: 10.1, 10.2
 */
export interface ParseErrorInfo {
    message: string;
    line: number;
    column: number;
    snippet?: string;
    hint?: string;
}

export interface HumanParseResultV3 {
    success: boolean;
    document?: DxDocument;
    sectionOrder?: string[];
    error?: ParseErrorInfo;
    /** All errors collected during parsing (Requirements: 10.5) */
    errors?: ParseErrorInfo[];
}

// Extended document with section order tracking
export interface DxDocumentWithOrder extends DxDocument {
    sectionOrder: string[];
}

// Nested section info for tracking parent.child relationships
export interface NestedSectionInfo {
    parent: string;      // e.g., 'js', 'python', 'rust'
    child: string;       // e.g., 'dependencies'
    fullName: string;    // e.g., 'js.dependencies'
}

// Map of parent section IDs to their nested section info
const NESTED_SECTION_PARENTS: Record<string, string> = {
    'js': 'j',
    'python': 'p',
    'rust': 'r',
    'i18n': 'i',
};

// ============================================================================
// GFM Table Parsing (Requirements: 1.5)
// ============================================================================

/**
 * Check if a line is a GFM table row (starts and ends with |)
 */
export function isGfmTableRow(line: string): boolean {
    const trimmed = line.trim();
    return trimmed.startsWith('|') && trimmed.endsWith('|');
}

/**
 * Check if a line is a GFM table separator row (|---|---|)
 */
export function isGfmTableSeparator(line: string): boolean {
    const trimmed = line.trim();
    if (!trimmed.startsWith('|') || !trimmed.endsWith('|')) return false;
    // Remove leading/trailing pipes and check if all cells are dashes/colons
    const inner = trimmed.slice(1, -1);
    const cells = inner.split('|');
    return cells.every(cell => /^[\s:-]+$/.test(cell));
}

/**
 * Parse a GFM table row into cell values
 */
export function parseGfmTableRow(line: string): string[] {
    const trimmed = line.trim();
    // Remove leading and trailing pipes
    const inner = trimmed.slice(1, -1);
    // Split by pipe and trim each cell
    return inner.split('|').map(cell => cell.trim());
}

/**
 * Parse a complete GFM table from lines
 * Returns [headers, rows, linesConsumed] or null if not a valid table
 */
export function parseGfmTable(lines: string[], startIndex: number): [string[], string[][], number] | null {
    if (startIndex >= lines.length) return null;

    const headerLine = lines[startIndex];
    if (!isGfmTableRow(headerLine)) return null;

    // Check for separator line
    if (startIndex + 1 >= lines.length) return null;
    const separatorLine = lines[startIndex + 1];
    if (!isGfmTableSeparator(separatorLine)) return null;

    // Parse header
    const headers = parseGfmTableRow(headerLine);
    const expectedColumns = headers.length;

    // Parse data rows
    const rows: string[][] = [];
    let lineIndex = startIndex + 2;

    while (lineIndex < lines.length) {
        const line = lines[lineIndex];
        if (!isGfmTableRow(line)) break;

        const cells = parseGfmTableRow(line);
        // Pad or truncate to match header column count
        while (cells.length < expectedColumns) cells.push('');
        if (cells.length > expectedColumns) cells.length = expectedColumns;

        rows.push(cells);
        lineIndex++;
    }

    const linesConsumed = lineIndex - startIndex;
    return [headers, rows, linesConsumed];
}

// ============================================================================
// Value Parsing
// ============================================================================

export function parseValueV3(raw: string): DxValue {
    const trimmed = raw.trim();
    if (trimmed === '') return strValue('');
    if (trimmed === '-' || trimmed === '~') return nullValue();
    if (trimmed.toLowerCase() === 'true') return boolValue(true);
    if (trimmed.toLowerCase() === 'false') return boolValue(false);
    if ((trimmed.startsWith('"') && trimmed.endsWith('"')) ||
        (trimmed.startsWith("'") && trimmed.endsWith("'"))) {
        return strValue(trimmed.slice(1, -1));
    }
    const num = parseFloat(trimmed);
    if (!isNaN(num) && isFinite(num) && /^-?\d+(\.\d+)?$/.test(trimmed)) {
        return numValue(num);
    }
    return strValue(trimmed);
}

export function parseArrayValueV3(raw: string): DxValue {
    const trimmed = raw.trim();
    if (trimmed.includes(' | ')) {
        const items = trimmed.split(' | ').map(item => parseValueV3(item.trim()));
        return arrValue(items);
    }
    if (trimmed.includes('|') && !trimmed.includes(' | ')) {
        const items = trimmed.split('|').map(item => parseValueV3(item.trim()));
        if (items.length > 1) return arrValue(items);
    }
    return parseValueV3(trimmed);
}

// ============================================================================
// Line Parsing
// ============================================================================

export function parseSectionHeaderV3(line: string): [string, string[]] | null {
    const trimmed = line.trim();
    const match = trimmed.match(/^\[([a-zA-Z0-9_.]+)\](?:\s*=\s*(.+))?$/);
    if (!match) return null;
    const sectionName = match[1].toLowerCase();
    const schemaStr = match[2];
    let schema: string[] = [];
    if (schemaStr) {
        schema = schemaStr.split(' | ').map(col => compressKey(col.trim().toLowerCase()));
    }
    return [sectionName, schema];
}

/**
 * Parse a key-value line in format: key = value
 * Correctly splits on the FIRST = sign only, handling values that may contain = signs
 * 
 * @param line - The line to parse
 * @returns [key, value] tuple or null if not a valid key-value line
 */
export function parseKeyValueLineV3(line: string): [string, string] | null {
    const trimmed = line.trim();

    // Skip empty lines, comments, and section headers
    if (!trimmed || trimmed.startsWith('#') || trimmed.startsWith('//')) return null;
    if (trimmed.startsWith('[')) return null;

    // Find the FIRST = sign only (values may contain additional = signs)
    const eqIndex = trimmed.indexOf('=');
    if (eqIndex === -1) return null;

    // Extract key (text before first =) and value (text after first =)
    const key = trimmed.substring(0, eqIndex).trim();
    const value = trimmed.substring(eqIndex + 1).trim();

    // Key must not be empty
    if (!key) return null;

    // Validate: value should not start with '=' (indicates malformed input like "key = = value")
    if (value.startsWith('=')) {
        console.warn(`[DX Parser] Warning: Value starts with '=' for key '${key}'. Input may be malformed.`);
    }

    return [key, value];
}

// ============================================================================
// Error Helpers (Requirements: 10.1, 10.2, 10.4, 10.5)
// ============================================================================

/**
 * Create a parse error with line number, column, snippet, and hint
 * Requirements: 10.1, 10.2
 */
function createParseErrorInfo(
    message: string,
    line: number,
    column: number = 1,
    snippet?: string,
    hint?: string
): ParseErrorInfo {
    return {
        message,
        line,
        column,
        snippet,
        hint,
    };
}

/**
 * Create a parse error result with line number, column, and hint
 */
function _createParseError(
    message: string,
    line: number,
    column: number = 1,
    hint?: string,
    snippet?: string
): HumanParseResultV3 {
    return {
        success: false,
        error: {
            message,
            line,
            column,
            snippet,
            hint,
        },
    };
}

/**
 * Get a snippet of the line around the error location
 */
function getLineSnippet(line: string, column: number, contextChars: number = 30): string {
    const start = Math.max(0, column - contextChars);
    const end = Math.min(line.length, column + contextChars);
    let snippet = line.substring(start, end);
    if (start > 0) snippet = '...' + snippet;
    if (end < line.length) snippet = snippet + '...';
    return snippet;
}

/**
 * Find similar keys for undefined reference suggestions
 * Requirements: 10.4
 */
function findSimilarKeys(key: string, definedKeys: string[], maxSuggestions: number = 3): string[] {
    const suggestions: Array<{ key: string; distance: number }> = [];

    for (const defined of definedKeys) {
        const distance = levenshteinDistance(key.toLowerCase(), defined.toLowerCase());
        // Only suggest if reasonably similar (distance < half the key length)
        if (distance < Math.max(key.length, defined.length) / 2) {
            suggestions.push({ key: defined, distance });
        }
    }

    // Sort by distance and return top suggestions
    suggestions.sort((a, b) => a.distance - b.distance);
    return suggestions.slice(0, maxSuggestions).map(s => s.key);
}

/**
 * Simple Levenshtein distance for string similarity
 */
function levenshteinDistance(a: string, b: string): number {
    if (a.length === 0) return b.length;
    if (b.length === 0) return a.length;

    const matrix: number[][] = [];

    for (let i = 0; i <= b.length; i++) {
        matrix[i] = [i];
    }
    for (let j = 0; j <= a.length; j++) {
        matrix[0][j] = j;
    }

    for (let i = 1; i <= b.length; i++) {
        for (let j = 1; j <= a.length; j++) {
            if (b.charAt(i - 1) === a.charAt(j - 1)) {
                matrix[i][j] = matrix[i - 1][j - 1];
            } else {
                matrix[i][j] = Math.min(
                    matrix[i - 1][j - 1] + 1, // substitution
                    matrix[i][j - 1] + 1,     // insertion
                    matrix[i - 1][j] + 1      // deletion
                );
            }
        }
    }

    return matrix[b.length][a.length];
}

/**
 * Validate a section header format
 * Returns error message if invalid, null if valid
 */
function validateSectionHeader(line: string, lineNum: number): ParseErrorInfo | null {
    const trimmed = line.trim();

    // Check for unclosed bracket
    if (trimmed.startsWith('[') && !trimmed.includes(']')) {
        return createParseErrorInfo(
            `Unclosed section header at line ${lineNum}`,
            lineNum,
            trimmed.length,
            getLineSnippet(trimmed, trimmed.length),
            'Section headers should be [name] or [parent.child]'
        );
    }

    // Check for invalid characters in section name
    const match = trimmed.match(/^\[([^\]]+)\]/);
    if (match) {
        const sectionName = match[1];
        if (!/^[a-zA-Z0-9_.]+$/.test(sectionName)) {
            return createParseErrorInfo(
                `Invalid section name "${sectionName}" at line ${lineNum}`,
                lineNum,
                2,
                getLineSnippet(trimmed, 2),
                'Section names can only contain letters, numbers, underscores, and dots'
            );
        }
    }

    return null;
}

/**
 * Validate a key-value line format
 * Returns error info if invalid, null if valid
 */
function validateKeyValueLine(line: string, lineNum: number): ParseErrorInfo | null {
    const trimmed = line.trim();

    // Skip empty lines, comments, section headers, and GFM table rows
    if (!trimmed || trimmed.startsWith('#') || trimmed.startsWith('//') || trimmed.startsWith('[')) {
        return null;
    }

    // Skip GFM table rows (they start and end with |)
    if (isGfmTableRow(trimmed)) {
        return null;
    }

    const eqIndex = trimmed.indexOf('=');

    // Check for missing equals sign (only if line looks like it should be a key-value)
    if (eqIndex === -1) {
        // If it's not a valid line format, report error
        return createParseErrorInfo(
            `Invalid line format at line ${lineNum}`,
            lineNum,
            1,
            getLineSnippet(trimmed, 1),
            'Expected key = value format or section header [name]'
        );
    }

    // Check for missing key
    const key = trimmed.substring(0, eqIndex).trim();
    if (!key) {
        return createParseErrorInfo(
            `Missing key before '=' at line ${lineNum}`,
            lineNum,
            1,
            getLineSnippet(trimmed, 1),
            'Add a key name before the equals sign'
        );
    }

    // Check for unclosed quotes in value
    // Only check for quotes that are used as string delimiters (value starts with quote)
    const value = trimmed.substring(eqIndex + 1).trim();

    // Check for unclosed double quotes only if value starts with "
    if (value.startsWith('"')) {
        const doubleQuotes = (value.match(/"/g) || []).length;
        if (doubleQuotes % 2 !== 0) {
            const col = eqIndex + 2 + value.indexOf('"');
            return createParseErrorInfo(
                `Unclosed double quote at line ${lineNum}`,
                lineNum,
                col,
                getLineSnippet(trimmed, col),
                'Add closing double quote'
            );
        }
    }

    // Check for unclosed single quotes only if value starts with '
    // Don't flag apostrophes in words like "don't"
    if (value.startsWith("'")) {
        const singleQuotes = (value.match(/'/g) || []).length;
        if (singleQuotes % 2 !== 0) {
            const col = eqIndex + 2 + value.indexOf("'");
            return createParseErrorInfo(
                `Unclosed single quote at line ${lineNum}`,
                lineNum,
                col,
                getLineSnippet(trimmed, col),
                'Add closing single quote'
            );
        }
    }

    return null;
}

// ============================================================================
// Main Parser (Requirements: 1.5, 7.5, 10.5)
// ============================================================================

/**
 * Parse human format V3 with enhanced error collection and GFM table support
 * 
 * @param input - The human format content to parse
 * @param collectAllErrors - If true, collect all errors instead of stopping at first (default: true)
 * @returns Parse result with document or errors
 */
export function parseHumanV3(input: string, collectAllErrors: boolean = true): HumanParseResultV3 {
    const doc = createDocument() as DxDocumentWithOrder;
    doc.sectionOrder = [];
    const lines = input.split('\n');
    const errors: ParseErrorInfo[] = [];

    let currentSection: string | null = null;
    let currentDataSection: DxSection | null = null;
    let currentSubsection: string | null = null;
    let currentNestedInfo: NestedSectionInfo | null = null;
    let isStackSection = false;
    let isMultiRowSection = false;
    let lineNum = 0;

    // Track nested sections for proper reconstruction
    const nestedSections: Map<string, Map<string, Array<{ key: string; value: DxValue }>>> = new Map();

    // Track section order for nested sections
    const nestedSectionOrder: Map<string, string[]> = new Map();

    // Track reference usages for validation (Requirements: 7.5)
    const referenceUsages: Array<{ key: string; line: number; column: number }> = [];

    while (lineNum < lines.length) {
        lineNum++;
        const line = lines[lineNum - 1];
        const trimmed = line.trim();
        if (!trimmed) continue;
        if (trimmed.startsWith('//')) continue;

        // Skip LLM format lines (sigils) - these shouldn't be in human format
        if (trimmed.startsWith('#')) continue;

        // Check for GFM table (Requirements: 1.5)
        if (isGfmTableRow(trimmed) && lineNum < lines.length) {
            const tableResult = parseGfmTable(lines, lineNum - 1);
            if (tableResult) {
                const [headers, rows, linesConsumed] = tableResult;

                // Create a table section
                const sectionId = `t${doc.sections.size + 1}`;
                const schema = headers.map(h => compressKey(h.toLowerCase()));
                const section = createSection(sectionId, toFieldDefs(schema));

                for (const row of rows) {
                    const rowValues = row.map(cell => parseValueV3(cell));
                    section.rows.push(rowValues);
                }

                doc.sections.set(sectionId, section);
                if (!doc.sectionOrder.includes(sectionId)) {
                    doc.sectionOrder.push(sectionId);
                }

                // Skip the lines we consumed
                lineNum += linesConsumed - 1;
                continue;
            }
        }

        // Validate section headers
        if (trimmed.startsWith('[')) {
            const headerError = validateSectionHeader(trimmed, lineNum);
            if (headerError) {
                errors.push(headerError);
                if (!collectAllErrors) {
                    return {
                        success: false,
                        error: headerError,
                        errors,
                    };
                }
                continue;
            }
        } else {
            // Validate key-value lines
            const kvError = validateKeyValueLine(trimmed, lineNum);
            if (kvError) {
                errors.push(kvError);
                if (!collectAllErrors) {
                    return {
                        success: false,
                        error: kvError,
                        errors,
                    };
                }
                continue;
            }
        }

        const sectionHeader = parseSectionHeaderV3(trimmed);
        if (sectionHeader) {
            const [sectionName, schema] = sectionHeader;

            if (sectionName === 'stack') {
                isStackSection = true;
                isMultiRowSection = false;
                currentSection = sectionName;
                currentSubsection = null;
                currentNestedInfo = null;
                currentDataSection = null;
                if (!doc.sectionOrder.includes('stack')) {
                    doc.sectionOrder.push('stack');
                }
                continue;
            }

            isStackSection = false;
            isMultiRowSection = schema.length > 0;

            if (sectionName.includes('.')) {
                const parts = sectionName.split('.');
                const parentName = parts[0];
                const subsectionName = parts[1];
                currentSection = parentName;
                currentSubsection = subsectionName;
                currentNestedInfo = {
                    parent: parentName,
                    child: subsectionName,
                    fullName: sectionName,
                };
                // Suppress unused variable warning - kept for future use
                void currentNestedInfo;

                // Initialize nested section tracking
                if (!nestedSections.has(parentName)) {
                    nestedSections.set(parentName, new Map());
                    nestedSectionOrder.set(parentName, []);
                }
                if (!nestedSections.get(parentName)!.has(subsectionName)) {
                    nestedSections.get(parentName)!.set(subsectionName, []);
                    nestedSectionOrder.get(parentName)!.push(subsectionName);
                }
                currentDataSection = null;
            } else {
                currentSection = sectionName;
                currentSubsection = null;
                currentNestedInfo = null;
                const sectionId = compressSectionName(sectionName);
                currentDataSection = createSection(sectionId, toFieldDefs(schema));
                doc.sections.set(sectionId, currentDataSection);
                if (!doc.sectionOrder.includes(sectionId)) {
                    doc.sectionOrder.push(sectionId);
                }
            }
            continue;
        }

        const keyValue = parseKeyValueLineV3(trimmed);
        if (keyValue) {
            const [key, value] = keyValue;
            // Don't lowercase keys that contain hyphens (like package names)
            const compressedKey = key.includes('-') ? key : compressKey(key.toLowerCase());

            // Track reference usages (Requirements: 7.5)
            const refMatches = value.matchAll(/\[\^([^\]]+)\]/g);
            for (const match of refMatches) {
                const refKey = match[1];
                const column = trimmed.indexOf(match[0]) + 1;
                referenceUsages.push({ key: refKey, line: lineNum, column });
            }

            if (currentSection === null) {
                // Config section (no header) - these go into context
                const parsedValue = parseArrayValueV3(value);
                doc.context.set(compressedKey, parsedValue);
            } else if (isStackSection) {
                // Stack section - store as refs with pipe-separated values
                // The value from parseKeyValueLineV3 is already the text after '=' (trimmed)
                // Split on ' | ', trim each part, filter out empty strings, and join with '|'
                const refValue = value
                    .split(' | ')
                    .map(v => v.trim())
                    .filter(v => v.length > 0)  // Remove empty values
                    .join('|');
                doc.refs.set(key, refValue);
            } else if (currentSubsection !== null) {
                // Nested section (like i18n.locales, js.dependencies)
                const parsedValue = parseArrayValueV3(value);
                const parentSections = nestedSections.get(currentSection);
                if (parentSections) {
                    const subsectionData = parentSections.get(currentSubsection);
                    if (subsectionData) {
                        // Store key as-is (preserve hyphens in package names)
                        subsectionData.push({ key: key.includes('-') ? key : compressedKey, value: parsedValue });
                    }
                }
            } else if (currentDataSection) {
                if (isMultiRowSection) {
                    // Multi-row section with schema header
                    const rowValues = value.split(' | ').map(v => parseValueV3(v.trim()));
                    const row: DxValue[] = [strValue(key)];
                    row.push(...rowValues);
                    while (row.length < currentDataSection.schema.length) {
                        row.push(nullValue());
                    }
                    currentDataSection.rows.push(row);
                } else {
                    // Single-row section - accumulate key-value pairs
                    // Store key as-is (preserve hyphens in package names)
                    const fieldName = key.includes('-') ? key : compressedKey;
                    currentDataSection.schema.push({ name: fieldName });
                    if (currentDataSection.rows.length === 0) {
                        currentDataSection.rows.push([]);
                    }
                    const parsedValue = parseArrayValueV3(value);
                    currentDataSection.rows[0].push(parsedValue);
                }
            }
            continue;
        }
    }

    // Convert nested sections to proper DxSection format
    for (const [parentName, subsections] of nestedSections) {
        const sectionId = NESTED_SECTION_PARENTS[parentName] || compressSectionName(parentName);
        const schema: string[] = [];
        const row: DxValue[] = [];

        // Use the order in which subsections were encountered
        const subsectionOrder = nestedSectionOrder.get(parentName) || [];
        for (const subsectionName of subsectionOrder) {
            const fields = subsections.get(subsectionName);
            if (fields) {
                for (const field of fields) {
                    const prefixedKey = `${subsectionName}_${field.key}`;
                    schema.push(prefixedKey);
                    row.push(field.value);
                }
            }
        }

        if (schema.length > 0) {
            const section = createSection(sectionId, toFieldDefs(schema));
            section.rows.push(row);
            doc.sections.set(sectionId, section);
            if (!doc.sectionOrder.includes(sectionId)) {
                doc.sectionOrder.push(sectionId);
            }
        }
    }

    // Validate reference usages (Requirements: 7.5, 10.4)
    const definedRefs = Array.from(doc.refs.keys());
    for (const usage of referenceUsages) {
        if (!doc.refs.has(usage.key)) {
            const suggestions = findSimilarKeys(usage.key, definedRefs as string[]);
            const hint = suggestions.length > 0
                ? `Did you mean: ${suggestions.join(', ')}?`
                : `Defined references: ${definedRefs.join(', ') || 'none'}`;

            errors.push(createParseErrorInfo(
                `Undefined reference "${usage.key}" at line ${usage.line}`,
                usage.line,
                usage.column,
                `[^${usage.key}]`,
                hint
            ));
        }
    }

    // Return result with all collected errors
    if (errors.length > 0) {
        return {
            success: false,
            document: doc, // Still return partial document
            sectionOrder: doc.sectionOrder,
            error: errors[0], // First error for backward compatibility
            errors,
        };
    }

    return { success: true, document: doc, sectionOrder: doc.sectionOrder };
}


// ============================================================================
// LLM Serializer
// ============================================================================

export function serializeValueV3(value: DxValue): string {
    switch (value.type) {
        case 'string': return String(value.value);
        case 'number': return String(value.value);
        case 'bool': return value.value ? '+' : '-';
        case 'null': return '~';
        case 'array': {
            const items = value.value as DxValue[];
            return '*' + items.map(v => serializeValueV3(v)).join(',');
        }
        case 'ref': return '^' + (value.refKey || value.value);
        default: return String(value.value);
    }
}

/**
 * Serialize DxDocument to LLM format
 * Preserves the order of sections as they appear in the document
 * 
 * New format: Root-level key|value pairs without #c: prefix
 */
export function serializeToLlmV3(doc: DxDocument): string {
    const lines: string[] = [];

    // Context section (always first) - new format: root-level key|value pairs
    if (doc.context.size > 0) {
        for (const [key, value] of doc.context) {
            lines.push(`${key}|${serializeValueV3(value)}`);
        }
    }

    // Check if document has section order tracking
    const docWithOrder = doc as DxDocumentWithOrder;
    const sectionOrder = docWithOrder.sectionOrder || [];

    // If we have section order, use it to output sections in the correct order
    if (sectionOrder.length > 0) {
        for (const sectionId of sectionOrder) {
            if (sectionId === 'stack') {
                // Output reference definitions
                if (doc.refs.size > 0) {
                    for (const [key, value] of doc.refs) {
                        lines.push(`#:${key}|${value}`);
                    }
                }
            } else {
                // Output data section
                const section = doc.sections.get(sectionId);
                if (section && section.schema.length > 0) {
                    lines.push(`#${sectionId}(${section.schema.join('|')})`);
                    for (const row of section.rows) {
                        const cells = row.map(v => serializeValueV3(v));
                        lines.push(cells.join('|'));
                    }
                }
            }
        }

        // Output any sections not in the order list
        for (const [id, section] of doc.sections) {
            if (!sectionOrder.includes(id) && section.schema.length > 0) {
                lines.push(`#${id}(${section.schema.join('|')})`);
                for (const row of section.rows) {
                    const cells = row.map(v => serializeValueV3(v));
                    lines.push(cells.join('|'));
                }
            }
        }

        // Output refs if not in order list
        if (!sectionOrder.includes('stack') && doc.refs.size > 0) {
            for (const [key, value] of doc.refs) {
                lines.push(`#:${key}|${value}`);
            }
        }
    } else {
        // Fallback: refs first, then sections (old behavior)
        if (doc.refs.size > 0) {
            for (const [key, value] of doc.refs) {
                lines.push(`#:${key}|${value}`);
            }
        }

        for (const [id, section] of doc.sections) {
            if (section.schema.length > 0) {
                lines.push(`#${id}(${section.schema.join('|')})`);
                for (const row of section.rows) {
                    const cells = row.map(v => serializeValueV3(v));
                    lines.push(cells.join('|'));
                }
            }
        }
    }

    return lines.join('\n');
}
