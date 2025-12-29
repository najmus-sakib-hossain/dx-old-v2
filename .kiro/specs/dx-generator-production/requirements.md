# Requirements Document

## Introduction

This document specifies the requirements for making `dx-generator` production-ready with 10 game-changing features that integrate with dx-cli and dx-extension. The generator enables AI agents and developers to create files from pre-compiled binary templates using triggers, keywords, and automation—saving tokens, API calls, and development time.

## Glossary

- **Generator**: The dx-generator crate that compiles and renders binary templates
- **DXT**: Binary template format (.dxt files) with zero runtime parsing
- **Trigger**: An event or keyword that initiates template generation
- **Template_Registry**: Central storage for template definitions and metadata
- **AI_Agent**: External AI system that can invoke generation via triggers
- **CLI**: The dx-cli command-line interface
- **Extension**: The VS Code dx extension
- **Hook**: A file system or editor event that triggers generation
- **Scaffold**: Multi-file project structure generation
- **Smart_Placeholder**: Context-aware placeholder with type inference and validation

## Requirements

### Requirement 1: CLI Integration with `dx gen` Command

**User Story:** As a developer, I want to generate files from templates using CLI commands, so that I can quickly scaffold code without manual file creation.

#### Acceptance Criteria

1. WHEN a user runs `dx gen <template> [params...]` THEN THE CLI SHALL compile and render the specified template with provided parameters
2. WHEN a user runs `dx gen --list` THEN THE CLI SHALL display all available templates from the Template_Registry
3. WHEN a user runs `dx gen --init` THEN THE CLI SHALL create a `.dx/templates/` directory with example templates
4. WHEN a user provides invalid parameters THEN THE CLI SHALL display a helpful error message with expected parameter types
5. WHEN a template is successfully generated THEN THE CLI SHALL output the file path and a success message
6. WHEN a user runs `dx gen <template> --dry-run` THEN THE CLI SHALL preview the output without writing files

### Requirement 2: VS Code Extension Trigger System

**User Story:** As a developer using VS Code, I want templates to auto-generate when I type specific keywords or patterns, so that I can create boilerplate instantly.

#### Acceptance Criteria

1. WHEN a user types a registered trigger keyword (e.g., `//gen:component`) and presses Enter THEN THE Extension SHALL replace the trigger with generated content
2. WHEN a user right-clicks in the editor THEN THE Extension SHALL show a "Generate from Template" context menu
3. WHEN a user invokes the command palette with "DX: Generate" THEN THE Extension SHALL show a searchable template picker
4. WHEN a template requires parameters THEN THE Extension SHALL display an input dialog for each required parameter
5. WHEN generation completes THEN THE Extension SHALL position the cursor at the first editable placeholder
6. WHEN a user hovers over a trigger keyword THEN THE Extension SHALL show a preview of the generated output

### Requirement 3: AI Agent Integration Protocol

**User Story:** As an AI agent, I want to invoke template generation via a simple protocol, so that I can create files efficiently without generating full content.

#### Acceptance Criteria

1. WHEN an AI agent sends `@dx:gen(template_name, {params})` THEN THE Generator SHALL produce the requested output
2. WHEN an AI agent requests template metadata THEN THE Generator SHALL return parameter schema and description
3. WHEN an AI agent provides partial parameters THEN THE Generator SHALL use intelligent defaults for missing values
4. WHEN generation fails THEN THE Generator SHALL return a structured error with suggestions
5. THE Generator SHALL expose a JSON-RPC interface for programmatic access
6. THE Generator SHALL track token savings metrics for AI agent usage

### Requirement 4: Smart Placeholder System with Type Inference

**User Story:** As a template author, I want placeholders that understand context and types, so that generated code is always valid.

#### Acceptance Criteria

1. WHEN a placeholder specifies a type (e.g., `{{ name: PascalCase }}`) THEN THE Generator SHALL validate and transform the input
2. WHEN a placeholder references another placeholder THEN THE Generator SHALL resolve dependencies in correct order
3. WHEN a placeholder has a default value THEN THE Generator SHALL use it when no value is provided
4. WHEN a placeholder specifies `{{ items: Array<string> }}` THEN THE Generator SHALL accept and iterate over arrays
5. WHEN a placeholder uses `{{ date: Date }}` THEN THE Generator SHALL format dates according to locale settings
6. THE Generator SHALL support computed placeholders with expressions (e.g., `{{ name | lowercase }}`)

### Requirement 5: Template Registry and Discovery

**User Story:** As a developer, I want to discover and install templates from a registry, so that I can leverage community templates.

#### Acceptance Criteria

1. WHEN a user runs `dx gen registry search <query>` THEN THE CLI SHALL search the Template_Registry and display matching templates
2. WHEN a user runs `dx gen registry install <template>` THEN THE CLI SHALL download and install the template locally
3. WHEN a user runs `dx gen registry publish` THEN THE CLI SHALL validate and publish the current template to the registry
4. THE Template_Registry SHALL store template metadata including name, description, parameters, and usage statistics
5. WHEN a template is installed THEN THE Generator SHALL verify its signature for security
6. THE Template_Registry SHALL support versioning with semantic version constraints

### Requirement 6: File System Hooks and Watch Mode

**User Story:** As a developer, I want templates to auto-generate when specific files change, so that derived files stay in sync.

#### Acceptance Criteria

1. WHEN a user configures a hook in `dx.toml` THEN THE Generator SHALL watch for the specified file patterns
2. WHEN a watched file changes THEN THE Generator SHALL regenerate dependent templates
3. WHEN a user runs `dx gen --watch` THEN THE Generator SHALL enter watch mode for all configured hooks
4. WHEN regeneration would overwrite manual changes THEN THE Generator SHALL prompt for confirmation or create a backup
5. THE Generator SHALL support debouncing to prevent excessive regeneration
6. WHEN a hook fails THEN THE Generator SHALL log the error and continue watching

### Requirement 7: Multi-File Scaffold Bundles (Fusion Mode)

**User Story:** As a developer, I want to generate entire project structures from a single command, so that I can bootstrap projects instantly.

#### Acceptance Criteria

1. WHEN a user runs `dx gen scaffold <bundle>` THEN THE Generator SHALL create all files defined in the bundle
2. WHEN a bundle defines file paths with placeholders THEN THE Generator SHALL resolve paths dynamically
3. WHEN a bundle includes conditional files THEN THE Generator SHALL include/exclude based on parameters
4. THE Generator SHALL support nested bundles for composable scaffolds
5. WHEN scaffolding completes THEN THE Generator SHALL display a summary of created files
6. THE Generator SHALL support post-generation hooks for running setup commands

### Requirement 8: Incremental Generation with XOR Patching

**User Story:** As a developer, I want only changed portions of files to be updated, so that regeneration is fast and preserves manual edits.

#### Acceptance Criteria

1. WHEN regenerating a file THEN THE Generator SHALL compute the XOR diff between old and new content
2. WHEN the diff is smaller than full content THEN THE Generator SHALL apply the patch instead of full write
3. THE Generator SHALL maintain a cache of previous generation outputs for diff computation
4. WHEN a file contains protected regions (marked with `// @dx:preserve`) THEN THE Generator SHALL preserve those sections
5. THE Generator SHALL report bytes saved through incremental updates
6. WHEN patching fails THEN THE Generator SHALL fall back to full file write

### Requirement 9: Template Compilation and Validation

**User Story:** As a template author, I want my templates validated at compile time, so that errors are caught before distribution.

#### Acceptance Criteria

1. WHEN a user runs `dx gen compile <template.hbs>` THEN THE Compiler SHALL produce a binary .dxt file
2. WHEN a template has syntax errors THEN THE Compiler SHALL report line and column numbers
3. WHEN a template references undefined placeholders THEN THE Compiler SHALL emit a warning
4. THE Compiler SHALL optimize templates by deduplicating strings and minimizing bytecode
5. WHEN compiling THEN THE Compiler SHALL generate a parameter schema for documentation
6. THE Compiler SHALL support template inheritance with `{% extends "base.dxt" %}`

### Requirement 10: Performance Metrics and Token Savings Dashboard

**User Story:** As a team lead, I want to see how much time and tokens the generator saves, so that I can justify its adoption.

#### Acceptance Criteria

1. WHEN generation completes THEN THE Generator SHALL log the time taken and bytes generated
2. THE Generator SHALL maintain cumulative statistics in `.dx/stats.json`
3. WHEN a user runs `dx gen stats` THEN THE CLI SHALL display generation metrics and estimated token savings
4. THE Extension SHALL show token savings in the status bar after generation
5. THE Generator SHALL estimate token savings by comparing template size to expanded output size
6. WHEN integrated with AI agents THEN THE Generator SHALL track API calls saved

