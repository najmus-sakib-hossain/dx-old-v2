# Design Document: DX Icon Theme Consolidation

## Overview

This design consolidates multiple icon theme sources into a unified DX icon theme system for the VSCode extension. The implementation creates two new themes:
1. **DX File Icon Theme** - A colorless file icon theme using VSCode's colorless theme with MacOS empty folder/file icons
2. **DX Product Icon Theme** - A hybrid product icon theme combining MacOS Modern activity bar icons with IntelliJ symbol icons

The design also addresses DX file extension icon sizing and theme-aware logo display.

## Architecture

```
extension/
├── media/
│   ├── logo.png                    # Default logo (for marketplace)
│   ├── dark-logo.png               # Logo for dark themes
│   ├── light-logo.png              # Logo for light themes
│   ├── dx-file-extension-dark.png  # Resized DX file icon (dark)
│   └── dx-file-extension-light.png # Resized DX file icon (light)
├── themes/
│   ├── icons/
│   │   ├── dx-file-icon-theme.json # File icon theme definition
│   │   ├── fonts/                  # Font files for file icons
│   │   │   ├── file-icons.woff2
│   │   │   ├── devopicons.woff2
│   │   │   ├── fontawesome.woff2
│   │   │   ├── mfixx.woff2
│   │   │   └── octicons.woff2
│   │   └── macos/                  # MacOS folder/file icons
│   │       ├── folder-generic.svg
│   │       ├── folder-generic-light.svg
│   │       ├── file-generic.svg
│   │       └── file-generic-light.svg
│   └── product-icons/
│       ├── dx-product-icon-theme.json # Product icon theme definition
│       └── fonts/
│           ├── vscode.woff         # MacOS Modern product icons font
│           └── intellij-icons.woff # IntelliJ symbol icons font
└── package.json                    # Updated with theme contributions
```

## Components and Interfaces

### Component 1: DX File Icon Theme

The file icon theme uses the VSCode colorless icon theme structure with font-based icons. It replaces the default folder and file icons with MacOS Modern's minimal style.

**Theme JSON Structure:**
```json
{
  "fonts": [
    { "id": "fi", "src": [{ "path": "./fonts/file-icons.woff2", "format": "woff2" }] },
    { "id": "devicons", "src": [{ "path": "./fonts/devopicons.woff2", "format": "woff2" }] },
    { "id": "fa", "src": [{ "path": "./fonts/fontawesome.woff2", "format": "woff2" }] },
    { "id": "mf", "src": [{ "path": "./fonts/mfixx.woff2", "format": "woff2" }] },
    { "id": "octicons", "src": [{ "path": "./fonts/octicons.woff2", "format": "woff2" }] }
  ],
  "file": "_file",
  "folder": "_folder",
  "folderExpanded": "_folder_open",
  "rootFolder": "_repo",
  "iconDefinitions": {
    "_file": { "iconPath": "./macos/file-generic.svg" },
    "_file_light": { "iconPath": "./macos/file-generic-light.svg" },
    "_folder": { "iconPath": "./macos/folder-generic.svg" },
    "_folder_light": { "iconPath": "./macos/folder-generic-light.svg" },
    // ... font-based icon definitions from colorless theme
  },
  "light": {
    "file": "_file_light",
    "folder": "_folder_light"
  }
}
```

### Component 2: DX Product Icon Theme

The product icon theme combines two font sources:
- **vscode.woff** (from MacOS Modern): Activity bar icons, settings, folding indicators
- **intellij-icons.woff** (from IntelliJ): Code symbol icons

**Theme JSON Structure:**
```json
{
  "fonts": [
    {
      "id": "macos-modern",
      "src": [{ "path": "./fonts/vscode.woff", "format": "woff" }]
    },
    {
      "id": "intellij-icons",
      "src": [{ "path": "./fonts/intellij-icons.woff", "format": "woff" }]
    }
  ],
  "iconDefinitions": {
    // MacOS Modern icons (activity bar, settings)
    "explorer-view-icon": { "fontId": "macos-modern", "fontCharacter": "\\e000" },
    "search-view-icon": { "fontId": "macos-modern", "fontCharacter": "\\e001" },
    "run-view-icon": { "fontId": "macos-modern", "fontCharacter": "\\e002" },
    "source-control-view-icon": { "fontId": "macos-modern", "fontCharacter": "\\e003" },
    "extensions-view-icon": { "fontId": "macos-modern", "fontCharacter": "\\e004" },
    "remote-explorer-view-icon": { "fontId": "macos-modern", "fontCharacter": "\\e005" },
    "settings-view-bar-icon": { "fontId": "macos-modern", "fontCharacter": "\\e006" },
    "accounts-view-bar-icon": { "fontId": "macos-modern", "fontCharacter": "\\e007" },
    "folding-expanded": { "fontId": "macos-modern", "fontCharacter": "\\e008" },
    "folding-collapsed": { "fontId": "macos-modern", "fontCharacter": "\\e009" },
    
    // IntelliJ icons (code symbols)
    "symbol-class": { "fontId": "intellij-icons", "fontCharacter": "\\E800" },
    "symbol-struct": { "fontId": "intellij-icons", "fontCharacter": "\\E801" },
    "symbol-function": { "fontId": "intellij-icons", "fontCharacter": "\\E802" },
    "symbol-enum": { "fontId": "intellij-icons", "fontCharacter": "\\E803" },
    "symbol-method": { "fontId": "intellij-icons", "fontCharacter": "\\E804" },
    "symbol-interface": { "fontId": "intellij-icons", "fontCharacter": "\\E805" },
    "symbol-property": { "fontId": "intellij-icons", "fontCharacter": "\\E806" },
    "symbol-variable": { "fontId": "intellij-icons", "fontCharacter": "\\E807" },
    "symbol-constant": { "fontId": "intellij-icons", "fontCharacter": "\\E808" },
    "symbol-type-parameter": { "fontId": "intellij-icons", "fontCharacter": "\\E809" },
    "symbol-field": { "fontId": "intellij-icons", "fontCharacter": "\\E802" },
    "symbol-parameter": { "fontId": "intellij-icons", "fontCharacter": "\\E806" },
    "symbol-enum-member": { "fontId": "intellij-icons", "fontCharacter": "\\E803" },
    "symbol-module": { "fontId": "intellij-icons", "fontCharacter": "\\E804" }
  }
}
```

### Component 3: DX File Extension Icon Resizing

The current DX file extension icons need to be resized to match Material Icon Theme dimensions. Material Icon Theme uses 16x16 pixels for file icons in the explorer.

**Resizing Approach:**
1. Resize `file-extension-dark.png` and `file-extension-light.png` to 16x16 pixels
2. Rename to `dx-file-extension-dark.png` and `dx-file-extension-light.png`
3. Update package.json language icon references

### Component 4: Theme-Aware Logo

VSCode supports theme-aware icons through the `icon` property in package.json for language contributions. For the extension icon itself (marketplace), only a single icon is supported.

**Implementation:**
- Language icon: Uses `light` and `dark` variants in package.json
- Extension icon: Uses `logo.png` (single icon for marketplace)

## Data Models

### IconThemeDefinition
```typescript
interface IconThemeDefinition {
  fonts: FontDefinition[];
  file: string;
  folder: string;
  folderExpanded?: string;
  rootFolder?: string;
  iconDefinitions: Record<string, IconDefinition>;
  fileExtensions?: Record<string, string>;
  fileNames?: Record<string, string>;
  folderNames?: Record<string, string>;
  light?: Partial<IconThemeDefinition>;
}

interface FontDefinition {
  id: string;
  src: { path: string; format: string }[];
  weight?: string;
  style?: string;
  size?: string;
}

interface IconDefinition {
  iconPath?: string;
  fontId?: string;
  fontCharacter?: string;
  fontSize?: string;
}
```

### ProductIconThemeDefinition
```typescript
interface ProductIconThemeDefinition {
  fonts: FontDefinition[];
  iconDefinitions: Record<string, ProductIconDefinition>;
}

interface ProductIconDefinition {
  fontId: string;
  fontCharacter: string;
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: All Referenced Paths Resolve to Existing Files

*For any* path reference in a theme JSON file (font src paths, iconPath values), the referenced file SHALL exist at the specified location relative to the theme JSON file.

**Validates: Requirements 2.3, 4.4, 6.1, 6.4**

### Property 2: Theme Registration Completeness

*For any* theme (file icon theme or product icon theme) included in the extension, there SHALL exist a corresponding entry in package.json's contributes section with a valid path to the theme JSON file.

**Validates: Requirements 2.4, 4.5**

## Error Handling

1. **Missing Font Files**: If a font file is missing, VSCode will fall back to default icons. The build process should validate all font files exist.

2. **Invalid Icon Paths**: If an iconPath references a non-existent file, VSCode will show a broken icon. Validation should check all paths before packaging.

3. **Theme Loading Failures**: VSCode gracefully handles theme loading failures by reverting to default themes. No special error handling needed in extension code.

## Testing Strategy

### Unit Tests
- Verify theme JSON files are valid JSON
- Verify all required fields are present in theme definitions
- Verify package.json theme contributions are correctly formatted

### Property-Based Tests
- **Property 1 Test**: Generate all path references from theme JSON files and verify each resolves to an existing file
- **Property 2 Test**: Parse package.json and verify each theme contribution points to an existing theme JSON file

### Integration Tests
- Load the extension in VSCode and verify themes appear in theme picker
- Verify icons display correctly for sample files and folders
- Verify product icons display in activity bar and symbol views

### Manual Verification
- Visual inspection of icon sizing consistency
- Visual inspection of icon clarity at different zoom levels
- Verify theme switching works correctly (light/dark)
