# Requirements Document

## Introduction

DXM Human Format Enhancement extends the existing DX Markdown (DXM) human-readable format with advanced features inspired by the DX Serializer's human format. While the base DXM human format provides TOML-like sections and Markdown-style content, this enhancement adds auto-formatting capabilities, enhanced table rendering with Unicode box-drawing, and seamless VSCode extension integration for real-time format conversion and display.

The goal is to make the human format the primary editing experience for DXM documents, with automatic conversion to/from LLM format and beautiful visual rendering in the editor.

## Glossary

- **DXM_Human_Format**: The human-readable DXM format with Markdown-style syntax
- **DXM_Human_Formatter**: Component that formats DXM documents for human display
- **DXM_Human_Parser**: Component that parses human format back to DXM AST
- **Auto_Formatter**: System that automatically formats content on save/edit
- **Table_Renderer**: Component that renders tables with Unicode box-drawing
- **VSCode_Extension**: The DX VSCode extension providing DXM editing support
- **Format_Detector**: Component that detects whether content is LLM, Human, or Machine format
- **Live_Preview**: Real-time rendering of DXM content in the editor

## Requirements

### Requirement 1: Enhanced Human Format Parsing

**User Story:** As a developer, I want to edit DXM documents in a familiar Markdown-like syntax, so that I can work with documentation naturally.

#### Acceptance Criteria

1. WHEN parsing human format content, THE DXM_Human_Parser SHALL recognize standard Markdown headers (# to ######)
2. WHEN parsing human format content, THE DXM_Human_Parser SHALL recognize Markdown emphasis (**bold**, *italic*, ~~strikethrough~~, `code`)
3. WHEN parsing human format content, THE DXM_Human_Parser SHALL recognize Markdown links ([text](url)) and images (![alt](url))
4. WHEN parsing human format content, THE DXM_Human_Parser SHALL recognize fenced code blocks (```lang ... ```)
5. WHEN parsing human format content, THE DXM_Human_Parser SHALL recognize both Unicode box-drawing tables and GFM-style pipe tables
6. WHEN parsing human format content, THE DXM_Human_Parser SHALL recognize ordered (1. item) and unordered (- item, * item) lists
7. WHEN parsing human format content, THE DXM_Human_Parser SHALL recognize semantic blocks (> [!WARNING], > [!INFO], etc.)
8. WHEN parsing human format content, THE DXM_Human_Parser SHALL recognize reference definitions in [refs] section
9. WHEN parsing human format content, THE DXM_Human_Parser SHALL recognize priority markers ([!!!], [!!], [!]) on headers
10. IF invalid syntax is encountered, THEN THE DXM_Human_Parser SHALL return descriptive errors with line and column information

### Requirement 2: Human Format Pretty Printer

**User Story:** As a developer, I want DXM documents to be automatically formatted beautifully, so that they are easy to read and maintain.

#### Acceptance Criteria

1. THE DXM_Human_Formatter SHALL format headers with proper Markdown syntax (# to ######)
2. THE DXM_Human_Formatter SHALL format inline styles using Markdown conventions (**bold**, *italic*, ~~strike~~, `code`)
3. THE DXM_Human_Formatter SHALL format code blocks with triple backticks and language annotation
4. THE DXM_Human_Formatter SHALL format tables using Unicode box-drawing characters (┌, │, ├, └, ─, ┬, ┼, ┴, ┐, ┤)
5. THE DXM_Human_Formatter SHALL calculate optimal column widths for table alignment
6. THE DXM_Human_Formatter SHALL format lists with proper indentation and markers
7. THE DXM_Human_Formatter SHALL format semantic blocks with descriptive labels (> [!WARNING], > [!INFO])
8. THE DXM_Human_Formatter SHALL preserve reference definitions in [refs] section
9. FOR ALL valid DXM_Document objects, formatting then parsing SHALL produce an equivalent AST (round-trip property)

### Requirement 3: Auto-Formatting System

**User Story:** As a developer, I want my DXM documents to be automatically formatted on save, so that I maintain consistent style without manual effort.

#### Acceptance Criteria

1. WHEN a DXM file is saved, THE Auto_Formatter SHALL apply consistent formatting rules
2. WHEN formatting tables, THE Auto_Formatter SHALL align columns and add proper spacing
3. WHEN formatting lists, THE Auto_Formatter SHALL normalize indentation
4. WHEN formatting code blocks, THE Auto_Formatter SHALL preserve content exactly while normalizing delimiters
5. WHEN formatting headers, THE Auto_Formatter SHALL ensure consistent spacing after # markers
6. THE Auto_Formatter SHALL preserve semantic meaning while improving visual presentation
7. THE Auto_Formatter SHALL be configurable (enable/disable, indent size, table style)

### Requirement 4: Unicode Table Rendering

**User Story:** As a developer, I want tables to be displayed with beautiful Unicode borders, so that they are visually clear and professional.

#### Acceptance Criteria

1. WHEN rendering tables, THE Table_Renderer SHALL use Unicode box-drawing characters for borders
2. WHEN rendering tables, THE Table_Renderer SHALL calculate column widths based on content
3. WHEN rendering tables, THE Table_Renderer SHALL align numeric columns to the right
4. WHEN rendering tables, THE Table_Renderer SHALL align text columns to the left
5. WHEN rendering tables, THE Table_Renderer SHALL support header row with separator line
6. WHEN rendering tables, THE Table_Renderer SHALL handle multi-line cell content gracefully
7. WHEN rendering tables with many columns, THE Table_Renderer SHALL handle overflow appropriately
8. THE Table_Renderer SHALL support both Unicode and ASCII fallback modes

### Requirement 5: VSCode Extension Integration

**User Story:** As a developer using VSCode, I want seamless DXM editing with live preview and format conversion, so that I can work efficiently.

#### Acceptance Criteria

1. WHEN opening a .dxm file, THE VSCode_Extension SHALL detect the format (LLM, Human, Machine)
2. WHEN editing in human format, THE VSCode_Extension SHALL provide syntax highlighting
3. WHEN saving a .dxm file, THE VSCode_Extension SHALL optionally auto-format the content
4. THE VSCode_Extension SHALL provide a command to convert between LLM and Human formats
5. THE VSCode_Extension SHALL provide a command to toggle table rendering style (Unicode/ASCII)
6. THE VSCode_Extension SHALL provide hover information for references
7. THE VSCode_Extension SHALL provide code folding for sections and code blocks
8. WHEN errors exist, THE VSCode_Extension SHALL display inline diagnostics

### Requirement 6: Format Detection and Conversion

**User Story:** As a developer, I want automatic format detection and easy conversion, so that I can work with any DXM format seamlessly.

#### Acceptance Criteria

1. WHEN content starts with @dxm| or uses LLM syntax (N|header), THE Format_Detector SHALL identify it as LLM format
2. WHEN content starts with [meta] or uses Markdown syntax, THE Format_Detector SHALL identify it as Human format
3. WHEN content starts with DXMB magic bytes, THE Format_Detector SHALL identify it as Machine format
4. THE DXM_Converter SHALL convert LLM format to Human format preserving all content
5. THE DXM_Converter SHALL convert Human format to LLM format preserving all content
6. FOR ALL valid DXM documents, converting LLM to Human to LLM SHALL produce equivalent content

### Requirement 7: Reference Expansion and Display

**User Story:** As a developer, I want references to be displayed clearly while maintaining the compact storage, so that I can see full URLs while editing.

#### Acceptance Criteria

1. WHEN displaying references in human format, THE DXM_Human_Formatter SHALL show [^key] syntax
2. WHEN hovering over a reference, THE VSCode_Extension SHALL show the full resolved value
3. WHEN converting to human format, THE DXM_Converter SHALL preserve reference definitions in [refs] section
4. THE DXM_Human_Parser SHALL resolve references against the [refs] section
5. IF a reference is undefined, THEN THE DXM_Human_Parser SHALL report an error with suggestions

### Requirement 8: Semantic Block Rendering

**User Story:** As a developer, I want semantic blocks (warnings, info, examples) to be visually distinct, so that important information stands out.

#### Acceptance Criteria

1. WHEN rendering Warning blocks, THE DXM_Human_Formatter SHALL use > [!WARNING] syntax
2. WHEN rendering Info blocks, THE DXM_Human_Formatter SHALL use > [!INFO] syntax
3. WHEN rendering FAQ blocks, THE DXM_Human_Formatter SHALL use > [!FAQ] or > [?FAQ] syntax
4. WHEN rendering Quote blocks, THE DXM_Human_Formatter SHALL use > [!QUOTE] syntax
5. WHEN rendering Example blocks, THE DXM_Human_Formatter SHALL use > [!EXAMPLE] syntax
6. THE VSCode_Extension SHALL apply distinct styling to each semantic block type

### Requirement 9: Performance Requirements

**User Story:** As a developer, I want formatting and parsing to be fast, so that my editing experience is smooth.

#### Acceptance Criteria

1. THE DXM_Human_Parser SHALL parse documents at a rate of at least 50MB/s
2. THE DXM_Human_Formatter SHALL format documents at a rate of at least 50MB/s
3. THE Auto_Formatter SHALL complete formatting within 100ms for documents up to 100KB
4. THE Format_Detector SHALL detect format within 1ms
5. THE VSCode_Extension SHALL update syntax highlighting within 50ms of edits

### Requirement 10: Error Handling and Recovery

**User Story:** As a developer, I want clear error messages when my document has issues, so that I can quickly fix problems.

#### Acceptance Criteria

1. WHEN a syntax error occurs, THE DXM_Human_Parser SHALL report line and column numbers
2. WHEN a syntax error occurs, THE DXM_Human_Parser SHALL include a snippet of problematic content
3. WHEN a table has mismatched columns, THE DXM_Human_Parser SHALL report expected vs actual count
4. WHEN an undefined reference is used, THE DXM_Human_Parser SHALL suggest defined references
5. IF multiple errors exist, THEN THE DXM_Human_Parser SHALL report all errors (not just first)
6. THE VSCode_Extension SHALL display errors as inline diagnostics with quick-fix suggestions

