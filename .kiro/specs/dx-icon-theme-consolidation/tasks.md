# Implementation Plan: DX Icon Theme Consolidation

## Overview

This implementation plan creates a unified DX icon theme system by consolidating assets from multiple sources and creating two new themes: DX File Icon Theme and DX Product Icon Theme.

## Tasks

- [-] 1. Set up folder structure and copy base assets
  - [-] 1.1 Create themes/icons/ folder structure in extension
    - Create `extension/themes/icons/` directory
    - Create `extension/themes/icons/fonts/` subdirectory
    - Create `extension/themes/icons/macos/` subdirectory
    - _Requirements: 6.2_

  - [ ] 1.2 Create themes/product-icons/ folder structure in extension
    - Create `extension/themes/product-icons/` directory
    - Create `extension/themes/product-icons/fonts/` subdirectory
    - _Requirements: 6.3_

  - [ ] 1.3 Copy font files for file icon theme
    - Copy `integrations/vscode/icons/file-icons.woff2` to `extension/themes/icons/fonts/`
    - Copy `integrations/vscode/icons/devopicons.woff2` to `extension/themes/icons/fonts/`
    - Copy `integrations/vscode/icons/fontawesome.woff2` to `extension/themes/icons/fonts/`
    - Copy `integrations/vscode/icons/mfixx.woff2` to `extension/themes/icons/fonts/`
    - Copy `integrations/vscode/icons/octicons.woff2` to `extension/themes/icons/fonts/`
    - _Requirements: 2.3, 6.1_

  - [ ] 1.4 Copy MacOS empty folder and file icons
    - Copy `integrations/macos-modern-vscode-theme/themes/icon/icons/big-sur/folder-generic.svg` to `extension/themes/icons/macos/`
    - Copy `integrations/macos-modern-vscode-theme/themes/icon/icons/big-sur/folder-generic-light.svg` to `extension/themes/icons/macos/`
    - Copy `integrations/macos-modern-vscode-theme/themes/icon/icons/big-sur/file-generic.svg` to `extension/themes/icons/macos/`
    - Copy `integrations/macos-modern-vscode-theme/themes/icon/icons/big-sur/file-generic-light.svg` to `extension/themes/icons/macos/`
    - _Requirements: 3.1, 3.2, 3.3_

  - [ ] 1.5 Copy font files for product icon theme
    - Copy `integrations/macos-modern-vscode-theme/themes/product-icon/vscode.woff` to `extension/themes/product-icons/fonts/`
    - Copy `integrations/intellij-theme-master/producticons/intellij-icons.woff` to `extension/themes/product-icons/fonts/`
    - _Requirements: 4.4, 6.1_

- [ ] 2. Create DX File Icon Theme
  - [ ] 2.1 Create dx-file-icon-theme.json
    - Create the theme JSON file at `extension/themes/icons/dx-file-icon-theme.json`
    - Define font sources pointing to copied woff2 files
    - Set default file icon to MacOS file-generic.svg
    - Set default folder icon to MacOS folder-generic.svg
    - Add light theme variants for file and folder icons
    - Copy icon definitions from VSCode colorless theme for file type associations
    - _Requirements: 2.1, 2.2, 3.1, 3.2_

  - [ ] 2.2 Write property test for path references in file icon theme
    - **Property 1: All Referenced Paths Resolve to Existing Files**
    - Parse dx-file-icon-theme.json and extract all path references
    - Verify each font src path exists
    - Verify each iconPath exists
    - **Validates: Requirements 2.3, 6.4**

- [ ] 3. Create DX Product Icon Theme
  - [ ] 3.1 Create dx-product-icon-theme.json
    - Create the theme JSON file at `extension/themes/product-icons/dx-product-icon-theme.json`
    - Define two font sources: macos-modern and intellij-icons
    - Add MacOS Modern icon definitions for activity bar icons
    - Add MacOS Modern icon definitions for settings and folding icons
    - Add IntelliJ icon definitions for all symbol icons
    - _Requirements: 4.1, 4.2, 4.3_

  - [ ] 3.2 Write property test for path references in product icon theme
    - **Property 1: All Referenced Paths Resolve to Existing Files**
    - Parse dx-product-icon-theme.json and extract all font src paths
    - Verify each font file exists
    - **Validates: Requirements 4.4, 6.4**

- [ ] 4. Resize and rename DX file extension icons
  - [ ] 4.1 Resize DX file extension icons to 16x16 pixels
    - Resize `extension/media/file-extension-dark.png` to 16x16 pixels
    - Resize `extension/media/file-extension-light.png` to 16x16 pixels
    - Save as `extension/media/dx-file-extension-dark.png`
    - Save as `extension/media/dx-file-extension-light.png`
    - _Requirements: 1.1, 1.2_

- [ ] 5. Update package.json with theme contributions
  - [ ] 5.1 Add file icon theme contribution
    - Add entry to contributes.iconThemes array
    - Set id to "dx-file-icon-theme"
    - Set label to "DX File Icons"
    - Set path to "./themes/icons/dx-file-icon-theme.json"
    - _Requirements: 2.4_

  - [ ] 5.2 Add product icon theme contribution
    - Add entry to contributes.productIconThemes array
    - Set id to "dx-product-icons"
    - Set label to "DX Product Icons"
    - Set path to "./themes/product-icons/dx-product-icon-theme.json"
    - _Requirements: 4.5_

  - [ ] 5.3 Update language icon paths
    - Update the dx language icon paths to use resized icons
    - Set light icon to "./media/dx-file-extension-light.png"
    - Set dark icon to "./media/dx-file-extension-dark.png"
    - _Requirements: 1.2, 5.1, 5.2_

  - [ ] 5.4 Write property test for theme registration
    - **Property 2: Theme Registration Completeness**
    - Parse package.json and extract all theme contributions
    - Verify each iconTheme path points to existing JSON file
    - Verify each productIconTheme path points to existing JSON file
    - **Validates: Requirements 2.4, 4.5**

- [ ] 6. Checkpoint - Verify all assets and themes
  - Ensure all font files are copied correctly
  - Ensure all icon files are copied correctly
  - Ensure theme JSON files are valid
  - Ensure package.json is valid JSON
  - Ask the user if questions arise

## Notes

- Each task references specific requirements for traceability
- The VSCode colorless theme uses font-based icons which are monochrome by design
- MacOS big-sur style icons are used for empty folder/file icons as they have the cleanest look
- Property tests validate that all file references in theme JSON files resolve correctly
