# Design Document: Token Efficiency Display

## Overview

This feature adds comprehensive token efficiency metrics to the DX Serializer extension and CLI. The system will count tokens across multiple LLM models (OpenAI GPT-4o, Claude Sonnet 4, Gemini 3, and a generic "Other" model), generate equivalent representations in JSON, YAML, TOML, and TOON formats, and display savings percentages. The CLI will support bulk conversion of files to DX format.

## Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                        VS Code Extension                             │
├─────────────────────────────────────────────────────────────────────┤
│  ┌─────────────────┐    ┌──────────────────┐    ┌────────────────┐ │
│  │ TokenEfficiency │───▶│ FormatConverter  │───▶│ StatusBarPanel │ │
│  │    Service      │    │    Service       │    │                │ │
│  └────────┬────────┘    └──────────────────┘    └────────────────┘ │
│           │                                                         │
│           ▼                                                         │
│  ┌─────────────────┐                                               │
│  │  WASM Bindings  │                                               │
│  │ (dx_serializer) │                                               │
│  └────────┬────────┘                                               │
└───────────┼─────────────────────────────────────────────────────────┘
            │
            ▼
┌─────────────────────────────────────────────────────────────────────┐
│                     Rust Serializer Crate                           │
├─────────────────────────────────────────────────────────────────────┤
│  ┌─────────────────┐    ┌──────────────────┐    ┌────────────────┐ │
│  │  TokenCounter   │    │   Converters     │    │  DxDocument    │ │
│  │  (tokens.rs)    │    │ (json/yaml/toml) │    │   (types.rs)   │ │
│  └─────────────────┘    └──────────────────┘    └────────────────┘ │
└─────────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────────┐
│                           CLI (dx)                                   │
├─────────────────────────────────────────────────────────────────────┤
│  ┌─────────────────┐    ┌──────────────────┐                       │
│  │  dx convert     │    │   dx tokens      │                       │
│  │  (bulk convert) │    │  (token analysis)│                       │
│  └─────────────────┘    └──────────────────┘                       │
└─────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. TokenEfficiencyService (TypeScript)

The main service that coordinates token counting and format conversion.

```typescript
interface TokenEfficiencyService {
  // Count tokens for all models
  countTokens(content: string): Promise<MultiModelTokenCounts>;
  
  // Generate all format equivalents
  generateEquivalents(dxContent: string): Promise<FormatEquivalents>;
  
  // Calculate savings between formats
  calculateSavings(dxTokens: number, otherTokens: number): number;
  
  // Get complete efficiency report
  getEfficiencyReport(dxContent: string): Promise<EfficiencyReport>;
}

interface MultiModelTokenCounts {
  openai: TokenInfo;
  claude: TokenInfo;
  gemini: TokenInfo;
  other: TokenInfo;
}

interface TokenInfo {
  count: number;
  ids: number[];
  model: string;
}

interface FormatEquivalents {
  dx: string;
  json: string;
  yaml: string;
  toml: string;
  toon: string;
}

interface EfficiencyReport {
  dxTokens: MultiModelTokenCounts;
  jsonTokens: MultiModelTokenCounts;
  yamlTokens: MultiModelTokenCounts;
  tomlTokens: MultiModelTokenCounts;
  toonTokens: MultiModelTokenCounts;
  savings: {
    vsJson: number;
    vsYaml: number;
    vsToml: number;
    vsToon: number;
  };
  equivalents: FormatEquivalents;
}
```

### 2. FormatConverterService (TypeScript)

Handles conversion between DX and other formats.

```typescript
interface FormatConverterService {
  dxToJson(dxContent: string): string;
  dxToYaml(dxContent: string): string;
  dxToToml(dxContent: string): string;
  dxToToon(dxContent: string): string;
  
  jsonToDx(jsonContent: string): string;
  yamlToDx(yamlContent: string): string;
  tomlToDx(tomlContent: string): string;
  toonToDx(toonContent: string): string;
  csvToDx(csvContent: string): string;
}
```

### 3. TokenEfficiencyStatusBar (TypeScript)

Enhanced status bar component with detailed panel.

```typescript
interface TokenEfficiencyStatusBar {
  // Update display with new report
  update(report: EfficiencyReport): void;
  
  // Show detailed panel
  showDetailPanel(): void;
  
  // Copy format to clipboard
  copyFormat(format: 'dx' | 'json' | 'yaml' | 'toml' | 'toon'): Promise<void>;
  
  // Hide status bar
  hide(): void;
}
```

### 4. WASM Bindings Extension

Extend existing WASM bindings to expose token counting.

```typescript
// In extension/wasm/dx_serializer.d.ts
export function count_tokens(text: string, model: string): TokenResult;
export function count_tokens_all(text: string): AllTokenResults;
export function dx_to_json(dx: string): string;
export function dx_to_yaml(dx: string): string;
export function dx_to_toml(dx: string): string;
export function dx_to_toon(dx: string): string;
```

### 5. CLI Commands (Rust)

New CLI commands for bulk conversion and token analysis.

```rust
// dx convert command
pub struct ConvertCommand {
    pattern: String,
    output_dir: Option<PathBuf>,
    dry_run: bool,
    format: Option<String>,
}

// dx tokens command
pub struct TokensCommand {
    file_or_pattern: String,
    json_output: bool,
    compare: bool,
}
```

## Data Models

### TokenCountResult

```typescript
interface TokenCountResult {
  model: 'openai' | 'claude' | 'gemini' | 'other';
  count: number;
  ids: number[];
  tokens: string[];
}
```

### ConversionResult

```typescript
interface ConversionResult {
  success: boolean;
  inputFile: string;
  outputFile: string;
  inputFormat: string;
  inputTokens: number;
  outputTokens: number;
  savings: number;
  error?: string;
}
```

### BulkConversionSummary

```typescript
interface BulkConversionSummary {
  totalFiles: number;
  successCount: number;
  failureCount: number;
  totalInputTokens: number;
  totalOutputTokens: number;
  averageSavings: number;
  results: ConversionResult[];
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Multi-Model Token Counting Completeness

*For any* valid DX content string, counting tokens SHALL return non-zero counts for all four models (OpenAI, Claude, Gemini, Other), and when token IDs are available, they SHALL be included in the result.

**Validates: Requirements 1.1, 1.3**

### Property 2: Format Conversion Round-Trip

*For any* valid DX document, converting to JSON and back to DX SHALL preserve all data values and types (strings remain strings, numbers remain numbers, booleans remain booleans, arrays remain arrays with same elements).

**Validates: Requirements 2.1, 2.2**

### Property 3: Savings Calculation Correctness

*For any* two positive token counts (dx_tokens, other_tokens), the savings percentage SHALL equal ((other_tokens - dx_tokens) / other_tokens) * 100, formatted to one decimal place.

**Validates: Requirements 4.1, 4.2**

### Property 4: Glob Pattern File Matching

*For any* valid glob pattern and file system state, the CLI SHALL find all and only the files that match the pattern.

**Validates: Requirements 5.1**

### Property 5: Format-Specific Conversion Support

*For any* valid file in JSON, YAML, TOML, CSV, or TOON format, the CLI SHALL successfully convert it to DX format with the correct `.dx` extension.

**Validates: Requirements 5.2, 5.3**

### Property 6: Format Filter Correctness

*For any* set of files and a format filter, the CLI SHALL process only files matching the specified format.

**Validates: Requirements 5.7**

### Property 7: JSON Output Schema Validity

*For any* DX file analyzed with `--json` flag, the output SHALL be valid JSON containing `tokenCounts`, `tokenIds`, and `savings` fields.

**Validates: Requirements 6.2**

### Property 8: Multi-File Aggregation Correctness

*For any* set of DX files, the aggregated token savings SHALL equal the sum of individual file savings.

**Validates: Requirements 6.4**

## Error Handling

### Token Counting Errors

1. **WASM Unavailable**: Fall back to character-based approximation (4 chars/token for OpenAI, 3.5 for Gemini, 3.8 for Claude)
2. **Invalid Content**: Return zero tokens with error flag
3. **Timeout**: Cancel after 5 seconds, use cached result if available

### Conversion Errors

1. **Parse Error**: Return detailed error message with line/column
2. **Invalid Format**: Skip file in bulk conversion, log warning
3. **Write Error**: Report permission/disk space issues

### CLI Errors

1. **No Matching Files**: Display "No files found matching pattern"
2. **Invalid Pattern**: Display pattern syntax help
3. **Output Directory Missing**: Create directory or error if --no-create flag

## Testing Strategy

### Unit Tests

- Token counting for each model type
- Savings calculation edge cases (zero tokens, equal tokens, negative savings)
- Format conversion for each supported format
- Glob pattern matching

### Property-Based Tests

- Round-trip conversion preserves data (Property 2)
- Savings calculation formula (Property 3)
- JSON output schema validity (Property 7)
- Aggregation correctness (Property 8)

### Integration Tests

- Full status bar update cycle
- CLI bulk conversion with mixed formats
- WASM binding integration

### Test Configuration

- Minimum 100 iterations per property test
- Use fast-check for TypeScript property tests
- Use proptest for Rust property tests
