# Requirements Document

## Introduction

This feature consolidates multiple icon theme sources into a unified DX icon theme system for the DX VSCode extension. The goal is to create a cohesive visual experience by combining the best elements from vscode-material-icon-theme (colorless file icons), macos-modern-vscode-theme (empty folder/file icons and product icons), and intellij-theme-master (product icons), while properly sizing the DX file extension icon and supporting light/dark theme detection for logos.

## Glossary

- **DX_Extension**: The main DX VSCode extension located in the `extension/` folder
- **File_Icon_Theme**: A VSCode icon theme that provides icons for files and folders in the explorer
- **Product_Icon_Theme**: A VSCode icon theme that provides icons for UI elements like activity bar, settings, etc.
- **Material_Icon_Theme**: The vscode-material-icon-theme source in `integrations/vscode-material-icon-theme/`
- **MacOS_Theme**: The macos-modern-vscode-theme source in `integrations/macos-modern-vscode-theme/`
- **IntelliJ_Theme**: The intellij-theme-master source in `integrations/intellij-theme-master/`
- **VSCode_Colorless_Theme**: The colorless file icon theme in `integrations/vscode/icons/`
- **DX_File_Extension_Icon**: The icon displayed for `.dx` files in the explorer

## Requirements

### Requirement 1: Resize DX File Extension Icon

**User Story:** As a developer, I want the DX file extension icon to match the size of Material Icon Theme icons, so that the visual appearance is consistent across all file types.

#### Acceptance Criteria

1. WHEN the DX_Extension displays a `.dx` file icon, THE DX_File_Extension_Icon SHALL match the dimensions used by Material_Icon_Theme file icons
2. WHEN the icon is resized, THE DX_Extension SHALL rename the icon files from their current names to `dx-file-extension-theme.png` (or appropriate format)
3. THE DX_File_Extension_Icon SHALL maintain visual clarity at the resized dimensions

### Requirement 2: Create DX File Icon Theme with Colorless Style

**User Story:** As a developer, I want a colorless file icon theme for DX, so that I have a clean, minimal visual experience in the file explorer.

#### Acceptance Criteria

1. THE DX_Extension SHALL include a file icon theme based on VSCode_Colorless_Theme style
2. IF the colorless conversion of Material_Icon_Theme is not feasible, THEN THE DX_Extension SHALL use the VSCode_Colorless_Theme directly as the DX file icon theme
3. WHEN the file icon theme is created, THE DX_Extension SHALL include all necessary font files and icon definitions
4. THE file icon theme SHALL be registered in the extension's package.json contributes.iconThemes section

### Requirement 3: Use MacOS Empty Folder and File Icons

**User Story:** As a developer, I want the empty folder and file icons from MacOS Modern theme, so that I have visually appealing default icons.

#### Acceptance Criteria

1. THE DX file icon theme SHALL use empty folder icons from MacOS_Theme (specifically from `themes/icon/icons/` folder)
2. THE DX file icon theme SHALL use empty file icons from MacOS_Theme
3. WHEN selecting MacOS icons, THE DX_Extension SHALL prefer the minimal or big-sur style variants

### Requirement 4: Create DX Product Icon Theme

**User Story:** As a developer, I want a DX product icon theme that combines MacOS Settings icons with IntelliJ symbol icons, so that I have a polished UI experience.

#### Acceptance Criteria

1. THE DX_Extension SHALL include a product icon theme named "DX Product Icons"
2. THE product icon theme SHALL use "MacOS Modern" product icons for activity bar and settings icons (from MacOS_Theme `themes/product-icon/`)
3. THE product icon theme SHALL use IntelliJ_Theme product icons for code symbol icons (class, method, variable, etc.)
4. WHEN the product icon theme is created, THE DX_Extension SHALL copy all necessary font files (woff files) to the extension
5. THE product icon theme SHALL be registered in the extension's package.json contributes.productIconThemes section

### Requirement 5: Theme-Aware Logo Display

**User Story:** As a developer, I want the extension logo to automatically switch between light and dark versions based on my VSCode theme, so that the logo is always visible and aesthetically appropriate.

#### Acceptance Criteria

1. WHEN VSCode is using a dark theme, THE DX_Extension SHALL display `dark-logo.png` from `extension/media/`
2. WHEN VSCode is using a light theme, THE DX_Extension SHALL display `light-logo.png` from `extension/media/`
3. IF theme detection is not possible in the context (e.g., marketplace icon), THEN THE DX_Extension SHALL use `logo.png` as the default
4. THE logo files SHALL be located in `extension/media/` folder

### Requirement 6: Move and Organize Theme Assets

**User Story:** As a developer, I want all theme assets properly organized in the DX extension folder, so that the extension is self-contained and maintainable.

#### Acceptance Criteria

1. WHEN consolidating themes, THE DX_Extension SHALL move all required icon assets to appropriate folders within `extension/`
2. THE DX_Extension SHALL create a `themes/icons/` folder structure for file icon theme assets
3. THE DX_Extension SHALL create a `themes/product-icons/` folder structure for product icon theme assets
4. WHEN moving assets, THE DX_Extension SHALL update all path references in theme JSON files
5. THE DX_Extension SHALL NOT modify the original source folders in `integrations/`
