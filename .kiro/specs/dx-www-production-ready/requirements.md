# Requirements Document

## Introduction

This specification addresses the critical gaps in the dx-www framework to make it production-ready. The primary goals are:
1. Integrate all existing dx tools (dx-serializer, dx-markdown, dx-generator, dx-icon, dx-font, dx-media) into dx-www
2. Add comprehensive CLI commands for dx-www accessible via dx-cli and dx-extension
3. Ensure proper ecosystem integration and tooling consistency

## Glossary

- **DX_CLI**: The unified command-line interface for the DX ecosystem (`dx` command)
- **DX_WWW**: The web framework crate providing TSX-to-binary compilation and serving
- **DX_Extension**: The VS Code extension for DX tooling integration
- **DX_Serializer**: The serialization library supporting Human, LLM, and Machine formats
- **DX_Markdown**: The documentation format library (DXM) with token optimization
- **DX_Generator**: The binary template-based code generation system
- **DX_Icon**: The icon management and optimization system
- **DX_Font**: The font management and optimization system
- **DX_Media**: The media (image/video) processing and optimization system
- **Project_Scaffold**: A complete dx-www project structure with configuration files
- **Component**: A reusable UI element in the dx-www framework
- **Route**: A URL path mapping to a page component
- **API_Route**: A server-side endpoint for data operations

## Requirements

### Requirement 1: CLI Command Structure for dx-www

**User Story:** As a developer, I want comprehensive CLI commands for dx-www, so that I can scaffold projects, generate components, and manage my web application efficiently.

#### Acceptance Criteria

1. WHEN a user runs `dx www new <project-name>`, THE DX_CLI SHALL create a new dx-www project with proper directory structure and configuration files
2. WHEN a user runs `dx www new <project-name> --template <template>`, THE DX_CLI SHALL scaffold the project using the specified template (minimal, default, full, api-only)
3. WHEN a user runs `dx www component <name>`, THE DX_CLI SHALL generate a new component file using DX_Generator templates
4. WHEN a user runs `dx www route <path>`, THE DX_CLI SHALL generate a new page route with proper file structure
5. WHEN a user runs `dx www api <name>`, THE DX_CLI SHALL generate a new API route handler
6. WHEN a user runs `dx www build`, THE DX_CLI SHALL compile the project to optimized binary format
7. WHEN a user runs `dx www dev`, THE DX_CLI SHALL start the development server with hot reload
8. WHEN a user runs `dx www serve`, THE DX_CLI SHALL start the production server
9. IF a user runs any `dx www` command outside a dx-www project, THEN THE DX_CLI SHALL display a helpful error message

### Requirement 2: DX_Serializer Integration

**User Story:** As a developer, I want dx-www to use dx-serializer for configuration and state management, so that I can leverage the optimized serialization formats.

#### Acceptance Criteria

1. WHEN dx-www loads project configuration, THE DX_WWW SHALL use DX_Serializer to parse dx.config files in Human, LLM, or Machine format
2. WHEN dx-www serializes component state for SSR, THE DX_WWW SHALL use DX_Serializer Machine format for optimal performance
3. WHEN dx-www generates build artifacts, THE DX_WWW SHALL use DX_Serializer for metadata serialization
4. THE DX_WWW SHALL support configuration files in .dx, .json, and .toml formats via DX_Serializer converters
5. WHEN parsing configuration, THE DX_Serializer SHALL validate against a defined schema and return descriptive errors

### Requirement 3: DX_Markdown Integration

**User Story:** As a developer, I want dx-www to support DX_Markdown for content pages, so that I can write documentation and content with optimal token efficiency.

#### Acceptance Criteria

1. WHEN a .dxm file is present in the pages directory, THE DX_WWW SHALL compile it to a renderable page component
2. WHEN rendering markdown content, THE DX_WWW SHALL use DX_Markdown's binary format for optimal runtime performance
3. THE DX_WWW SHALL support frontmatter in DXM files for page metadata (title, description, layout)
4. WHEN a user runs `dx www content <name>`, THE DX_CLI SHALL generate a new DXM content file
5. THE DX_WWW SHALL integrate DX_Markdown's table renderer for formatted table output

### Requirement 4: DX_Generator Integration

**User Story:** As a developer, I want dx-www to use dx-generator for all code scaffolding, so that I get consistent, high-performance code generation.

#### Acceptance Criteria

1. WHEN generating components, routes, or API handlers, THE DX_CLI SHALL use DX_Generator binary templates
2. THE DX_WWW SHALL include pre-compiled .dxt templates for: component, page, api-route, layout, middleware, hook
3. WHEN a user runs `dx www template list`, THE DX_CLI SHALL display all available templates
4. WHEN a user runs `dx www template add <path>`, THE DX_CLI SHALL compile and register a custom template
5. THE DX_Generator SHALL use XOR differential regeneration to minimize file writes during scaffolding

### Requirement 5: DX_Icon Integration

**User Story:** As a developer, I want dx-www to integrate with dx-icon, so that I can easily use optimized icons in my application.

#### Acceptance Criteria

1. WHEN a component imports an icon, THE DX_WWW compiler SHALL resolve it through DX_Icon
2. THE DX_WWW SHALL support icon syntax: `<Icon name="home" />` resolving to DX_Icon registry
3. WHEN building for production, THE DX_WWW SHALL tree-shake unused icons from the bundle
4. WHEN a user runs `dx www icon add <name>`, THE DX_CLI SHALL add the icon to the project's icon set
5. THE DX_WWW SHALL generate an optimized icon sprite sheet during build

### Requirement 6: DX_Font Integration

**User Story:** As a developer, I want dx-www to integrate with dx-font, so that I can use optimized web fonts with automatic subsetting.

#### Acceptance Criteria

1. WHEN a font is declared in dx.config, THE DX_WWW SHALL use DX_Font to download and optimize it
2. THE DX_WWW SHALL automatically subset fonts based on characters used in the application
3. WHEN building for production, THE DX_WWW SHALL generate optimized font files with proper preload hints
4. WHEN a user runs `dx www font add <name>`, THE DX_CLI SHALL add the font to the project configuration
5. THE DX_WWW SHALL support variable fonts with automatic axis optimization

### Requirement 7: DX_Media Integration

**User Story:** As a developer, I want dx-www to integrate with dx-media, so that images and videos are automatically optimized.

#### Acceptance Criteria

1. WHEN an image is imported in a component, THE DX_WWW compiler SHALL process it through DX_Media
2. THE DX_WWW SHALL automatically generate responsive image variants (srcset)
3. WHEN building for production, THE DX_WWW SHALL convert images to optimal formats (WebP, AVIF)
4. THE DX_WWW SHALL generate blur placeholders for images using DX_Media
5. WHEN a user runs `dx www media optimize`, THE DX_CLI SHALL optimize all media assets in the project

### Requirement 8: VS Code Extension Integration

**User Story:** As a developer, I want dx-www commands accessible from the VS Code extension, so that I can use GUI-based tooling.

#### Acceptance Criteria

1. THE DX_Extension SHALL provide a "New DX-WWW Project" command in the command palette
2. THE DX_Extension SHALL provide context menu options for generating components, routes, and API handlers
3. WHEN right-clicking a folder in the explorer, THE DX_Extension SHALL show "New Component", "New Route", "New API" options
4. THE DX_Extension SHALL provide a DX-WWW panel showing project structure, routes, and components
5. THE DX_Extension SHALL integrate with the dx-www dev server for live preview

### Requirement 9: Project Configuration Schema

**User Story:** As a developer, I want a well-defined configuration schema for dx-www projects, so that I can configure my application consistently.

#### Acceptance Criteria

1. THE DX_WWW SHALL define a configuration schema supporting: app name, entry points, output paths, features, integrations
2. WHEN a configuration file is invalid, THE DX_WWW SHALL provide specific error messages with line numbers
3. THE DX_WWW SHALL support environment-specific configuration overrides (dev, staging, production)
4. THE DX_WWW SHALL support configuration inheritance from workspace-level dx.config
5. THE Pretty_Printer SHALL format configuration files back into valid dx format (round-trip property)

### Requirement 10: Ecosystem Feature Flags

**User Story:** As a developer, I want to enable/disable dx-www features via configuration, so that I can optimize my bundle size.

#### Acceptance Criteria

1. THE DX_WWW SHALL support feature flags for: forms, query, auth, sync, offline, a11y, i18n
2. WHEN a feature is disabled, THE DX_WWW compiler SHALL tree-shake all related code
3. THE DX_CLI SHALL display enabled features when running `dx www info`
4. WHEN a user runs `dx www feature enable <name>`, THE DX_CLI SHALL update the configuration
5. THE DX_WWW SHALL validate feature dependencies and warn about missing required features
