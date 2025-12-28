# Requirements Document

## Introduction

Holographic Git is a system that enables seamless DXM (DX Markdown) workflows where developers work with rich `.dxm` files locally while GitHub and other platforms see standard `.md` files. This "Phantom Mode" architecture treats the standard Markdown file as a Shadow Artifact—visible to GitHub but invisible locally. The system leverages Git's clean/smudge filters to automatically convert between formats during git operations, providing full DX power locally while maintaining perfect compatibility with legacy systems.

The implementation spans three components: the dx-markdown crate (Git filter commands), the dx-serializer crate (binary format support), and the VSCode extension (hologram view and file hiding).

## Glossary

- **DXM**: DX Markdown - the rich documentation format with binary, LLM, and human representations
- **Shadow_Artifact**: The generated `.md` file that is visible to GitHub but hidden locally
- **Hologram_View**: VSCode view that displays DXM files with full rendering capabilities
- **Clean_Filter**: Git filter that converts DXM to Markdown when staging files
- **Smudge_Filter**: Git filter that converts Markdown back to DXM on checkout
- **Phantom_Mode**: Operating mode where shadow artifacts are hidden from the local file explorer
- **DX_CLI**: The command-line interface for DX operations
- **Git_Attributes**: Git configuration file that specifies filter behavior per file type
- **Semantic_Diff**: Git diff that shows human-readable changes for binary DXM files
- **Binary_Cache**: Local cache of compiled DXM formats (.dxb, .llm) in .dx/cache/

## Requirements

### Requirement 1: Git Clean Filter (DXM to Markdown)

**User Story:** As a developer, I want my DXM files to be automatically converted to Markdown when I stage them for commit, so that GitHub can render them without special support.

#### Acceptance Criteria

1. WHEN running `dx dxm clean`, THE Clean_Filter SHALL read DXM content from stdin
2. WHEN running `dx dxm clean`, THE Clean_Filter SHALL write valid CommonMark Markdown to stdout
3. WHEN converting headers, THE Clean_Filter SHALL convert `N|Title` syntax to `# Title` syntax
4. WHEN converting inline styles, THE Clean_Filter SHALL convert postfix notation (`text!`) to Markdown (`**text**`)
5. WHEN converting code blocks, THE Clean_Filter SHALL convert `@lang ... @` to triple backticks
6. WHEN converting references, THE Clean_Filter SHALL expand `^key` to full URLs inline
7. WHEN converting tables, THE Clean_Filter SHALL output GFM-style pipe tables
8. WHEN converting semantic blocks, THE Clean_Filter SHALL output GitHub-compatible admonition syntax
9. IF the input is already Markdown, THEN THE Clean_Filter SHALL pass it through unchanged
10. IF conversion fails, THEN THE Clean_Filter SHALL exit with non-zero status and error message

### Requirement 2: Git Smudge Filter (Markdown to DXM)

**User Story:** As a developer, I want Markdown files to be automatically converted to DXM when I checkout, so that I can work with the rich format locally.

#### Acceptance Criteria

1. WHEN running `dx dxm smudge`, THE Smudge_Filter SHALL read Markdown content from stdin
2. WHEN running `dx dxm smudge`, THE Smudge_Filter SHALL write valid DXM content to stdout
3. WHEN converting headers, THE Smudge_Filter SHALL convert `# Title` to `1|Title` syntax
4. WHEN converting inline styles, THE Smudge_Filter SHALL convert `**text**` to `text!` notation
5. WHEN converting code blocks, THE Smudge_Filter SHALL convert triple backticks to `@lang ... @`
6. WHEN converting repeated URLs, THE Smudge_Filter SHALL auto-generate references
7. WHEN converting tables, THE Smudge_Filter SHALL convert GFM tables to `#t(schema)` format
8. IF the input is already DXM, THEN THE Smudge_Filter SHALL pass it through unchanged
9. IF conversion fails, THEN THE Smudge_Filter SHALL pass through original content (graceful degradation)

### Requirement 3: Repository Initialization

**User Story:** As a developer, I want to easily initialize DXM support in my repository, so that Git filters are configured automatically.

#### Acceptance Criteria

1. WHEN running `dx dxm init`, THE DX_CLI SHALL configure Git filter.dxm.clean setting
2. WHEN running `dx dxm init`, THE DX_CLI SHALL configure Git filter.dxm.smudge setting
3. WHEN running `dx dxm init`, THE DX_CLI SHALL create or update .gitattributes with `*.dxm filter=dxm diff=dxm`
4. WHEN running `dx dxm init`, THE DX_CLI SHALL create .dx/config with dxm_enabled=true
5. WHEN running `dx dxm init`, THE DX_CLI SHALL configure diff.dxm.textconv for semantic diffs
6. IF .gitattributes already exists, THEN THE DX_CLI SHALL append DXM rules without overwriting
7. WHEN initialization completes, THE DX_CLI SHALL display success message with usage instructions

### Requirement 4: Semantic Git Diff

**User Story:** As a developer, I want to see human-readable diffs for DXM files, so that I can review changes meaningfully.

#### Acceptance Criteria

1. WHEN running `git diff` on a .dxm file, THE Semantic_Diff SHALL show text-based changes
2. WHEN running `dx dxm text-view`, THE DX_CLI SHALL convert DXM to human-readable format
3. THE Semantic_Diff SHALL show header changes with level indicators
4. THE Semantic_Diff SHALL show content changes with context
5. THE Semantic_Diff SHALL be colorized when terminal supports it
6. WHEN diff.dxm.textconv is configured, Git SHALL use `dx dxm text-view` for diffs

### Requirement 5: VSCode Phantom Mode

**User Story:** As a developer using VSCode, I want shadow Markdown files to be hidden from my file explorer, so that I only see the DXM source files.

#### Acceptance Criteria

1. WHEN Phantom_Mode is enabled, THE VSCode_Extension SHALL hide `*.md` files that have corresponding `.dxm` files
2. WHEN Phantom_Mode is enabled, THE VSCode_Extension SHALL hide `.dxm.lock` files
3. THE VSCode_Extension SHALL add files.exclude patterns to workspace settings
4. THE VSCode_Extension SHALL provide a command to toggle Phantom_Mode on/off
5. WHEN a .dxm file is deleted, THE VSCode_Extension SHALL unhide the corresponding .md file
6. THE VSCode_Extension SHALL respect user's existing files.exclude settings

### Requirement 6: Hologram View Integration

**User Story:** As a developer, I want to see my DXM files rendered beautifully in VSCode, so that I can preview documentation while editing.

#### Acceptance Criteria

1. WHEN opening a .dxm file, THE Hologram_View SHALL display syntax-highlighted content
2. THE Hologram_View SHALL provide a live preview pane showing rendered HTML
3. THE Hologram_View SHALL display token count in the status bar
4. THE Hologram_View SHALL show token savings compared to equivalent Markdown
5. WHEN saving a .dxm file, THE Hologram_View SHALL update the preview automatically
6. THE Hologram_View SHALL support code folding for sections and code blocks

### Requirement 7: Binary Cache Generation

**User Story:** As a developer, I want binary caches to be generated automatically, so that runtime access is instant.

#### Acceptance Criteria

1. WHEN saving a .dxm file, THE VSCode_Extension SHALL generate .dx/cache/{name}.dxb (binary format)
2. WHEN saving a .dxm file, THE VSCode_Extension SHALL generate .dx/cache/{name}.llm (LLM format)
3. THE Binary_Cache SHALL be stored in .dx/cache/ directory
4. THE Binary_Cache SHALL be excluded from Git via .gitignore
5. WHEN the .dxm file changes, THE Binary_Cache SHALL be regenerated
6. IF cache generation fails, THEN THE VSCode_Extension SHALL display a warning

### Requirement 8: Pre-Commit Sync Hook

**User Story:** As a developer, I want shadow Markdown files to always be in sync with DXM sources, so that GitHub always shows current content.

#### Acceptance Criteria

1. WHEN running `dx dxm sync`, THE DX_CLI SHALL regenerate all shadow .md files from .dxm sources
2. THE Pre_Commit_Hook SHALL run `dx dxm sync` before each commit
3. THE Pre_Commit_Hook SHALL stage updated .md files automatically
4. IF sync fails, THEN THE Pre_Commit_Hook SHALL abort the commit with error message
5. WHEN running `dx dxm init --hooks`, THE DX_CLI SHALL install the pre-commit hook

### Requirement 9: Graceful Degradation

**User Story:** As a developer without DX installed, I want to still be able to work with the repository, so that DX is not a hard dependency.

#### Acceptance Criteria

1. WHEN cloning without DX installed, THE Repository SHALL contain valid .md files
2. WHEN DX is not installed, Git filters SHALL pass through content unchanged
3. THE .md files SHALL be fully functional CommonMark Markdown
4. WHEN DX is later installed, THE Smudge_Filter SHALL convert .md to .dxm on next checkout
5. THE Repository SHALL work normally for developers who never install DX

### Requirement 10: File Extension Handling

**User Story:** As a developer, I want consistent file extension behavior, so that I always work with .dxm locally.

#### Acceptance Criteria

1. WHEN working locally with DX, THE Developer SHALL see only .dxm files
2. WHEN pushing to GitHub, THE Repository SHALL contain .md files (via clean filter)
3. WHEN another developer with DX clones, THEY SHALL see .dxm files (via smudge filter)
4. WHEN another developer without DX clones, THEY SHALL see .md files
5. THE Clean_Filter SHALL NOT rename files (content conversion only)
6. THE Smudge_Filter SHALL NOT rename files (content conversion only)

### Requirement 11: Configuration Options

**User Story:** As a developer, I want to configure DXM behavior, so that I can customize the workflow to my needs.

#### Acceptance Criteria

1. THE DX_CLI SHALL support `--global` flag for user-level Git configuration
2. THE DX_CLI SHALL support `--local` flag for repository-level configuration
3. THE VSCode_Extension SHALL provide settings for Phantom_Mode (enable/disable)
4. THE VSCode_Extension SHALL provide settings for auto-cache generation (enable/disable)
5. THE VSCode_Extension SHALL provide settings for hologram view mode
6. WHEN configuration changes, THE System SHALL apply changes without restart

### Requirement 12: Error Handling and Diagnostics

**User Story:** As a developer, I want clear error messages when something goes wrong, so that I can troubleshoot issues.

#### Acceptance Criteria

1. WHEN clean filter fails, THE DX_CLI SHALL output error to stderr with details
2. WHEN smudge filter fails, THE DX_CLI SHALL pass through original content and log warning
3. WHEN init fails, THE DX_CLI SHALL report which step failed and why
4. THE VSCode_Extension SHALL display errors in the Problems panel
5. WHEN running `dx dxm status`, THE DX_CLI SHALL report filter configuration status
6. WHEN running `dx dxm doctor`, THE DX_CLI SHALL diagnose common configuration issues

### Requirement 13: Performance Requirements

**User Story:** As a developer, I want Git operations to remain fast, so that DXM doesn't slow down my workflow.

#### Acceptance Criteria

1. THE Clean_Filter SHALL process files at a rate of at least 10MB/s
2. THE Smudge_Filter SHALL process files at a rate of at least 10MB/s
3. THE Binary_Cache generation SHALL complete within 500ms for files up to 100KB
4. THE Phantom_Mode file hiding SHALL not impact VSCode startup time by more than 100ms
5. THE Semantic_Diff SHALL render within 200ms for typical documents

### Requirement 14: Security Considerations

**User Story:** As a developer, I want the system to be secure, so that malicious content cannot exploit the filters.

#### Acceptance Criteria

1. THE Clean_Filter SHALL validate input before processing
2. THE Smudge_Filter SHALL validate input before processing
3. THE Filters SHALL NOT execute arbitrary code from document content
4. THE Filters SHALL limit input size to prevent memory exhaustion
5. THE Binary_Cache SHALL NOT contain executable content

