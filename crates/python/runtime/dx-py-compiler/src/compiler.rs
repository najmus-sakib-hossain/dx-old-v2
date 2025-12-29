//! Source-to-Bytecode Compiler
//!
//! This module provides the main SourceCompiler that transforms Python AST
//! to DPB bytecode.

use std::path::PathBuf;
use dx_py_parser::{Module, parse_module};
use dx_py_bytecode::CodeObject;
use crate::symbol_table::SymbolTable;
use crate::emitter::BytecodeEmitter;
use crate::error::CompileResult;

/// Source-to-bytecode compiler
pub struct SourceCompiler {
    /// Filename for error reporting
    filename: PathBuf,
    /// Symbol table
    symbol_table: SymbolTable,
    /// Bytecode emitter
    emitter: BytecodeEmitter,
}

impl SourceCompiler {
    /// Create a new compiler
    pub fn new(filename: PathBuf) -> Self {
        Self {
            filename,
            symbol_table: SymbolTable::new(),
            emitter: BytecodeEmitter::new(),
        }
    }

    /// Compile a Python source string to a code object
    pub fn compile_module_source(&mut self, source: &str) -> CompileResult<CodeObject> {
        let module = parse_module(source)?;
        self.compile_module(&module)
    }

    /// Compile a parsed module to a code object
    pub fn compile_module(&mut self, module: &Module) -> CompileResult<CodeObject> {
        // Analyze symbols
        self.symbol_table.analyze_module(module)?;

        // TODO: Implement full compilation in tasks 1.4-1.6
        // For now, return a minimal code object

        let code = self.emitter.build_code_object(
            "<module>".to_string(),
            self.filename.to_string_lossy().to_string(),
            1,
            0,
            0,
            0,
            dx_py_bytecode::CodeFlags::empty(),
        );

        Ok(code)
    }

    /// Get the symbol table (for testing)
    pub fn symbol_table(&self) -> &SymbolTable {
        &self.symbol_table
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compile_empty_module() {
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source("");
        assert!(result.is_ok());
    }

    #[test]
    fn test_compile_simple_assignment() {
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source("x = 1");
        assert!(result.is_ok());
    }
}
