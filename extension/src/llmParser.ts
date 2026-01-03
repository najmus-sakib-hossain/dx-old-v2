/**
 * LLM Format Parser for DX Serializer VS Code Extension
 * 
 * Parses the new token-efficient dx-serializer LLM format with:
 * - Space-separated key=value pairs (no spaces around =)
 * - Objects: name[key=value key2=value2]
 * - Tabular arrays: name(col1 col2 col3)[rows...]
 * - Quoted strings for values with spaces: "Hello World"
 * - camelCase naming convention
 * 
 * New Format Syntax:
 * - name[key=value key2=value2]     - Object with key-value pairs
 * - items=apple banana cherry        - Simple array
 * - name(col1 col2)[row1 row2]      - Tabular array
 * - "quoted string"                  - String with spaces
 * 
 * Value Types:
 * - String: plain text or "quoted"
 * - Number: integer or decimal
 * - Boolean: true / false
 * - Null: (empty value)
 * 
 * Requirements: 2.0 - New dx-serializer format
 */

// ============================================================================
// Types and Interfaces
// ============================================================================

/**
 * Value types in DX LLM format
 */
export type DxValueType = 'string' | 'number' | 'bool' | 'null' | 'array' | 'object' | 'table' | 'ref';

/**
 * A value in the DX document
 */
export interface DxValue {
    type: DxValueType;
    value: string | number | boolean | null | DxValue[] | Map<string, DxValue>;
    refKey?: string;
}

/**
 * Field definition for tabular schemas
 */
export interface FieldDef {
    name: string;
    nested?: FieldDef[];
    isArray?: boolean;
}

/**
 * A data section with schema and rows
 */
export interface DxSection {
    id: string;
    schema: FieldDef[];
    rows: DxValue[][];
}

/**
 * The complete DX document representation
 */
export interface DxDocument {
    context: Map<string, DxValue>;
    objects: Map<string, Map<string, DxValue>>;
    sections: Map<string, DxSection>;
    arrays: Map<string, DxValue[]>;
    refs: Map<string, string>;
    sectionOrder?: string[];
}

/**
 * Parse error with location information
 */
export interface ParseError {
    message: string;
    line: number;
    column: number;
    hint?: string;
}

/**
 * Parse result
 */
export interface ParseResult {
    success: boolean;
    document?: DxDocument;
    error?: ParseError;
}

// ============================================================================
// Value Constructors
// ============================================================================

export function strValue(s: string): DxValue {
    return { type: 'string', value: s };
}

export function numValue(n: number): DxValue {
    return { type: 'number', value: n };
}

export function boolValue(b: boolean): DxValue {
    return { type: 'bool', value: b };
}

export function nullValue(): DxValue {
    return { type: 'null', value: null };
}

export function arrValue(items: DxValue[]): DxValue {
    return { type: 'array', value: items };
}

export function objValue(obj: Map<string, DxValue>): DxValue {
    return { type: 'object', value: obj };
}

// Legacy support
export function refValue(key: string): DxValue {
    return { type: 'string', value: `^${key}` };
}

// ============================================================================
// Document Constructor
// ============================================================================

export function createDocument(): DxDocument {
    return {
        context: new Map(),
        objects: new Map(),
        sections: new Map(),
        arrays: new Map(),
        refs: new Map(),
        sectionOrder: [],
    };
}

export function createSection(id: string, schema: FieldDef[]): DxSection {
    return {
        id,
        schema,
        rows: [],
    };
}

/**
 * Helper to get field name from FieldDef (handles both string and object forms)
 */
export function getFieldName(field: FieldDef | string): string {
    if (typeof field === 'string') {
        return field;
    }
    return field.name;
}

/**
 * Helper to convert string array to FieldDef array
 */
export function toFieldDefs(schema: (string | FieldDef)[]): FieldDef[] {
    return schema.map(f => typeof f === 'string' ? { name: f } : f);
}

// ============================================================================
// Lexer
// ============================================================================

enum TokenType {
    Identifier,
    QuotedString,
    Number,
    Bool,
    ParenOpen,
    ParenClose,
    BracketOpen,
    BracketClose,
    Equals,
    Newline,
    Eof,
}

interface Token {
    type: TokenType;
    value: string | number | boolean;
    line: number;
    column: number;
}

class Lexer {
    private input: string;
    private pos: number = 0;
    private line: number = 1;
    private column: number = 1;

    constructor(input: string) {
        this.input = input;
    }

    private peek(): string | null {
        if (this.pos >= this.input.length) return null;
        return this.input[this.pos];
    }

    private advance(): string | null {
        if (this.pos >= this.input.length) return null;
        const ch = this.input[this.pos++];
        if (ch === '\n') {
            this.line++;
            this.column = 1;
        } else {
            this.column++;
        }
        return ch;
    }

    private skipSpaces(): void {
        while (this.peek() === ' ' || this.peek() === '\t') {
            this.advance();
        }
    }

    nextToken(): Token {
        this.skipSpaces();

        const startLine = this.line;
        const startColumn = this.column;

        const ch = this.peek();

        if (ch === null) {
            return { type: TokenType.Eof, value: '', line: startLine, column: startColumn };
        }

        if (ch === '\n') {
            this.advance();
            return { type: TokenType.Newline, value: '\n', line: startLine, column: startColumn };
        }

        if (ch === '(') {
            this.advance();
            return { type: TokenType.ParenOpen, value: '(', line: startLine, column: startColumn };
        }

        if (ch === ')') {
            this.advance();
            return { type: TokenType.ParenClose, value: ')', line: startLine, column: startColumn };
        }

        if (ch === '[') {
            this.advance();
            return { type: TokenType.BracketOpen, value: '[', line: startLine, column: startColumn };
        }

        if (ch === ']') {
            this.advance();
            return { type: TokenType.BracketClose, value: ']', line: startLine, column: startColumn };
        }

        if (ch === '=') {
            this.advance();
            return { type: TokenType.Equals, value: '=', line: startLine, column: startColumn };
        }

        if (ch === '"') {
            return this.readQuotedString(startLine, startColumn);
        }

        if (this.isDigit(ch) || (ch === '-' && this.isDigit(this.input[this.pos + 1]))) {
            return this.readNumber(startLine, startColumn);
        }

        return this.readIdentifier(startLine, startColumn);
    }

    private isDigit(ch: string | null): boolean {
        return ch !== null && ch >= '0' && ch <= '9';
    }

    private isIdentifierChar(ch: string | null): boolean {
        if (ch === null) return false;
        return /[a-zA-Z0-9_/.\-@:]/.test(ch);
    }

    private readQuotedString(startLine: number, startColumn: number): Token {
        this.advance(); // consume opening "
        let str = '';

        while (this.peek() !== null && this.peek() !== '"') {
            const ch = this.advance();
            if (ch === '\\' && this.peek() === '"') {
                this.advance();
                str += '"';
            } else {
                str += ch;
            }
        }

        if (this.peek() === '"') {
            this.advance(); // consume closing "
        }

        return { type: TokenType.QuotedString, value: str, line: startLine, column: startColumn };
    }

    private readNumber(startLine: number, startColumn: number): Token {
        let numStr = '';

        if (this.peek() === '-') {
            numStr += this.advance();
        }

        while (this.isDigit(this.peek())) {
            numStr += this.advance();
        }

        if (this.peek() === '.') {
            numStr += this.advance();
            while (this.isDigit(this.peek())) {
                numStr += this.advance();
            }
        }

        return { type: TokenType.Number, value: parseFloat(numStr), line: startLine, column: startColumn };
    }

    private readIdentifier(startLine: number, startColumn: number): Token {
        let str = '';

        while (this.isIdentifierChar(this.peek()) && this.peek() !== '=' && this.peek() !== ' ') {
            str += this.advance();
        }

        if (str === 'true') {
            return { type: TokenType.Bool, value: true, line: startLine, column: startColumn };
        }
        if (str === 'false') {
            return { type: TokenType.Bool, value: false, line: startLine, column: startColumn };
        }

        return { type: TokenType.Identifier, value: str, line: startLine, column: startColumn };
    }
}

// ============================================================================
// Parser Implementation
// ============================================================================

class Parser {
    private lexer: Lexer;
    private currentToken: Token;

    constructor(input: string) {
        this.lexer = new Lexer(input);
        this.currentToken = this.lexer.nextToken();
    }

    private advance(): Token {
        const token = this.currentToken;
        this.currentToken = this.lexer.nextToken();
        return token;
    }

    private check(type: TokenType): boolean {
        return this.currentToken.type === type;
    }

    private skipNewlines(): void {
        while (this.check(TokenType.Newline)) {
            this.advance();
        }
    }

    parse(): ParseResult {
        const doc = createDocument();

        try {
            while (!this.check(TokenType.Eof)) {
                this.skipNewlines();
                if (this.check(TokenType.Eof)) break;

                this.parseStatement(doc);
            }

            return { success: true, document: doc };
        } catch (error) {
            return {
                success: false,
                error: {
                    message: error instanceof Error ? error.message : String(error),
                    line: this.currentToken.line,
                    column: this.currentToken.column,
                },
            };
        }
    }

    private parseStatement(doc: DxDocument): void {
        if (!this.check(TokenType.Identifier)) {
            throw new Error(`Expected identifier, got ${TokenType[this.currentToken.type]}`);
        }

        const name = this.advance().value as string;

        // Object: name[key=value key2=value2]
        if (this.check(TokenType.BracketOpen)) {
            const obj = this.parseObject();
            doc.objects.set(name, obj);
            if (doc.sectionOrder && !doc.sectionOrder.includes(name)) {
                doc.sectionOrder.push(name);
            }
            return;
        }

        // Tabular array: name(col1 col2)[rows]
        if (this.check(TokenType.ParenOpen)) {
            const section = this.parseTabularArray(name);
            doc.sections.set(name, section);
            if (doc.sectionOrder && !doc.sectionOrder.includes(name)) {
                doc.sectionOrder.push(name);
            }
            return;
        }

        // Simple assignment: name=value or name=val1 val2 val3
        if (this.check(TokenType.Equals)) {
            this.advance(); // consume =
            const values = this.parseValueList();
            if (values.length === 1) {
                doc.context.set(name, values[0]);
            } else {
                doc.arrays.set(name, values);
            }
            return;
        }

        throw new Error(`Unexpected token after identifier '${name}'`);
    }

    private parseObject(): Map<string, DxValue> {
        this.advance(); // consume [
        const obj = new Map<string, DxValue>();

        while (!this.check(TokenType.BracketClose) && !this.check(TokenType.Eof)) {
            this.skipNewlines();
            if (this.check(TokenType.BracketClose)) break;

            if (!this.check(TokenType.Identifier)) {
                throw new Error(`Expected key in object, got ${TokenType[this.currentToken.type]}`);
            }

            const key = this.advance().value as string;

            if (!this.check(TokenType.Equals)) {
                throw new Error(`Expected '=' after key '${key}'`);
            }
            this.advance(); // consume =

            const value = this.parseValue();
            obj.set(key, value);
        }

        if (!this.check(TokenType.BracketClose)) {
            throw new Error('Expected "]" to close object');
        }
        this.advance(); // consume ]

        return obj;
    }

    private parseTabularArray(name: string): DxSection {
        this.advance(); // consume (
        const schema = this.parseSchema();

        if (!this.check(TokenType.ParenClose)) {
            throw new Error('Expected ")" after schema');
        }
        this.advance(); // consume )

        if (!this.check(TokenType.BracketOpen)) {
            throw new Error('Expected "[" after schema');
        }
        this.advance(); // consume [

        const section = createSection(name, schema);

        this.skipNewlines();

        while (!this.check(TokenType.BracketClose) && !this.check(TokenType.Eof)) {
            const row = this.parseRow(schema.length);
            section.rows.push(row);
            this.skipNewlines();
        }

        if (!this.check(TokenType.BracketClose)) {
            throw new Error('Expected "]" to close tabular array');
        }
        this.advance(); // consume ]

        return section;
    }

    private parseSchema(): FieldDef[] {
        const fields: FieldDef[] = [];

        while (!this.check(TokenType.ParenClose) && !this.check(TokenType.Eof)) {
            if (!this.check(TokenType.Identifier)) {
                throw new Error(`Expected field name in schema, got ${TokenType[this.currentToken.type]}`);
            }

            const fieldName = this.advance().value as string;
            const field: FieldDef = { name: fieldName };

            // Check for nested schema: field(subfield1 subfield2)
            if (this.check(TokenType.ParenOpen)) {
                this.advance(); // consume (
                field.nested = this.parseSchema();
                if (!this.check(TokenType.ParenClose)) {
                    throw new Error('Expected ")" after nested schema');
                }
                this.advance(); // consume )

                // Check for array marker: []
                if (this.check(TokenType.BracketOpen)) {
                    this.advance(); // consume [
                    if (!this.check(TokenType.BracketClose)) {
                        throw new Error('Expected "]" after "["');
                    }
                    this.advance(); // consume ]
                    field.isArray = true;
                }
            }

            fields.push(field);
        }

        return fields;
    }

    private parseRow(expectedLength: number): DxValue[] {
        const row: DxValue[] = [];

        // Check if row starts with ( for tuple format
        if (this.check(TokenType.ParenOpen)) {
            this.advance(); // consume (
            while (!this.check(TokenType.ParenClose) && !this.check(TokenType.Eof) && !this.check(TokenType.Newline)) {
                row.push(this.parseValue());
            }
            if (this.check(TokenType.ParenClose)) {
                this.advance(); // consume )
            }
        } else {
            // Space-separated values
            while (!this.check(TokenType.Newline) && !this.check(TokenType.BracketClose) && !this.check(TokenType.Eof)) {
                row.push(this.parseValue());
            }
        }

        // Pad with empty values if needed
        while (row.length < expectedLength) {
            row.push(strValue(''));
        }

        return row;
    }

    private parseValueList(): DxValue[] {
        const values: DxValue[] = [];

        while (!this.check(TokenType.Newline) && !this.check(TokenType.Eof)) {
            values.push(this.parseValue());
        }

        return values;
    }

    private parseValue(): DxValue {
        const token = this.currentToken;

        switch (token.type) {
            case TokenType.QuotedString:
                this.advance();
                return strValue(token.value as string);

            case TokenType.Number:
                this.advance();
                return numValue(token.value as number);

            case TokenType.Bool:
                this.advance();
                return boolValue(token.value as boolean);

            case TokenType.Identifier:
                this.advance();
                return strValue(token.value as string);

            case TokenType.ParenOpen:
                return this.parseNestedTuple();

            case TokenType.BracketOpen:
                return this.parseEmbeddedArray();

            default:
                return strValue('');
        }
    }

    private parseNestedTuple(): DxValue {
        this.advance(); // consume (
        const values: DxValue[] = [];

        while (!this.check(TokenType.ParenClose) && !this.check(TokenType.Eof)) {
            values.push(this.parseValue());
        }

        if (this.check(TokenType.ParenClose)) {
            this.advance(); // consume )
        }

        return arrValue(values);
    }

    private parseEmbeddedArray(): DxValue {
        this.advance(); // consume [
        const items: DxValue[] = [];

        while (!this.check(TokenType.BracketClose) && !this.check(TokenType.Eof)) {
            if (this.check(TokenType.ParenOpen)) {
                items.push(this.parseNestedTuple());
            } else {
                items.push(this.parseValue());
            }
        }

        if (this.check(TokenType.BracketClose)) {
            this.advance(); // consume ]
        }

        return arrValue(items);
    }
}

// ============================================================================
// Legacy Support Functions
// ============================================================================

/**
 * Parse a single value (legacy format support)
 */
export function parseValue(raw: string): DxValue {
    const trimmed = raw.trim();

    if (trimmed === '') {
        return strValue('');
    }

    // Boolean: true/false (new format) or +/- (legacy)
    if (trimmed === 'true' || trimmed === '+') {
        return boolValue(true);
    }
    if (trimmed === 'false' || trimmed === '-') {
        return boolValue(false);
    }

    // Null: empty or ~ (legacy)
    if (trimmed === '~') {
        return nullValue();
    }

    // Reference: ^key (legacy)
    if (trimmed.startsWith('^')) {
        return strValue(trimmed); // Keep as string in new format
    }

    // Array: *item1,item2,item3 (legacy)
    if (trimmed.startsWith('*')) {
        const items = trimmed.substring(1).split(',').map(item => parseValue(item.trim()));
        return arrValue(items);
    }

    // Number
    const num = parseFloat(trimmed);
    if (!isNaN(num) && isFinite(num) && /^-?\d+(\.\d+)?$/.test(trimmed)) {
        return numValue(num);
    }

    // Quoted string
    if ((trimmed.startsWith('"') && trimmed.endsWith('"')) ||
        (trimmed.startsWith("'") && trimmed.endsWith("'"))) {
        return strValue(trimmed.slice(1, -1));
    }

    return strValue(trimmed);
}

/**
 * Parse context section (legacy format): #c:key|value;key|value
 */
export function parseContextSection(content: string): Map<string, DxValue> {
    const context = new Map<string, DxValue>();

    if (!content.trim()) {
        return context;
    }

    const pairs = content.split(';');

    for (const pair of pairs) {
        const trimmed = pair.trim();
        if (!trimmed) continue;

        const pipeIdx = trimmed.indexOf('|');
        if (pipeIdx === -1) continue;

        const key = trimmed.substring(0, pipeIdx).trim();
        const rawValue = trimmed.substring(pipeIdx + 1);

        if (key) {
            context.set(key, parseValue(rawValue));
        }
    }

    return context;
}

/**
 * Parse reference definition (legacy format): #:key|value
 */
export function parseRefDefinition(content: string): [string, string] | null {
    const pipeIdx = content.indexOf('|');
    if (pipeIdx === -1) return null;

    const key = content.substring(0, pipeIdx).trim();
    const value = content.substring(pipeIdx + 1).trim();

    if (!key) return null;

    return [key, value];
}

/**
 * Parse data section header (legacy format): #<letter>(schema)
 */
export function parseDataSectionHeader(line: string): [string, string[]] | null {
    const match = line.match(/^#([a-zA-Z])\(([^)]*)\)$/);
    if (!match) return null;

    const sectionId = match[1];
    const schemaStr = match[2];

    const schema = schemaStr.split('|').map(col => col.trim()).filter(col => col);

    return [sectionId, schema];
}

/**
 * Parse a data row (legacy format - pipe-separated)
 */
export function parseDataRow(line: string, schemaLength: number): DxValue[] {
    const values = line.split('|');
    const row: DxValue[] = [];

    for (let i = 0; i < schemaLength; i++) {
        const raw = i < values.length ? values[i] : '';
        row.push(parseValue(raw));
    }

    return row;
}

// ============================================================================
// Main Parser Function
// ============================================================================

/**
 * Parse LLM format content into a DxDocument
 * Supports both new dx-serializer format and legacy pipe-separated format
 */
export function parseLlm(input: string): ParseResult {
    // Detect format: new format uses key=value and [], legacy uses | separators
    const isNewFormat = /\w+\[[\w=]/.test(input) || /\w+\([\w\s]+\)\[/.test(input);
    const isLegacyFormat = input.includes('|') && !isNewFormat;

    if (isNewFormat || (!isLegacyFormat && !input.includes('|'))) {
        // Use new parser
        const parser = new Parser(input);
        const result = parser.parse();

        // Convert to legacy document structure for compatibility
        if (result.success && result.document) {
            const doc = result.document;
            // Merge objects into context for backward compatibility
            for (const [name, obj] of doc.objects) {
                doc.context.set(name, objValue(obj));
            }
            // Merge arrays into context
            for (const [name, arr] of doc.arrays) {
                doc.context.set(name, arrValue(arr));
            }
        }

        return result;
    }

    // Legacy parser for pipe-separated format
    return parseLegacyLlm(input);
}

/**
 * Legacy parser for pipe-separated format
 */
function parseLegacyLlm(input: string): ParseResult {
    const doc = createDocument();

    const lines = input.split('\n');

    let currentSection: DxSection | null = null;
    let lineNum = 0;

    for (const line of lines) {
        lineNum++;
        const trimmed = line.trim();

        if (!trimmed) continue;
        if (trimmed.startsWith('//')) continue;

        // Legacy context section: #c:...
        if (trimmed.startsWith('#c:')) {
            const content = trimmed.substring(3);
            const contextMap = parseContextSection(content);
            for (const [key, value] of contextMap) {
                doc.context.set(key, value);
            }
            currentSection = null;
            continue;
        }

        // Reference definition: #:...
        if (trimmed.startsWith('#:')) {
            const content = trimmed.substring(2);
            const refParts = content.split(';');
            for (const refPart of refParts) {
                const trimmedRef = refPart.trim();
                if (!trimmedRef) continue;
                const ref = parseRefDefinition(trimmedRef);
                if (ref) {
                    doc.refs.set(ref[0], ref[1]);
                }
            }
            if (doc.sectionOrder && !doc.sectionOrder.includes('stack')) {
                doc.sectionOrder.push('stack');
            }
            currentSection = null;
            continue;
        }

        // Data section header: #<letter>(schema)
        if (trimmed.startsWith('#') && trimmed.includes('(')) {
            const header = parseDataSectionHeader(trimmed);
            if (header) {
                const [sectionId, schema] = header;
                const fieldDefs = schema.map(name => ({ name }));
                currentSection = createSection(sectionId, fieldDefs);
                doc.sections.set(sectionId, currentSection);
                if (doc.sectionOrder && !doc.sectionOrder.includes(sectionId)) {
                    doc.sectionOrder.push(sectionId);
                }
                continue;
            } else {
                return {
                    success: false,
                    error: {
                        message: `Invalid section header: ${trimmed}`,
                        line: lineNum,
                        column: 1,
                        hint: 'Section headers should be in format #<letter>(col1|col2|col3)',
                    },
                };
            }
        }

        // Data row (if in section)
        if (currentSection) {
            const row = parseDataRow(trimmed, currentSection.schema.length);
            currentSection.rows.push(row);
            continue;
        }

        // Root-level key|value pair
        if (trimmed.includes('|') && !trimmed.startsWith('#')) {
            const pipeIdx = trimmed.indexOf('|');
            const key = trimmed.substring(0, pipeIdx).trim();
            const rawValue = trimmed.substring(pipeIdx + 1);
            if (key) {
                doc.context.set(key, parseValue(rawValue));
            }
            continue;
        }

        if (trimmed.startsWith('#')) {
            return {
                success: false,
                error: {
                    message: `Unknown sigil in line: ${trimmed}`,
                    line: lineNum,
                    column: 1,
                    hint: 'Valid sigils are #: (reference), #<letter>( (data section)',
                },
            };
        }
    }

    return {
        success: true,
        document: doc,
    };
}
