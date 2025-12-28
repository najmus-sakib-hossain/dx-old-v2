# Design Document: DX Unified Assets Integration

## Overview

This design integrates the dx-font, dx-media, and dx-icon crates into the unified dx-cli binary and establishes the foundation for future VS Code extension asset picker UI. The architecture follows a modular approach where each asset type (icon, font, media) is exposed through consistent CLI subcommands and JSON output formats that the extension can consume.

The design prioritizes:
- **Unified CLI Experience**: Single `dx` binary with `icon`, `font`, `media` subcommands
- **Extension-Ready Output**: JSON format suitable for VS Code extension consumption
- **Future UI Foundation**: TypeScript interfaces and CLI bridge for dx-www based asset picker
- **Backward Compatibility**: Existing crate APIs remain unchanged; CLI wraps them

## Architecture

```mermaid
graph TB
    subgraph "DX CLI Binary"
        CLI[dx main.rs]
        IC[IconCommands]
        FC[FontCommands]
        MC[MediaCommands]
        CLI --> IC
        CLI --> FC
        CLI --> MC
    end
    
    subgraph "Asset Crates"
        ICON[dx-icon]
        FONT[dx-font]
        MEDIA[dx-media]
        IC --> ICON
        FC --> FONT
        MC --> MEDIA
    end
    
    subgraph "VS Code Extension"
        EXT[extension.ts]
        BRIDGE[assetBridge.ts]
        TYPES[assetTypes.ts]
        EXT --> BRIDGE
        BRIDGE --> TYPES
        BRIDGE -->|spawn dx CLI| CLI
    end
    
    subgraph "Future UI (dx-www)"
        WEBVIEW[Asset Picker Webview]
        ICONPICK[Icon Picker Tab]
        FONTPICK[Font Picker Tab]
        MEDIAPICK[Media Tools Tab]
        WEBVIEW --> ICONPICK
        WEBVIEW --> FONTPICK
        WEBVIEW --> MEDIAPICK
    end
    
    BRIDGE -->|JSON messages| WEBVIEW
```

## Components and Interfaces

### CLI Command Structure

```
dx
├── icon
│   ├── search <query> [--limit N] [--prefix PREFIX] [--format FORMAT]
│   ├── list [--format FORMAT]
│   ├── get <prefix> <id> [--format FORMAT]
│   ├── samples [--count N] [--format FORMAT]
│   ├── component <prefix> <id> --framework <FRAMEWORK> [--typescript]
│   └── stats [--format FORMAT]
├── font
│   ├── search <query> [--limit N] [--provider PROVIDER] [--category CATEGORY] [--format FORMAT]
│   ├── download <font-id> [--provider PROVIDER] [--output DIR] [--formats FORMATS] [--subsets SUBSETS]
│   ├── list [--provider PROVIDER] [--limit N] [--category CATEGORY] [--format FORMAT]
│   ├── info <font-id> [--provider PROVIDER] [--format FORMAT]
│   ├── samples [--count N] [--format FORMAT]
│   ├── providers [--format FORMAT]
│   └── health [--format FORMAT]
└── media
    ├── search <query> [--type TYPE] [--provider PROVIDER] [--limit N] [--format FORMAT]
    ├── download <asset-id> [--output DIR]
    ├── providers [--format FORMAT]
    ├── tools [--type TYPE] [--format FORMAT]
    ├── samples [--count N] [--format FORMAT]
    ├── process <tool> <input> [--output OUTPUT] [OPTIONS...]
    └── scrape <url> [--type TYPE] [--depth N] [--limit N] [--format FORMAT]
```

### Rust CLI Module Structure

```rust
// crates/cli/src/commands/mod.rs
pub mod icon;   // New: Icon commands
pub mod font;   // New: Font commands  
pub mod media;  // New: Media commands

// crates/cli/src/commands/icon.rs
#[derive(Subcommand)]
pub enum IconCommands {
    Search { query: String, limit: Option<usize>, prefix: Option<String>, format: OutputFormat },
    List { format: OutputFormat },
    Get { prefix: String, id: String, format: OutputFormat },
    Samples { count: Option<usize>, format: OutputFormat },
    Component { prefix: String, id: String, framework: Framework, typescript: bool },
    Stats { format: OutputFormat },
}

// crates/cli/src/commands/font.rs
#[derive(Subcommand)]
pub enum FontCommands {
    Search { query: String, limit: Option<usize>, provider: Option<String>, category: Option<String>, format: OutputFormat },
    Download { font_id: String, provider: String, output: PathBuf, formats: Vec<String>, subsets: Vec<String> },
    List { provider: Option<String>, limit: Option<usize>, category: Option<String>, format: OutputFormat },
    Info { font_id: String, provider: String, format: OutputFormat },
    Samples { count: Option<usize>, format: OutputFormat },
    Providers { format: OutputFormat },
    Health { format: OutputFormat },
}

// crates/cli/src/commands/media.rs
#[derive(Subcommand)]
pub enum MediaCommands {
    Search { query: String, media_type: Option<MediaType>, provider: Option<String>, limit: Option<usize>, format: OutputFormat },
    Download { asset_id: String, output: Option<PathBuf> },
    Providers { format: OutputFormat },
    Tools { media_type: Option<MediaType>, format: OutputFormat },
    Samples { count: Option<usize>, format: OutputFormat },
    Process { tool: String, input: PathBuf, output: Option<PathBuf>, args: Vec<String> },
    Scrape { url: String, media_type: Option<MediaType>, depth: Option<usize>, limit: Option<usize>, format: OutputFormat },
}
```


### JSON Output Schemas

#### Icon Search Result
```json
{
  "success": true,
  "total": 150,
  "results": [
    {
      "id": "home",
      "prefix": "heroicons",
      "name": "Home",
      "setName": "Heroicons",
      "width": 24,
      "height": 24,
      "body": "<path d=\"M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z\"/>"
    }
  ]
}
```

#### Font Search Result
```json
{
  "success": true,
  "total": 50,
  "results": [
    {
      "id": "roboto",
      "name": "Roboto",
      "provider": "google",
      "category": "sans-serif",
      "variants": ["100", "300", "400", "500", "700", "900"],
      "subsets": ["latin", "latin-ext", "cyrillic"],
      "previewUrl": "https://fonts.google.com/specimen/Roboto"
    }
  ]
}
```

#### Media Search Result
```json
{
  "success": true,
  "total": 100,
  "results": [
    {
      "id": "openverse:abc123",
      "name": "Sunset Mountains",
      "provider": "openverse",
      "type": "image",
      "thumbnailUrl": "https://...",
      "downloadUrl": "https://...",
      "license": "CC0",
      "width": 1920,
      "height": 1080
    }
  ]
}
```

### TypeScript Extension Interfaces

```typescript
// extension/src/assets/assetTypes.ts

export interface IconAsset {
  id: string;
  prefix: string;
  name: string;
  setName: string;
  width: number;
  height: number;
  body: string;
}

export interface FontAsset {
  id: string;
  name: string;
  provider: string;
  category: string;
  variants: string[];
  subsets: string[];
  previewUrl?: string;
}

export interface MediaAsset {
  id: string;
  name: string;
  provider: string;
  type: 'image' | 'video' | 'audio' | '3d' | 'gif' | 'document';
  thumbnailUrl?: string;
  downloadUrl: string;
  license?: string;
  width?: number;
  height?: number;
}

export interface AssetSamples {
  icons: IconAsset[];
  fonts: FontAsset[];
  media: MediaAsset[];
  generatedAt: string;
}

export interface MediaTool {
  name: string;
  description: string;
  category: 'image' | 'video' | 'audio' | 'document' | 'archive';
  requiredDependency?: string;
  inputTypes: string[];
  outputTypes: string[];
}
```

### Extension Bridge Implementation

```typescript
// extension/src/assets/assetBridge.ts

export class AssetBridge {
  private cache: Map<string, { data: any; timestamp: number }> = new Map();
  private cacheTTL: number = 300000; // 5 minutes
  
  constructor(private dxPath: string = 'dx') {}
  
  async searchIcons(query: string, options?: { limit?: number; prefix?: string }): Promise<IconAsset[]>;
  async searchFonts(query: string, options?: { limit?: number; provider?: string }): Promise<FontAsset[]>;
  async searchMedia(query: string, options?: { type?: string; provider?: string }): Promise<MediaAsset[]>;
  async getSamples(): Promise<AssetSamples>;
  async getMediaTools(mediaType?: string): Promise<MediaTool[]>;
  async generateIconComponent(prefix: string, id: string, framework: string): Promise<string>;
  async downloadMedia(assetId: string, outputDir: string): Promise<string>;
  
  private async execDx(args: string[]): Promise<any>;
  private getCached<T>(key: string): T | null;
  private setCache(key: string, data: any): void;
}
```

## Data Models

### CLI Output Format Enum

```rust
#[derive(Debug, Clone, clap::ValueEnum, Default)]
pub enum OutputFormat {
    #[default]
    Table,
    Json,
    Simple,
}
```

### Framework Enum for Component Generation

```rust
#[derive(Debug, Clone, clap::ValueEnum)]
pub enum Framework {
    React,
    Vue,
    Svelte,
    Solid,
    Qwik,
    Astro,
}
```

### Sample Data Cache Structure

```rust
pub struct SampleCache {
    pub icons: Vec<IconSample>,
    pub fonts: Vec<FontSample>,
    pub media: Vec<MediaSample>,
    pub generated_at: DateTime<Utc>,
}
```


## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: JSON Output Validity

*For any* CLI command (icon, font, or media) with `--format json` flag, the output SHALL be valid parseable JSON that can be deserialized without errors.

**Validates: Requirements 1.6, 2.7, 3.7, 7.2**

### Property 2: Icon Search Result Relevance

*For any* search query string, all icons returned by `dx icon search` SHALL have either their `id` or `name` containing the query string (case-insensitive).

**Validates: Requirements 1.1**

### Property 3: Icon Get Returns Valid SVG

*For any* valid prefix and icon id combination, `dx icon get` SHALL return a string that starts with `<svg` or contains valid SVG path data in the body.

**Validates: Requirements 1.3**

### Property 4: Font Search Result Relevance

*For any* search query string, all fonts returned by `dx font search` SHALL have their `name` or `id` containing the query string (case-insensitive).

**Validates: Requirements 2.1**

### Property 5: Font Download Creates Files

*For any* valid font id and output directory, `dx font download` SHALL create at least one font file in the specified output directory.

**Validates: Requirements 2.2**

### Property 6: Font Info Completeness

*For any* valid font id, `dx font info` SHALL return a response containing all required fields: `id`, `name`, `provider`, `variants`, and `subsets`.

**Validates: Requirements 2.4**

### Property 7: Media Search Result Relevance

*For any* search query string, all media assets returned by `dx media search` SHALL have their `name` or `description` containing the query string (case-insensitive).

**Validates: Requirements 3.1**

### Property 8: Media Download Creates Files

*For any* valid asset id and output directory, `dx media download` SHALL create a file in the specified output directory with appropriate extension for the media type.

**Validates: Requirements 3.2**

### Property 9: Sample Data Completeness

*For any* samples response, each sample item SHALL contain all required metadata fields (`id`, `name`, `provider` or `prefix`), and the response SHALL include samples from at least 3 different sources.

**Validates: Requirements 4.1, 4.2, 4.3, 4.4**

### Property 10: Sample Caching Behavior

*For any* two consecutive calls to the samples endpoint within the cache TTL, the second call SHALL return the same data without making additional API requests.

**Validates: Requirements 4.5**

### Property 11: Sample Error Resilience

*For any* sample generation where one or more providers fail, the response SHALL still contain samples from the successful providers and SHALL NOT return an error.

**Validates: Requirements 4.6**

### Property 12: Code Generation Validity

*For any* valid asset (icon, font, or media) and target framework/format, the generated code snippet SHALL be syntactically valid for that target (valid JSX for React, valid CSS for fonts, valid HTML for media).

**Validates: Requirements 1.5, 5.1, 5.2, 5.3**

### Property 13: Asset Reference Format Consistency

*For any* generated asset reference, the reference string SHALL follow the format `<type>:<provider>:<id>` and SHALL be parseable back to its component parts.

**Validates: Requirements 5.4**

### Property 14: Tools Filtering by Media Type

*For any* media type filter, `dx media tools --type <type>` SHALL return only tools that have the specified type in their `inputTypes` array.

**Validates: Requirements 6.1, 6.2, 6.3, 6.4, 6.5**

### Property 15: Missing Dependency Error Messages

*For any* tool execution that fails due to a missing external dependency, the error message SHALL contain both the dependency name and an installation hint.

**Validates: Requirements 6.6**

### Property 16: Format Flag Acceptance

*For any* asset command (icon, font, media subcommands), the `--format` flag SHALL be accepted with values `json`, `table`, and `simple` without error.

**Validates: Requirements 7.1**

### Property 17: Consistent Field Names

*For any* JSON output from icon, font, or media commands, common fields SHALL use consistent names: `id` for identifier, `name` for display name, `provider` for source.

**Validates: Requirements 7.5**

### Property 18: Error Format Consistency

*For any* command that results in an error, when `--format json` is specified, the error response SHALL be valid JSON with an `error` field containing the error message.

**Validates: Requirements 7.6**

### Property 19: CLI Availability Check

*For any* extension activation, the CLI availability check SHALL correctly detect whether the `dx` binary is available in PATH and return its version if available.

**Validates: Requirements 8.5**

### Property 20: Extension Cache TTL

*For any* cached CLI response, the cache SHALL return the cached value for requests within the TTL and SHALL refresh the value for requests after the TTL expires.

**Validates: Requirements 8.6**


## Error Handling

### CLI Error Categories

| Error Type | Exit Code | JSON Format |
|------------|-----------|-------------|
| Invalid Arguments | 1 | `{"error": "Invalid argument: ...", "code": "INVALID_ARG"}` |
| Asset Not Found | 2 | `{"error": "Asset not found: ...", "code": "NOT_FOUND"}` |
| Provider Error | 3 | `{"error": "Provider failed: ...", "code": "PROVIDER_ERROR"}` |
| Network Error | 4 | `{"error": "Network error: ...", "code": "NETWORK_ERROR"}` |
| Missing Dependency | 5 | `{"error": "Missing dependency: ...", "code": "MISSING_DEP", "hint": "..."}` |
| File System Error | 6 | `{"error": "File error: ...", "code": "FS_ERROR"}` |
| Parse Error | 7 | `{"error": "Parse error: ...", "code": "PARSE_ERROR"}` |

### Error Response Structure

```rust
#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}
```

### Extension Error Handling

```typescript
export class AssetBridgeError extends Error {
  constructor(
    message: string,
    public code: string,
    public hint?: string
  ) {
    super(message);
    this.name = 'AssetBridgeError';
  }
}

export const ErrorCodes = {
  CLI_NOT_FOUND: 'CLI_NOT_FOUND',
  CLI_VERSION_MISMATCH: 'CLI_VERSION_MISMATCH',
  PARSE_ERROR: 'PARSE_ERROR',
  TIMEOUT: 'TIMEOUT',
  ASSET_NOT_FOUND: 'ASSET_NOT_FOUND',
} as const;
```

## Testing Strategy

### Unit Tests

Unit tests verify specific examples and edge cases:

1. **CLI Argument Parsing**: Test that all subcommands parse arguments correctly
2. **JSON Serialization**: Test that output structures serialize to expected JSON
3. **Error Formatting**: Test that errors are formatted correctly for each output format
4. **Icon Component Generation**: Test generated code for each framework
5. **Font CSS Generation**: Test generated font-face declarations
6. **Media Element Generation**: Test generated HTML/JSX elements

### Property-Based Tests

Property-based tests verify universal properties across all inputs using the `proptest` crate for Rust and `fast-check` for TypeScript.

**Configuration**:
- Minimum 100 iterations per property test
- Each test tagged with: `Feature: dx-unified-assets, Property N: <property_text>`

### Integration Tests

Integration tests verify end-to-end behavior:

1. **CLI to Extension Flow**: Test that extension can invoke CLI and parse responses
2. **Sample Generation**: Test that samples endpoint returns data from multiple providers
3. **Download Flow**: Test that download commands create files correctly
4. **Error Propagation**: Test that CLI errors are correctly propagated to extension

### Test File Structure

```
crates/cli/
├── tests/
│   ├── icon_commands_test.rs
│   ├── font_commands_test.rs
│   ├── media_commands_test.rs
│   └── property_tests.rs

extension/src/assets/
├── __tests__/
│   ├── assetBridge.test.ts
│   ├── assetTypes.test.ts
│   └── property.test.ts
```
