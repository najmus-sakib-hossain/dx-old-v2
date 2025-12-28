# Requirements Document

## Introduction

This specification defines the integration of the dx-font, dx-media, and dx-icon crates into the unified dx-cli binary and the dx VS Code extension. The goal is to provide a single CLI entry point for all asset management operations (fonts, media, icons) and prepare the extension infrastructure for future asset picker UI tabs (icon picker, font picker, media tools).

The integration enables:
1. Unified CLI commands under `dx font`, `dx media`, and `dx icon` subcommands
2. JSON output endpoints for VS Code extension consumption
3. Sample data generation for extension UI previews
4. Foundation paths for future drag-and-drop asset picker UI in dx-www framework

## Glossary

- **DX_CLI**: The unified command-line interface binary that orchestrates all DX ecosystem tools
- **Asset_Manager**: The unified system for managing fonts, media, and icons through CLI and extension
- **Icon_Service**: The component providing icon search, listing, and sample generation from 225+ icon sets
- **Font_Service**: The component providing font search, download, and preview capabilities from 50k+ fonts
- **Media_Service**: The component providing media search, download, and processing tools for images, videos, audio, 3D models
- **Extension_Bridge**: The JSON-based communication layer between CLI and VS Code extension
- **Sample_Generator**: The component that produces representative samples from each asset type for UI previews
- **Asset_Reference**: A code-insertable reference string pointing to an icon, font, or media asset

## Requirements

### Requirement 1: Unified Icon CLI Integration

**User Story:** As a developer, I want to access icon functionality through the main dx CLI, so that I can search, list, and retrieve icons without running a separate binary.

#### Acceptance Criteria

1. WHEN a user runs `dx icon search <query>`, THE DX_CLI SHALL search across all 225 icon sets and return matching icons
2. WHEN a user runs `dx icon list`, THE DX_CLI SHALL display available icon sets with their prefix, name, and icon count
3. WHEN a user runs `dx icon get <prefix> <id>`, THE DX_CLI SHALL return the SVG content for the specified icon
4. WHEN a user runs `dx icon samples`, THE DX_CLI SHALL return representative sample icons from each icon set in JSON format
5. WHEN a user runs `dx icon component <prefix> <id> --framework <name>`, THE DX_CLI SHALL generate framework-specific component code (React, Vue, Svelte, Solid, Qwik, Astro)
6. WHEN the `--format json` flag is provided, THE DX_CLI SHALL output results in JSON format suitable for extension consumption
7. WHEN a user runs `dx icon stats`, THE DX_CLI SHALL display total icon sets count and total icons count

### Requirement 2: Unified Font CLI Integration

**User Story:** As a developer, I want to access font functionality through the main dx CLI, so that I can search, download, and preview fonts without running a separate binary.

#### Acceptance Criteria

1. WHEN a user runs `dx font search <query>`, THE DX_CLI SHALL search across all font providers and return matching fonts
2. WHEN a user runs `dx font download <font-id>`, THE DX_CLI SHALL download the specified font to the output directory
3. WHEN a user runs `dx font list`, THE DX_CLI SHALL display available fonts with provider and variant information
4. WHEN a user runs `dx font info <font-id>`, THE DX_CLI SHALL display detailed font information including variants and subsets
5. WHEN a user runs `dx font samples`, THE DX_CLI SHALL return representative sample fonts from each provider in JSON format
6. WHEN a user runs `dx font providers`, THE DX_CLI SHALL list all available font providers with their font counts
7. WHEN the `--format json` flag is provided, THE DX_CLI SHALL output results in JSON format suitable for extension consumption
8. WHEN a user runs `dx font health`, THE DX_CLI SHALL check and report the health status of all font providers

### Requirement 3: Unified Media CLI Integration

**User Story:** As a developer, I want to access media functionality through the main dx CLI, so that I can search, download, and process media assets without running a separate binary.

#### Acceptance Criteria

1. WHEN a user runs `dx media search <query>`, THE DX_CLI SHALL search across all media providers and return matching assets
2. WHEN a user runs `dx media download <asset-id>`, THE DX_CLI SHALL download the specified media asset to the output directory
3. WHEN a user runs `dx media providers`, THE DX_CLI SHALL list all available media providers with their supported media types
4. WHEN a user runs `dx media tools`, THE DX_CLI SHALL list all available media processing tools grouped by category
5. WHEN a user runs `dx media samples`, THE DX_CLI SHALL return representative sample media metadata from each provider in JSON format
6. WHEN a user runs `dx media process <tool> <input>`, THE DX_CLI SHALL execute the specified media processing tool
7. WHEN the `--format json` flag is provided, THE DX_CLI SHALL output results in JSON format suitable for extension consumption
8. WHEN a user runs `dx media scrape <url>`, THE DX_CLI SHALL extract media assets from the specified webpage

### Requirement 4: Extension Sample Data Endpoints

**User Story:** As an extension developer, I want JSON endpoints that provide sample data for each asset type, so that I can build preview UIs for the future asset picker tabs.

#### Acceptance Criteria

1. WHEN the extension requests icon samples, THE Icon_Service SHALL return a JSON array containing one sample icon from each of the top 20 icon sets
2. WHEN the extension requests font samples, THE Font_Service SHALL return a JSON array containing sample fonts from each provider with preview text metadata
3. WHEN the extension requests media samples, THE Media_Service SHALL return a JSON array containing sample media metadata from each provider type (image, video, audio, 3D)
4. THE Sample_Generator SHALL include sufficient metadata for UI rendering (name, preview URL, provider, type)
5. THE Sample_Generator SHALL cache sample data to avoid repeated API calls
6. WHEN sample generation fails for a provider, THE Sample_Generator SHALL skip that provider and continue with others

### Requirement 5: Extension Asset Reference Generation

**User Story:** As a developer using the future asset picker UI, I want to generate valid code references when I select an asset, so that I can insert them directly into my code.

#### Acceptance Criteria

1. WHEN an icon is selected, THE Asset_Manager SHALL generate an import statement and component usage for the target framework
2. WHEN a font is selected, THE Asset_Manager SHALL generate CSS font-face declaration or import statement
3. WHEN a media asset is selected, THE Asset_Manager SHALL generate the appropriate HTML/JSX element with the asset path
4. THE Asset_Reference SHALL include the asset identifier in a format that can be resolved at build time
5. WHEN a media asset is selected for download, THE Asset_Manager SHALL download the file to the project's assets directory in the background

### Requirement 6: Media Tools Integration for File Actions

**User Story:** As a developer, I want media processing tools to be available when I interact with media files in VS Code, so that I can perform common operations like favicon generation directly from the IDE.

#### Acceptance Criteria

1. WHEN the extension detects an image file, THE Media_Service SHALL expose available image tools (resize, compress, convert, favicon generation)
2. WHEN the extension detects a video file, THE Media_Service SHALL expose available video tools (transcode, thumbnail, trim, gif creation)
3. WHEN the extension detects an audio file, THE Media_Service SHALL expose available audio tools (convert, trim, normalize)
4. WHEN the extension detects a PDF file, THE Media_Service SHALL expose available document tools (compress, extract images, convert to image)
5. THE DX_CLI SHALL provide a `dx media tools list --type <media-type>` command to list tools applicable to a specific media type
6. IF a required external dependency is missing (FFmpeg, ImageMagick, etc.), THEN THE Media_Service SHALL return a descriptive error with installation instructions

### Requirement 7: CLI Output Consistency

**User Story:** As a developer, I want consistent output formats across all asset commands, so that I can easily parse and process CLI output programmatically.

#### Acceptance Criteria

1. THE DX_CLI SHALL support `--format` flag with values: `json`, `table`, `simple` for all asset commands
2. WHEN `--format json` is specified, THE DX_CLI SHALL output valid JSON that can be parsed by the extension
3. WHEN `--format table` is specified, THE DX_CLI SHALL output human-readable tabular format
4. WHEN `--format simple` is specified, THE DX_CLI SHALL output minimal text suitable for scripting
5. THE DX_CLI SHALL use consistent field names across icon, font, and media JSON outputs (id, name, provider, type)
6. WHEN an error occurs, THE DX_CLI SHALL output error information in the same format as the requested output format

### Requirement 8: Extension Infrastructure Paths

**User Story:** As an extension developer, I want the infrastructure paths established for future asset picker UI, so that I can build the dx-www based UI when the framework is ready.

#### Acceptance Criteria

1. THE Extension_Bridge SHALL define TypeScript interfaces for icon, font, and media asset data
2. THE Extension_Bridge SHALL provide async functions to invoke CLI commands and parse JSON responses
3. THE Extension_Bridge SHALL include placeholder registration for future webview panel commands (icon picker, font picker, media tools)
4. THE Extension_Bridge SHALL define the message protocol for communication between webview UI and extension host
5. WHEN the extension activates, THE Extension_Bridge SHALL verify dx CLI availability and version compatibility
6. THE Extension_Bridge SHALL cache CLI responses with configurable TTL to improve UI responsiveness

