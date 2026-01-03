/**
 * LLM Format Parser V2 for DX Serializer VS Code Extension
 * 
 * Parses the new token-efficient dx-serializer LLM format V2 with:
 * - Comma-separated key=value pairs (instead of space)
 * - Length prefixes with colon: friends:3=sumon,saif,arko
 * - No camelCase requirement (plain text works with commas)
 * - Quoted strings for values with commas: "Hello, World"
 * 
 * V2 Format Syntax:
 * - name[key=value,key2=value2]     - Object with comma-separated pairs
 * - items:3=apple,banana,cherry     - Array with length prefix
 * - name(col1,col2)[row1,row2]      - Tabular array with comma separators
 * - "quoted, string"                - String with commas
 * 
 * Value Types:
 * - String: plain text or "quoted"
 * - Number: integer or decimal
 * - Boolean: true / false
 * - Null: (empty value)
 */

// ============================================================================
// Types and Interfaces
// ============================================================================

export type DxV2ValueType = 'string' | 'number' | 'bool' | 'null' | 'array' | 'object' | 'table';

export interface DxV2Value {
    type: DxV2ValueType;
    value: string | number | boolean | null | DxV2Value[] | Map<string, DxV2Value>;
}

export interface FieldDefV2 {
    name: string;
    nested?: FieldDefV2[];
    isArray?: boolean;
}

export interface DxV2Section {
    id: string;
    schema: FieldDefV2[];
    rows: DxV2Value[][];
}

export interface DxV2Document {
    context: Map<string, DxV2Value>;
    objects: Map<string, Map<string, DxV2Value>>;
    sections: Map<string, DxV2Section>;
    arrays: Map<string, DxV2Value[]>;
    sectionOrder?: string[];
}

export interface ParseV2Error {
    message: string;
    line: number;
    column: number;
    hint?: string;
}

export interface ParseV2Result {
    success: boolean;
    document?: DxV2Document;
    error?: ParseV2Error;
}

// ============================================================================
// Value Constructors
// ============================================================================

export function strV2Value(s: string): DxV2Value {
    return { type: 'string', value: s };
}

export function numV2Value(n: number): DxV2Value {
    return { type: 'number', value: n };
}

export function boolV2Value(b: boolean): DxV2Value {
    return { type: 'bool', value: b };
}

export function nullV2Value(): DxV2Value {
    return { type: 'null', value: null };
}

export function arrV2Value(items: DxV2Value[]): DxV2Value {
    return { type: 'array', value: items };
}

export function objV2Value(obj: Map<string, DxV2Value>): DxV2Value {
    return { type: 'object', value: obj };
}

// ============================================================================
// Document Constructor
// ============================================================================

export function createV2Document(): DxV2Document {
    return {
        context: new Map(),
        objects: new Map(),
        sections: new Map(),
        arrays: new Map(),
        sectionOrder: [],
    };
}

export function createV2Section(id: string, schema: FieldDefV2[]): DxV2Section {
    return {
        id,
        schema,
        rows: [],
    };
}

// ============================================================================
// Lexer V2
// ============================================================================

enum TokenV2Type {
    Identifier,
    QuotedString,
    Number,
    Bool,
    ParenOpen,
    ParenClose,
    BracketOpen,
    BracketClose,
    Equals,
    Colon,
    Comma,
    Newline,
    Eof,
}

interface TokenV2 {
    type: TokenV2Type;
    value: string | number | boolean;
    line: number;
    column: number;
}

class LexerV2 {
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

    nextToken(): TokenV2 {
        this.skipSpaces();

        const startLine = this.line;
        const startColumn = this.column;

        const ch = this.peek();

        if (ch === null) {
            return { type: TokenV2Type.Eof, value: '', line: startLine, column: startColumn };
        }

        if (ch === '\n') {
            this.advance();
            return { type: TokenV2Type.Newline, value: '\n', line: startLine, column: startColumn };
        }

        if (ch === '(') {
            this.advance();
            return { type: TokenV2Type.ParenOpen, value: '(', line: startLine, column: startColumn };
        }

        if (ch === ')') {
            this.advance();
            return { type: TokenV2Type.ParenClose, value: ')', line: startLine, column: startColumn };
        }

        if (ch === '[') {
            this.advance();
            return { type: TokenV2Type.BracketOpen, value: '[', line: startLine, column: startColumn };
        }

        if (ch === ']') {
            this.advance();
            return { type: TokenV2Type.BracketClose, value: ']', line: startLine, column: startColumn };
        }

        if (ch === '=') {
            this.advance();
            return { type: TokenV2Type.Equals, value: '=', line: startLine, column: startColumn };
        }

        if (ch === ':') {
            this.advance();
            return { type: TokenV2Type.Colon, value: ':', line: startLine, column: startColumn };
        }

        if (ch === ',') {
            this.advance();
            return { type: TokenV2Type.Comma, value: ',', line: startLine, column: startColumn };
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
        return /[a-zA-Z0-9_/.\-@#]/.test(ch);
    }

    private readQuotedString(startLine: number, startColumn: number): TokenV2 {
        this.advance(); // consume opening "
        let str = '';

        while (this.peek() !== null && this.peek() !== '"') {
            const ch = this.advance();
            if (ch === '\\') {
                const next = this.advance();
                if (next === '"') str += '"';
                else if (next === 'n') str += '\n';
                else if (next === 't') str += '\t';
                else if (next === ',') str += ',';
                else if (next === '\\') str += '\\';
                else str += ch! + (next || '');
            } else {
                str += ch;
            }
        }

        if (this.peek() === '"') {
            this.advance(); // consume closing "
        }

        return { type: TokenV2Type.QuotedString, value: str, line: startLine, column: startColumn };
    }

    private readNumber(startLine: number, startColumn: number): TokenV2 {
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

        return { type: TokenV2Type.Number, value: parseFloat(numStr), line: startLine, column: startColumn };
    }

    private readIdentifier(startLine: number, startColumn: number): TokenV2 {
        let str = '';

        while (this.isIdentifierChar(this.peek()) &&
            this.peek() !== '=' &&
            this.peek() !== ',' &&
            this.peek() !== ':') {
            str += this.advance();
        }

        if (str === 'true') {
            return { type: TokenV2Type.Bool, value: true, line: startLine, column: startColumn };
        }
        if (str === 'false') {
            return { type: TokenV2Type.Bool, value: false, line: startLine, column: startColumn };
        }

        return { type: TokenV2Type.Identifier, value: str, line: startLine, column: startColumn };
    }
}

// ============================================================================
// Parser V2 Implementation
// ============================================================================

class ParserV2 {
    private lexer: LexerV2;
    private currentToken: TokenV2;

    constructor(input: string) {
        this.lexer = new LexerV2(input);
        this.currentToken = this.lexer.nextToken();
    }

    private advance(): TokenV2 {
        const token = this.currentToken;
        this.currentToken = this.lexer.nextToken();
        return token;
    }

    private check(type: TokenV2Type): boolean {
        return this.currentToken.type === type;
    }

    private skipNewlines(): void {
        while (this.check(TokenV2Type.Newline)) {
            this.advance();
        }
    }

    private skipCommas(): void {
        while (this.check(TokenV2Type.Comma)) {
            this.advance();
        }
    }

    parse(): ParseV2Result {
        const doc = createV2Document();

        try {
            while (!this.check(TokenV2Type.Eof)) {
                this.skipNewlines();
                if (this.check(TokenV2Type.Eof)) break;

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

    private parseStatement(doc: DxV2Document): void {
        if (!this.check(TokenV2Type.Identifier)) {
            throw new Error(`Expected identifier, got ${TokenV2Type[this.currentToken.type]}`);
        }

        const name = this.advance().value as string;

        // Object: name[key=value,...]
        if (this.check(TokenV2Type.BracketOpen)) {
            const obj = this.parseObject();
            doc.objects.set(name, obj);
            if (doc.sectionOrder && !doc.sectionOrder.includes(name)) {
                doc.sectionOrder.push(name);
            }
            return;
        }

        // Tabular array: name(col1,col2)[rows]
        if (this.check(TokenV2Type.ParenOpen)) {
            const section = this.parseTabularArray(name);
            doc.sections.set(name, section);
            if (doc.sectionOrder && !doc.sectionOrder.includes(name)) {
                doc.sectionOrder.push(name);
            }
            return;
        }

        // Length-prefixed array: name:3=val1,val2,val3
        if (this.check(TokenV2Type.Colon)) {
            this.advance(); // consume :
            const length = this.advance().value as number;
            if (!this.check(TokenV2Type.Equals)) {
                throw new Error('Expected "=" after length prefix');
            }
            this.advance(); // consume =
            const values = this.parseCommaSeparatedValues();
            if (values.length !== length) {
                throw new Error(`Length mismatch: expected ${length}, got ${values.length}`);
            }
            doc.arrays.set(name, values);
            return;
        }

        // Simple assignment: name=value or name=val1,val2,val3
        if (this.check(TokenV2Type.Equals)) {
            this.advance(); // consume =
            const values = this.parseCommaSeparatedValues();
            if (values.length === 1) {
                doc.context.set(name, values[0]);
            } else {
                doc.arrays.set(name, values);
            }
            return;
        }

        throw new Error(`Unexpected token after identifier '${name}'`);
    }

    private parseObject(): Map<string, DxV2Value> {
        this.advance(); // consume [
        const obj = new Map<string, DxV2Value>();

        while (!this.check(TokenV2Type.BracketClose) && !this.check(TokenV2Type.Eof)) {
            this.skipNewlines();
            this.skipCommas();
            if (this.check(TokenV2Type.BracketClose)) break;

            if (!this.check(TokenV2Type.Identifier) && !this.check(TokenV2Type.QuotedString)) {
                throw new Error(`Expected key in object, got ${TokenV2Type[this.currentToken.type]}`);
            }

            const key = this.advance().value as string;

            if (!this.check(TokenV2Type.Equals)) {
                throw new Error(`Expected '=' after key '${key}'`);
            }
            this.advance(); // consume =

            const value = this.parseValue();
            obj.set(key, value);

            this.skipCommas();
        }

        if (!this.check(TokenV2Type.BracketClose)) {
            throw new Error('Expected "]" to close object');
        }
        this.advance(); // consume ]

        return obj;
    }

    private parseTabularArray(name: string): DxV2Section {
        this.advance(); // consume (
        const schema = this.parseSchema();

        if (!this.check(TokenV2Type.ParenClose)) {
            throw new Error('Expected ")" after schema');
        }
        this.advance(); // consume )

        if (!this.check(TokenV2Type.BracketOpen)) {
            throw new Error('Expected "[" after schema');
        }
        this.advance(); // consume [

        const section = createV2Section(name, schema);

        this.skipNewlines();

        while (!this.check(TokenV2Type.BracketClose) && !this.check(TokenV2Type.Eof)) {
            const row = this.parseRow(schema.length);
            section.rows.push(row);
            this.skipNewlines();
        }

        if (!this.check(TokenV2Type.BracketClose)) {
            throw new Error('Expected "]" to close tabular array');
        }
        this.advance(); // consume ]

        return section;
    }

    private parseSchema(): FieldDefV2[] {
        const fields: FieldDefV2[] = [];

        while (!this.check(TokenV2Type.ParenClose) && !this.check(TokenV2Type.Eof)) {
            this.skipCommas();
            if (this.check(TokenV2Type.ParenClose)) break;

            if (!this.check(TokenV2Type.Identifier) && !this.check(TokenV2Type.QuotedString)) {
                throw new Error(`Expected field name in schema, got ${TokenV2Type[this.currentToken.type]}`);
            }

            const fieldName = this.advance().value as string;
            const field: FieldDefV2 = { name: fieldName };

            // Check for nested schema: field(subfield1,subfield2)
            if (this.check(TokenV2Type.ParenOpen)) {
                this.advance(); // consume (
                field.nested = this.parseSchema();
                if (!this.check(TokenV2Type.ParenClose)) {
                    throw new Error('Expected ")" after nested schema');
                }
                this.advance(); // consume )

                // Check for array marker: []
                if (this.check(TokenV2Type.BracketOpen)) {
                    this.advance(); // consume [
                    if (!this.check(TokenV2Type.BracketClose)) {
                        throw new Error('Expected "]" after "["');
                    }
                    this.advance(); // consume ]
                    field.isArray = true;
                }
            }

            fields.push(field);
            this.skipCommas();
        }

        return fields;
    }

    private parseRow(expectedLength: number): DxV2Value[] {
        const row: DxV2Value[] = [];

        // Check if row starts with ( for tuple format
        if (this.check(TokenV2Type.ParenOpen)) {
            this.advance(); // consume (
            while (!this.check(TokenV2Type.ParenClose) && !this.check(TokenV2Type.Eof) && !this.check(TokenV2Type.Newline)) {
                row.push(this.parseValue());
                this.skipCommas();
            }
            if (this.check(TokenV2Type.ParenClose)) {
                this.advance(); // consume )
            }
        } else {
            // Comma-separated values
            while (!this.check(TokenV2Type.Newline) && !this.check(TokenV2Type.BracketClose) && !this.check(TokenV2Type.Eof)) {
                row.push(this.parseValue());
                if (this.check(TokenV2Type.Comma)) {
                    this.advance();
                } else {
                    break;
                }
            }
        }

        // Pad with empty values if needed
        while (row.length < expectedLength) {
            row.push(strV2Value(''));
        }

        return row;
    }

    private parseCommaSeparatedValues(): DxV2Value[] {
        const values: DxV2Value[] = [];

        while (!this.check(TokenV2Type.Newline) && !this.check(TokenV2Type.Eof) && !this.check(TokenV2Type.BracketClose)) {
            values.push(this.parseValue());
            if (this.check(TokenV2Type.Comma)) {
                this.advance();
            } else {
                break;
            }
        }

        return values;
    }

    private parseValue(): DxV2Value {
        const token = this.currentToken;

        switch (token.type) {
            case TokenV2Type.QuotedString:
                this.advance();
                return strV2Value(token.value as string);

            case TokenV2Type.Number:
                this.advance();
                return numV2Value(token.value as number);

            case TokenV2Type.Bool:
                this.advance();
                return boolV2Value(token.value as boolean);

            case TokenV2Type.Identifier:
                this.advance();
                return strV2Value(token.value as string);

            case TokenV2Type.ParenOpen:
                return this.parseNestedTuple();

            case TokenV2Type.BracketOpen:
                return this.parseEmbeddedArray();

            default:
                return strV2Value('');
        }
    }

    private parseNestedTuple(): DxV2Value {
        this.advance(); // consume (
        const values: DxV2Value[] = [];

        while (!this.check(TokenV2Type.ParenClose) && !this.check(TokenV2Type.Eof)) {
            values.push(this.parseValue());
            this.skipCommas();
        }

        if (this.check(TokenV2Type.ParenClose)) {
            this.advance(); // consume )
        }

        return arrV2Value(values);
    }

    private parseEmbeddedArray(): DxV2Value {
        this.advance(); // consume [
        const items: DxV2Value[] = [];

        while (!this.check(TokenV2Type.BracketClose) && !this.check(TokenV2Type.Eof)) {
            if (this.check(TokenV2Type.ParenOpen)) {
                items.push(this.parseNestedTuple());
            } else {
                items.push(this.parseValue());
            }
            this.skipCommas();
        }

        if (this.check(TokenV2Type.BracketClose)) {
            this.advance(); // consume ]
        }

        return arrV2Value(items);
    }
}

// ============================================================================
// Main Parser Function
// ============================================================================

/**
 * Parse LLM format V2 content into a DxV2Document
 */
export function parseLlmV2(input: string): ParseV2Result {
    const parser = new ParserV2(input);
    const result = parser.parse();

    // Convert to legacy document structure for compatibility
    if (result.success && result.document) {
        const doc = result.document;
        // Merge objects into context for backward compatibility
        for (const [name, obj] of doc.objects) {
            doc.context.set(name, objV2Value(obj));
        }
        // Merge arrays into context
        for (const [name, arr] of doc.arrays) {
            doc.context.set(name, arrV2Value(arr));
        }
    }

    return result;
}

// ============================================================================
// Serializer V2
// ============================================================================

/**
 * Serialize a DxV2Document to LLM format V2 string
 */
export function serializeLlmV2(doc: DxV2Document): string {
    const lines: string[] = [];

    // Serialize objects
    for (const [name, obj] of doc.objects) {
        lines.push(serializeObjectV2(name, obj));
    }

    // Serialize arrays with length prefix
    for (const [name, arr] of doc.arrays) {
        lines.push(serializeArrayV2(name, arr));
    }

    // Serialize sections (tables)
    for (const [name, section] of doc.sections) {
        lines.push(serializeSectionV2(section));
    }

    return lines.join('\n');
}

function serializeObjectV2(name: string, obj: Map<string, DxV2Value>): string {
    const pairs: string[] = [];
    for (const [key, value] of obj) {
        pairs.push(`${escapeKeyV2(key)}=${serializeValueV2(value)}`);
    }
    return `${name}[${pairs.join(',')}]`;
}

function serializeArrayV2(name: string, arr: DxV2Value[]): string {
    const values = arr.map(v => serializeValueV2(v)).join(',');
    return `${name}:${arr.length}=${values}`;
}

function serializeSectionV2(section: DxV2Section): string {
    const schemaStr = section.schema.map(f => serializeFieldDefV2(f)).join(',');
    const rowsStr = section.rows.map(row =>
        row.map(v => serializeValueV2(v)).join(',')
    ).join('\n');
    return `${section.id}(${schemaStr})[\n${rowsStr}]`;
}

function serializeFieldDefV2(field: FieldDefV2): string {
    let result = field.name;
    if (field.nested) {
        result += `(${field.nested.map(f => serializeFieldDefV2(f)).join(',')})`;
        if (field.isArray) {
            result += '[]';
        }
    }
    return result;
}

function serializeValueV2(value: DxV2Value): string {
    switch (value.type) {
        case 'string':
            return escapeStringV2(value.value as string);
        case 'number':
            const n = value.value as number;
            return Number.isInteger(n) ? n.toString() : n.toString();
        case 'bool':
            return value.value ? 'true' : 'false';
        case 'null':
            return '';
        case 'array':
            const arr = value.value as DxV2Value[];
            return arr.map(v => serializeValueV2(v)).join(',');
        case 'object':
            const obj = value.value as Map<string, DxV2Value>;
            const pairs: string[] = [];
            for (const [k, v] of obj) {
                pairs.push(`${escapeKeyV2(k)}=${serializeValueV2(v)}`);
            }
            return `[${pairs.join(',')}]`;
        default:
            return '';
    }
}

function escapeStringV2(s: string): string {
    if (needsQuotesV2(s)) {
        return `"${s.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/,/g, '\\,').replace(/\n/g, '\\n')}"`;
    }
    return s;
}

function escapeKeyV2(s: string): string {
    if (needsQuotesV2(s)) {
        return `"${s.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/,/g, '\\,')}"`;
    }
    return s;
}

function needsQuotesV2(s: string): boolean {
    return s.length === 0 ||
        s.includes(',') ||
        s.includes('(') ||
        s.includes(')') ||
        s.includes('[') ||
        s.includes(']') ||
        s.includes('=') ||
        s.includes(':') ||
        s.includes('\n') ||
        s.includes('\t') ||
        s.includes('"') ||
        s.includes('\\') ||
        s.includes(' ');
}
