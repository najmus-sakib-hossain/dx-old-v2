# Requirements Document

## Introduction

This feature enhances the DX Serializer extension and CLI to display comprehensive token efficiency metrics. When viewing `.dx` files, users will see real-time token counts across multiple LLM models (OpenAI, Claude, Gemini), JSON equivalent representation, and percentage savings. The CLI will also support bulk conversion of JSON, YAML, TOML, and CSV files to the dx-serializer LLM format.

## Glossary

- **Token_Counter**: The component that counts tokens for different LLM models using their respective tokenizers
- **Status_Bar**: The VS Code status bar item that displays token efficiency information
- **DX_Format**: The token-efficient dx-serializer LLM format using space-separated key=value pairs
- **JSON_Equivalent**: The JSON representation of the same data for comparison
- **Token_Efficiency**: The percentage reduction in tokens when using DX format vs JSON
- **Bulk_Converter**: CLI component that converts multiple files to DX format

## Requirements

### Requirement 1: Multi-Model Token Counting

**User Story:** As a developer, I want to see token counts for multiple LLM models, so that I can understand the token efficiency across different AI providers.

#### Acceptance Criteria

1. WHEN a .dx file is opened in the editor, THE Token_Counter SHALL count tokens for OpenAI (GPT-4o), Claude (Sonnet 4), Gemini 3, and a generic "Other" model
2. WHEN counting tokens, THE Token_Counter SHALL use the Rust serializer crate's TokenCounter via WASM bindings
3. WHEN token IDs are available from the tokenizer, THE Token_Counter SHALL store and display them
4. IF the WASM tokenizer is unavailable, THEN THE Token_Counter SHALL fall back to approximate character-based counting

### Requirement 2: Multi-Format Equivalent Generation

**User Story:** As a developer, I want to see the JSON, YAML, TOML, and TOON equivalents of my DX file, so that I can compare formats and copy them when needed.

#### Acceptance Criteria

1. WHEN a .dx file is parsed, THE System SHALL generate equivalent representations in JSON, YAML, TOML, and TOON formats
2. WHEN generating equivalents, THE System SHALL preserve all data types (strings, numbers, booleans, arrays, objects)
3. WHEN the equivalents are generated, THE System SHALL make all formats available for copying via the status bar
4. WHEN generating TOON format, THE System SHALL use the latest TOON specification

### Requirement 3: Status Bar Token Display

**User Story:** As a developer, I want to see token efficiency metrics in the status bar, so that I can quickly understand the savings without leaving my editor.

#### Acceptance Criteria

1. WHEN a .dx file is active, THE Status_Bar SHALL display the DX token count and savings percentage
2. WHEN the user clicks the status bar item, THE Status_Bar SHALL show a detailed panel with:
   - DX format token count for each model (OpenAI, Claude, Gemini, Other)
   - JSON equivalent token count for each model
   - YAML equivalent token count for each model
   - TOML equivalent token count for each model
   - TOON equivalent token count for each model
   - Percentage savings vs each format for each model
   - Token IDs for each model (if available)
   - Copyable DX format content
   - Copyable JSON equivalent content
   - Copyable YAML equivalent content
   - Copyable TOML equivalent content
   - Copyable TOON equivalent content
3. WHEN the document changes, THE Status_Bar SHALL update the token counts within 500ms
4. WHEN no .dx file is active, THE Status_Bar SHALL hide the token efficiency display

### Requirement 4: Token Efficiency Calculation

**User Story:** As a developer, I want to see how much more efficient DX format is compared to JSON, YAML, TOML, and TOON, so that I can quantify the benefits.

#### Acceptance Criteria

1. WHEN comparing DX to other formats, THE System SHALL calculate savings as: ((other_tokens - dx_tokens) / other_tokens) * 100
2. WHEN displaying savings, THE System SHALL show the percentage with one decimal place
3. WHEN DX uses more tokens than another format, THE System SHALL display a negative percentage
4. WHEN displaying comparisons, THE System SHALL show savings against JSON, YAML, TOML, and TOON

### Requirement 5: CLI Bulk Conversion

**User Story:** As a developer, I want to convert multiple JSON, YAML, TOML, CSV, and TOON files to DX format at once, so that I can migrate my data efficiently.

#### Acceptance Criteria

1. WHEN the user runs `dx convert <glob-pattern>`, THE CLI SHALL find all matching files
2. WHEN converting files, THE CLI SHALL support JSON, YAML, TOML, CSV, and TOON input formats
3. WHEN converting, THE CLI SHALL write output files with `.dx` extension in the same directory
4. WHEN the `--output-dir` flag is provided, THE CLI SHALL write all output files to that directory
5. WHEN the `--dry-run` flag is provided, THE CLI SHALL show what would be converted without writing files
6. WHEN conversion completes, THE CLI SHALL display a summary with file count and total token savings
7. WHEN the `--format` flag is provided, THE CLI SHALL filter input files by the specified format

### Requirement 6: CLI Token Analysis

**User Story:** As a developer, I want to analyze token efficiency from the command line, so that I can integrate it into my build process.

#### Acceptance Criteria

1. WHEN the user runs `dx tokens <file>`, THE CLI SHALL display token counts for all models
2. WHEN the user runs `dx tokens <file> --json`, THE CLI SHALL output JSON with token counts, IDs, and savings
3. WHEN the user runs `dx tokens <file> --compare`, THE CLI SHALL show side-by-side DX vs JSON comparison
4. WHEN analyzing multiple files with `dx tokens <glob>`, THE CLI SHALL aggregate and display total savings

### Requirement 7: Copyable Format Output

**User Story:** As a developer, I want to easily copy DX, JSON, YAML, TOML, and TOON formats, so that I can use them in different contexts.

#### Acceptance Criteria

1. WHEN the user clicks "Copy DX" in the status bar panel, THE System SHALL copy the DX format to clipboard
2. WHEN the user clicks "Copy JSON" in the status bar panel, THE System SHALL copy the JSON equivalent to clipboard
3. WHEN the user clicks "Copy YAML" in the status bar panel, THE System SHALL copy the YAML equivalent to clipboard
4. WHEN the user clicks "Copy TOML" in the status bar panel, THE System SHALL copy the TOML equivalent to clipboard
5. WHEN the user clicks "Copy TOON" in the status bar panel, THE System SHALL copy the TOON equivalent to clipboard
6. WHEN copying, THE System SHALL show a confirmation notification
