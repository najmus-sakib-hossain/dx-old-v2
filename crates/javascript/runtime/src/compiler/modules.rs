//! Module System Implementation
//!
//! Supports:
//! - ES6 modules (import/export)
//! - CommonJS (require/module.exports)
//! - Dynamic imports
//! - Module resolution
//! - Package.json parsing with proper JSON parsing

use crate::error::{DxError, DxResult};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Module types
#[derive(Debug, Clone, PartialEq)]
pub enum ModuleType {
    ESModule,
    CommonJS,
    JSON,
}

/// Package.json structure for module resolution
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct PackageJson {
    /// Package name
    pub name: Option<String>,
    /// Package version
    pub version: Option<String>,
    /// Main entry point (CommonJS)
    pub main: Option<String>,
    /// Module entry point (ESM)
    pub module: Option<String>,
    /// Browser entry point
    pub browser: Option<String>,
    /// Module type: "module" for ESM, "commonjs" for CJS
    #[serde(rename = "type")]
    pub module_type: Option<String>,
    /// Exports field for conditional exports
    pub exports: Option<ExportsField>,
}

/// Exports field can be a string, object, or array
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum ExportsField {
    /// Simple string export: "exports": "./index.js"
    String(String),
    /// Object exports: "exports": { ".": "./index.js", "./utils": "./utils.js" }
    Object(HashMap<String, ExportsValue>),
    /// Array exports (fallback): "exports": ["./index.js", "./fallback.js"]
    Array(Vec<ExportsValue>),
}

/// Value in exports object
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum ExportsValue {
    /// Simple string
    String(String),
    /// Conditional exports: { "import": "./index.mjs", "require": "./index.cjs" }
    Conditional(HashMap<String, ExportsValue>),
    /// Array fallback
    Array(Vec<ExportsValue>),
}

impl PackageJson {
    /// Parse package.json from content
    pub fn parse(content: &str) -> DxResult<Self> {
        serde_json::from_str(content).map_err(|e| {
            DxError::ParseError(format!(
                "Invalid package.json: {} at line {} column {}",
                e,
                e.line(),
                e.column()
            ))
        })
    }

    /// Read package.json from file
    pub fn read(path: &Path) -> DxResult<Self> {
        let content =
            std::fs::read_to_string(path).map_err(|e| DxError::IoError(e.to_string()))?;
        Self::parse(&content)
    }

    /// Check if this package uses ESM by default
    pub fn is_esm(&self) -> bool {
        self.module_type.as_deref() == Some("module")
    }

    /// Get the main entry point for the given conditions
    ///
    /// Conditions are checked in order: "import", "require", "default"
    pub fn resolve_entry(&self, subpath: &str, is_esm: bool) -> Option<String> {
        // First try exports field (Node.js 12.7+)
        if let Some(exports) = &self.exports {
            if let Some(resolved) = self.resolve_exports(exports, subpath, is_esm) {
                return Some(resolved);
            }
        }

        // Fall back to main/module fields for root entry
        if subpath == "." || subpath.is_empty() {
            // Prefer module field for ESM
            if is_esm {
                if let Some(module) = &self.module {
                    return Some(module.clone());
                }
            }

            // Fall back to main
            if let Some(main) = &self.main {
                return Some(main.clone());
            }

            // Default to index.js
            return Some("index.js".to_string());
        }

        None
    }

    /// Resolve exports field according to Node.js algorithm
    fn resolve_exports(&self, exports: &ExportsField, subpath: &str, is_esm: bool) -> Option<String> {
        match exports {
            ExportsField::String(s) => {
                if subpath == "." || subpath.is_empty() {
                    Some(s.clone())
                } else {
                    None
                }
            }
            ExportsField::Object(map) => {
                // Normalize subpath
                let key = if subpath.is_empty() || subpath == "." {
                    ".".to_string()
                } else if subpath.starts_with("./") {
                    subpath.to_string()
                } else {
                    format!("./{}", subpath)
                };

                // Try exact match first
                if let Some(value) = map.get(&key) {
                    return self.resolve_exports_value(value, is_esm);
                }

                // Try pattern matching (e.g., "./*")
                for (pattern, value) in map {
                    if pattern.ends_with('*') {
                        let prefix = &pattern[..pattern.len() - 1];
                        if key.starts_with(prefix) {
                            if let Some(resolved) = self.resolve_exports_value(value, is_esm) {
                                let suffix = &key[prefix.len()..];
                                return Some(resolved.replace('*', suffix));
                            }
                        }
                    }
                }

                None
            }
            ExportsField::Array(arr) => {
                // Try each in order
                for value in arr {
                    if let Some(resolved) = self.resolve_exports_value(value, is_esm) {
                        return Some(resolved);
                    }
                }
                None
            }
        }
    }

    /// Resolve a single exports value
    fn resolve_exports_value(&self, value: &ExportsValue, is_esm: bool) -> Option<String> {
        match value {
            ExportsValue::String(s) => Some(s.clone()),
            ExportsValue::Conditional(conditions) => {
                // Check conditions in priority order
                let condition_order = if is_esm {
                    &["import", "module", "default", "require"][..]
                } else {
                    &["require", "default", "import", "module"][..]
                };

                for condition in condition_order {
                    if let Some(value) = conditions.get(*condition) {
                        return self.resolve_exports_value(value, is_esm);
                    }
                }

                // Try "node" condition as fallback
                if let Some(value) = conditions.get("node") {
                    return self.resolve_exports_value(value, is_esm);
                }

                None
            }
            ExportsValue::Array(arr) => {
                for v in arr {
                    if let Some(resolved) = self.resolve_exports_value(v, is_esm) {
                        return Some(resolved);
                    }
                }
                None
            }
        }
    }
}

/// A compiled module
#[derive(Debug, Clone)]
pub struct Module {
    /// Module path
    pub path: PathBuf,
    /// Module type
    pub module_type: ModuleType,
    /// Exported values
    pub exports: HashMap<String, usize>, // Export name -> value pointer
    /// Dependencies
    pub dependencies: Vec<String>,
}

/// Module resolver
pub struct ModuleResolver {
    /// Resolved modules cache
    modules: HashMap<PathBuf, Module>,
    /// Module search paths
    search_paths: Vec<PathBuf>,
    /// Package.json cache
    package_cache: HashMap<PathBuf, PackageJson>,
}

impl ModuleResolver {
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
            search_paths: vec![PathBuf::from("node_modules"), PathBuf::from(".")],
            package_cache: HashMap::new(),
        }
    }

    /// Resolve a module specifier to a file path
    pub fn resolve(&mut self, specifier: &str, from: &Path) -> DxResult<PathBuf> {
        // Relative imports
        if specifier.starts_with("./") || specifier.starts_with("../") {
            let base = from.parent().unwrap_or(Path::new("."));
            let path = base.join(specifier);
            let is_esm = self.is_esm_context(from);
            return self.resolve_file(&path, is_esm);
        }

        // Absolute imports
        if specifier.starts_with('/') {
            return self.resolve_file(Path::new(specifier), false);
        }

        // Package imports (may include subpath like "lodash/get")
        let (package_name, subpath) = self.parse_package_specifier(specifier);
        let is_esm = self.is_esm_context(from);
        self.resolve_package(&package_name, &subpath, is_esm)
    }

    /// Parse a package specifier into package name and subpath
    fn parse_package_specifier(&self, specifier: &str) -> (String, String) {
        // Handle scoped packages (@scope/package)
        if specifier.starts_with('@') {
            if let Some(slash_pos) = specifier[1..].find('/') {
                let scope_end = slash_pos + 1;
                if let Some(next_slash) = specifier[scope_end + 1..].find('/') {
                    let package_end = scope_end + 1 + next_slash;
                    return (
                        specifier[..package_end].to_string(),
                        specifier[package_end..].to_string(),
                    );
                }
                return (specifier.to_string(), ".".to_string());
            }
        }

        // Regular packages
        if let Some(slash_pos) = specifier.find('/') {
            (
                specifier[..slash_pos].to_string(),
                format!("./{}", &specifier[slash_pos + 1..]),
            )
        } else {
            (specifier.to_string(), ".".to_string())
        }
    }

    /// Check if the context is ESM
    fn is_esm_context(&mut self, from: &Path) -> bool {
        // Check file extension
        if let Some(ext) = from.extension().and_then(|s| s.to_str()) {
            match ext {
                "mjs" | "mts" => return true,
                "cjs" | "cts" => return false,
                _ => {}
            }
        }

        // Check nearest package.json for "type": "module"
        if let Some(pkg_dir) = self.find_package_dir(from) {
            let pkg_json_path = pkg_dir.join("package.json");
            if let Ok(pkg) = self.get_or_load_package(&pkg_json_path) {
                return pkg.is_esm();
            }
        }

        false
    }

    /// Find the nearest directory containing package.json
    fn find_package_dir(&self, from: &Path) -> Option<PathBuf> {
        let mut current = from.parent()?;
        loop {
            if current.join("package.json").exists() {
                return Some(current.to_path_buf());
            }
            current = current.parent()?;
        }
    }

    /// Get or load a package.json
    fn get_or_load_package(&mut self, path: &Path) -> DxResult<&PackageJson> {
        let path_buf = path.to_path_buf();
        if !self.package_cache.contains_key(&path_buf) {
            let pkg = PackageJson::read(path)?;
            self.package_cache.insert(path_buf.clone(), pkg);
        }
        self.package_cache
            .get(&path_buf)
            .ok_or_else(|| DxError::ModuleNotFound(path.display().to_string()))
    }

    /// Resolve a file path
    fn resolve_file(&self, path: &Path, is_esm: bool) -> DxResult<PathBuf> {
        // Try exact match
        if path.exists() && path.is_file() {
            return Ok(path.to_path_buf());
        }

        // Try with extensions
        let extensions = if is_esm {
            &[".mjs", ".mts", ".js", ".ts", ".tsx", ".jsx", ".cjs", ".cts"][..]
        } else {
            &[".js", ".ts", ".tsx", ".jsx", ".cjs", ".cts", ".mjs", ".mts"][..]
        };

        for ext in extensions {
            let path_with_ext = if path.extension().is_some() {
                path.to_path_buf()
            } else {
                PathBuf::from(format!("{}{}", path.display(), ext))
            };
            if path_with_ext.exists() && path_with_ext.is_file() {
                return Ok(path_with_ext);
            }
        }

        // Try index files
        if path.is_dir() {
            let index_files = if is_esm {
                &["index.mjs", "index.mts", "index.js", "index.ts", "index.tsx", "index.jsx"][..]
            } else {
                &["index.js", "index.ts", "index.tsx", "index.jsx", "index.mjs", "index.mts"][..]
            };

            for index in index_files {
                let index_path = path.join(index);
                if index_path.exists() {
                    return Ok(index_path);
                }
            }
        }

        Err(DxError::ModuleNotFound(path.display().to_string()))
    }

    /// Resolve a package
    fn resolve_package(&mut self, name: &str, subpath: &str, is_esm: bool) -> DxResult<PathBuf> {
        for search_path in self.search_paths.clone() {
            let package_path = search_path.join(name);

            // Try package.json
            let package_json_path = package_path.join("package.json");
            if package_json_path.exists() {
                // Load and parse package.json
                let entry = {
                    let pkg = self.get_or_load_package(&package_json_path)?;
                    pkg.resolve_entry(subpath, is_esm)
                };

                if let Some(entry) = entry {
                    let main_path = package_path.join(&entry);
                    if let Ok(resolved) = self.resolve_file(&main_path, is_esm) {
                        return Ok(resolved);
                    }
                }
            }

            // Try index files
            if let Ok(resolved) = self.resolve_file(&package_path, is_esm) {
                return Ok(resolved);
            }
        }

        Err(DxError::ModuleNotFound(name.to_string()))
    }

    /// Load a module
    pub fn load(&mut self, path: &PathBuf) -> DxResult<&Module> {
        if !self.modules.contains_key(path) {
            let module = self.compile_module(path)?;
            self.modules.insert(path.clone(), module);
        }
        self.modules
            .get(path)
            .ok_or_else(|| DxError::ModuleNotFound(path.display().to_string()))
    }

    /// Compile a module
    fn compile_module(&mut self, path: &PathBuf) -> DxResult<Module> {
        let content = std::fs::read_to_string(path).map_err(|e| DxError::IoError(e.to_string()))?;

        // Detect module type
        let module_type = if path.extension().and_then(|s| s.to_str()) == Some("json") {
            ModuleType::JSON
        } else if path.extension().and_then(|s| s.to_str()) == Some("mjs")
            || path.extension().and_then(|s| s.to_str()) == Some("mts")
        {
            ModuleType::ESModule
        } else if path.extension().and_then(|s| s.to_str()) == Some("cjs")
            || path.extension().and_then(|s| s.to_str()) == Some("cts")
        {
            ModuleType::CommonJS
        } else if content.contains("import ") || content.contains("export ") {
            ModuleType::ESModule
        } else if self.is_esm_context(path) {
            ModuleType::ESModule
        } else {
            ModuleType::CommonJS
        };

        // Extract dependencies using AST-based parsing
        let dependencies = match module_type {
            ModuleType::ESModule => {
                ESModuleParser::extract_imports(&content)
                    .into_iter()
                    .filter(|imp| !imp.is_type_only) // Skip type-only imports
                    .map(|imp| imp.specifier)
                    .collect()
            }
            ModuleType::CommonJS => {
                CommonJSParser::extract_requires(&content)
            }
            ModuleType::JSON => Vec::new(),
        };

        // Extract exports using AST-based parsing
        let export_statements = match module_type {
            ModuleType::ESModule => ESModuleParser::extract_exports(&content),
            ModuleType::CommonJS => Vec::new(), // CommonJS exports are dynamic
            ModuleType::JSON => vec![ExportStatement { name: "default".to_string(), is_default: true }],
        };
        
        let mut exports = HashMap::new();
        for (i, export) in export_statements.iter().enumerate() {
            exports.insert(export.name.clone(), i);
        }

        let module = Module {
            path: path.clone(),
            module_type,
            exports,
            dependencies,
        };

        Ok(module)
    }
}

/// ES Module parser using OXC AST
pub struct ESModuleParser;

impl ESModuleParser {
    /// Extract imports from source using proper AST parsing
    pub fn extract_imports(source: &str) -> Vec<ImportStatement> {
        let allocator = oxc_allocator::Allocator::default();
        let source_type = oxc_span::SourceType::default().with_module(true);
        let parsed = oxc_parser::Parser::new(&allocator, source, source_type).parse();
        
        if !parsed.errors.is_empty() {
            // Fall back to simple parsing on error
            return Self::extract_imports_simple(source);
        }
        
        let mut imports = Vec::new();
        
        for stmt in &parsed.program.body {
            match stmt {
                oxc_ast::ast::Statement::ImportDeclaration(import_decl) => {
                    let specifier = import_decl.source.value.to_string();
                    let mut import_names = Vec::new();
                    
                    // Collect imported names
                    if let Some(specifiers) = &import_decl.specifiers {
                        for spec in specifiers {
                            match spec {
                                oxc_ast::ast::ImportDeclarationSpecifier::ImportSpecifier(s) => {
                                    import_names.push(s.local.name.to_string());
                                }
                                oxc_ast::ast::ImportDeclarationSpecifier::ImportDefaultSpecifier(s) => {
                                    import_names.push(s.local.name.to_string());
                                }
                                oxc_ast::ast::ImportDeclarationSpecifier::ImportNamespaceSpecifier(s) => {
                                    import_names.push(format!("* as {}", s.local.name));
                                }
                            }
                        }
                    }
                    
                    imports.push(ImportStatement {
                        specifier,
                        imports: import_names,
                        is_type_only: import_decl.import_kind.is_type(),
                    });
                }
                oxc_ast::ast::Statement::ExportNamedDeclaration(export_decl) => {
                    // Handle re-exports: export { foo } from 'bar'
                    if let Some(source) = &export_decl.source {
                        let specifier = source.value.to_string();
                        let mut import_names = Vec::new();
                        
                        for spec in &export_decl.specifiers {
                            import_names.push(spec.local.name().to_string());
                        }
                        
                        imports.push(ImportStatement {
                            specifier,
                            imports: import_names,
                            is_type_only: export_decl.export_kind.is_type(),
                        });
                    }
                }
                oxc_ast::ast::Statement::ExportAllDeclaration(export_all) => {
                    // Handle: export * from 'bar'
                    let specifier = export_all.source.value.to_string();
                    imports.push(ImportStatement {
                        specifier,
                        imports: vec!["*".to_string()],
                        is_type_only: export_all.export_kind.is_type(),
                    });
                }
                _ => {}
            }
        }
        
        imports
    }
    
    /// Simple fallback import extraction (for when AST parsing fails)
    fn extract_imports_simple(source: &str) -> Vec<ImportStatement> {
        let mut imports = Vec::new();

        for line in source.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("import ") {
                if let Some(from_pos) = trimmed.find(" from ") {
                    let specifier = &trimmed[from_pos + 6..];
                    let specifier = specifier.trim().trim_matches('"').trim_matches('\'').trim_matches(';');
                    imports.push(ImportStatement {
                        specifier: specifier.to_string(),
                        imports: Vec::new(),
                        is_type_only: trimmed.contains("import type "),
                    });
                }
            }
        }

        imports
    }

    /// Extract exports from source using proper AST parsing
    pub fn extract_exports(source: &str) -> Vec<ExportStatement> {
        let allocator = oxc_allocator::Allocator::default();
        let source_type = oxc_span::SourceType::default().with_module(true);
        let parsed = oxc_parser::Parser::new(&allocator, source, source_type).parse();
        
        if !parsed.errors.is_empty() {
            // Fall back to simple parsing on error
            return Self::extract_exports_simple(source);
        }
        
        let mut exports = Vec::new();
        
        for stmt in &parsed.program.body {
            match stmt {
                oxc_ast::ast::Statement::ExportDefaultDeclaration(_) => {
                    exports.push(ExportStatement {
                        name: "default".to_string(),
                        is_default: true,
                    });
                }
                oxc_ast::ast::Statement::ExportNamedDeclaration(export_decl) => {
                    // Named exports from declaration
                    if let Some(decl) = &export_decl.declaration {
                        match decl {
                            oxc_ast::ast::Declaration::VariableDeclaration(var_decl) => {
                                for declarator in &var_decl.declarations {
                                    if let oxc_ast::ast::BindingPatternKind::BindingIdentifier(ident) = &declarator.id.kind {
                                        exports.push(ExportStatement {
                                            name: ident.name.to_string(),
                                            is_default: false,
                                        });
                                    }
                                }
                            }
                            oxc_ast::ast::Declaration::FunctionDeclaration(func_decl) => {
                                if let Some(id) = &func_decl.id {
                                    exports.push(ExportStatement {
                                        name: id.name.to_string(),
                                        is_default: false,
                                    });
                                }
                            }
                            oxc_ast::ast::Declaration::ClassDeclaration(class_decl) => {
                                if let Some(id) = &class_decl.id {
                                    exports.push(ExportStatement {
                                        name: id.name.to_string(),
                                        is_default: false,
                                    });
                                }
                            }
                            _ => {}
                        }
                    }
                    
                    // Named exports from specifiers
                    for spec in &export_decl.specifiers {
                        exports.push(ExportStatement {
                            name: spec.exported.name().to_string(),
                            is_default: false,
                        });
                    }
                }
                oxc_ast::ast::Statement::ExportAllDeclaration(export_all) => {
                    // export * from 'module' - re-exports all
                    if let Some(exported) = &export_all.exported {
                        exports.push(ExportStatement {
                            name: exported.name().to_string(),
                            is_default: false,
                        });
                    }
                }
                _ => {}
            }
        }
        
        exports
    }
    
    /// Simple fallback export extraction
    fn extract_exports_simple(source: &str) -> Vec<ExportStatement> {
        let mut exports = Vec::new();

        for line in source.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("export ") {
                exports.push(ExportStatement {
                    name: "default".to_string(),
                    is_default: trimmed.contains("export default"),
                });
            }
        }

        exports
    }
}

#[derive(Debug, Clone)]
pub struct ImportStatement {
    pub specifier: String,
    pub imports: Vec<String>,
    pub is_type_only: bool,
}

#[derive(Debug, Clone)]
pub struct ExportStatement {
    pub name: String,
    pub is_default: bool,
}

/// CommonJS parser
pub struct CommonJSParser;

impl CommonJSParser {
    /// Extract requires from source
    pub fn extract_requires(source: &str) -> Vec<String> {
        let mut requires = Vec::new();

        for line in source.lines() {
            if let Some(pos) = line.find("require(") {
                let after = &line[pos + 8..];
                if let Some(quote_start) = after.find(|c| c == '"' || c == '\'') {
                    if let Some(quote_char) = after.chars().nth(quote_start) {
                        let after_quote = &after[quote_start + 1..];
                        if let Some(quote_end) = after_quote.find(quote_char) {
                            requires.push(after_quote[..quote_end].to_string());
                        }
                    }
                }
            }
        }

        requires
    }
}
