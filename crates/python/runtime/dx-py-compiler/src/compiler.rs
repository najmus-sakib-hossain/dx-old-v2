//! Source-to-Bytecode Compiler
//!
//! This module provides the main SourceCompiler that transforms Python AST
//! to DPB bytecode.

use std::path::PathBuf;
use dx_py_parser::{
    Module, Statement, Expression, BinOp, UnaryOp, CmpOp, BoolOp,
    Constant as AstConstant, Arguments, Comprehension, parse_module,
};
use dx_py_bytecode::{CodeObject, CodeFlags, Constant, DpbOpcode};
use crate::symbol_table::{SymbolTable, Scope};
use crate::emitter::BytecodeEmitter;
use crate::error::{CompileError, CompileResult};

/// Source-to-bytecode compiler
pub struct SourceCompiler {
    /// Filename for error reporting
    filename: PathBuf,
    /// Symbol table
    symbol_table: SymbolTable,
    /// Bytecode emitter stack (one per scope)
    emitter_stack: Vec<BytecodeEmitter>,
    /// Current scope stack for compilation
    scope_stack: Vec<Scope>,
}

impl SourceCompiler {
    /// Create a new compiler
    pub fn new(filename: PathBuf) -> Self {
        Self {
            filename,
            symbol_table: SymbolTable::new(),
            emitter_stack: Vec::new(),
            scope_stack: Vec::new(),
        }
    }

    /// Get the current emitter
    fn emitter(&mut self) -> &mut BytecodeEmitter {
        self.emitter_stack.last_mut().expect("No emitter on stack")
    }

    /// Get the current scope
    fn current_scope(&self) -> &Scope {
        self.scope_stack.last().expect("No scope on stack")
    }

    /// Push a new emitter for a nested scope
    fn push_emitter(&mut self) {
        self.emitter_stack.push(BytecodeEmitter::new());
    }

    /// Pop the current emitter
    fn pop_emitter(&mut self) -> BytecodeEmitter {
        self.emitter_stack.pop().expect("No emitter to pop")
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

        // Get the root scope
        let root_scope = self.symbol_table.root.take()
            .ok_or_else(|| CompileError::codegen_error("No root scope"))?;

        // Push module scope and emitter
        self.scope_stack.push(root_scope);
        self.push_emitter();

        // Set up locals from symbol table
        {
            let scope = self.current_scope();
            let locals = scope.locals.clone();
            self.emitter().set_locals(locals);
        }

        // Compile module body
        for stmt in &module.body {
            self.compile_statement(stmt)?;
        }

        // Add implicit return None
        let none_idx = self.emitter().add_constant(Constant::None);
        self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
        self.emitter().emit(DpbOpcode::Return);

        // Patch jumps
        self.emitter().patch_jumps()
            .map_err(|e| CompileError::codegen_error(e))?;

        // Build code object
        let emitter = self.pop_emitter();
        let code = emitter.build_code_object(
            "<module>".to_string(),
            self.filename.to_string_lossy().to_string(),
            1,
            0,
            0,
            0,
            CodeFlags::empty(),
        );

        self.scope_stack.pop();
        Ok(code)
    }

    /// Get the symbol table (for testing)
    pub fn symbol_table(&self) -> &SymbolTable {
        &self.symbol_table
    }

    /// Compile an expression
    fn compile_expression(&mut self, expr: &Expression) -> CompileResult<()> {
        match expr {
            Expression::Constant { value, location } => {
                self.emitter().set_line(location.line);
                let const_val = self.ast_constant_to_bytecode(value);
                let idx = self.emitter().add_constant(const_val);
                self.emitter().emit_arg(DpbOpcode::LoadConst, idx);
            }

            Expression::Name { id, location } => {
                self.emitter().set_line(location.line);
                self.compile_load_name(id)?;
            }

            Expression::BinOp { left, op, right, location } => {
                self.emitter().set_line(location.line);
                self.compile_expression(left)?;
                self.compile_expression(right)?;
                let opcode = self.binop_to_opcode(*op);
                self.emitter().emit(opcode);
            }

            Expression::UnaryOp { op, operand, location } => {
                self.emitter().set_line(location.line);
                self.compile_expression(operand)?;
                let opcode = self.unaryop_to_opcode(*op);
                self.emitter().emit(opcode);
            }

            Expression::Compare { left, ops, comparators, location } => {
                self.emitter().set_line(location.line);
                self.compile_comparison(left, ops, comparators)?;
            }

            Expression::BoolOp { op, values, location } => {
                self.emitter().set_line(location.line);
                self.compile_boolop(*op, values)?;
            }

            Expression::Call { func, args, keywords, location } => {
                self.emitter().set_line(location.line);
                self.compile_call(func, args, keywords)?;
            }

            Expression::Attribute { value, attr, location } => {
                self.emitter().set_line(location.line);
                self.compile_expression(value)?;
                let name_idx = self.emitter().add_name(attr);
                self.emitter().emit_arg(DpbOpcode::LoadAttr, name_idx);
            }

            Expression::Subscript { value, slice, location } => {
                self.emitter().set_line(location.line);
                self.compile_expression(value)?;
                self.compile_expression(slice)?;
                self.emitter().emit(DpbOpcode::LoadSubscr);
            }

            Expression::List { elts, location } => {
                self.emitter().set_line(location.line);
                for elt in elts {
                    self.compile_expression(elt)?;
                }
                self.emitter().emit_arg(DpbOpcode::BuildList, elts.len() as u16);
            }

            Expression::Tuple { elts, location } => {
                self.emitter().set_line(location.line);
                for elt in elts {
                    self.compile_expression(elt)?;
                }
                self.emitter().emit_arg(DpbOpcode::BuildTuple, elts.len() as u16);
            }

            Expression::Dict { keys, values, location } => {
                self.emitter().set_line(location.line);
                self.compile_dict(keys, values)?;
            }

            Expression::Set { elts, location } => {
                self.emitter().set_line(location.line);
                for elt in elts {
                    self.compile_expression(elt)?;
                }
                self.emitter().emit_arg(DpbOpcode::BuildSet, elts.len() as u16);
            }

            Expression::IfExp { test, body, orelse, location } => {
                self.emitter().set_line(location.line);
                self.compile_ifexp(test, body, orelse)?;
            }

            Expression::ListComp { elt, generators, location } => {
                self.emitter().set_line(location.line);
                self.compile_listcomp(elt, generators)?;
            }

            Expression::Slice { lower, upper, step, location } => {
                self.emitter().set_line(location.line);
                self.compile_slice(lower, upper, step)?;
            }

            Expression::Lambda { args, body, location } => {
                self.emitter().set_line(location.line);
                self.compile_lambda(args, body)?;
            }

            Expression::Starred { value, location } => {
                self.emitter().set_line(location.line);
                self.compile_expression(value)?;
                // Starred is handled by the context (tuple unpacking, etc.)
            }

            Expression::JoinedStr { values, location } => {
                self.emitter().set_line(location.line);
                self.compile_fstring(values)?;
            }

            Expression::FormattedValue { value, conversion, format_spec, location } => {
                self.emitter().set_line(location.line);
                self.compile_formatted_value(value, *conversion, format_spec)?;
            }

            Expression::Yield { value, location } => {
                self.emitter().set_line(location.line);
                if let Some(v) = value {
                    self.compile_expression(v)?;
                } else {
                    let none_idx = self.emitter().add_constant(Constant::None);
                    self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
                }
                self.emitter().emit(DpbOpcode::Yield);
            }

            Expression::YieldFrom { value, location } => {
                self.emitter().set_line(location.line);
                self.compile_expression(value)?;
                self.emitter().emit(DpbOpcode::GetIter);
                self.emitter().emit_arg(DpbOpcode::YieldFrom, 0);
            }

            Expression::Await { value, location } => {
                self.emitter().set_line(location.line);
                self.compile_expression(value)?;
                self.emitter().emit_arg(DpbOpcode::GetAwaitable, 0);
                let none_idx = self.emitter().add_constant(Constant::None);
                self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
                self.emitter().emit_arg(DpbOpcode::YieldFrom, 0);
            }

            Expression::NamedExpr { target, value, location } => {
                self.emitter().set_line(location.line);
                self.compile_expression(value)?;
                self.emitter().emit(DpbOpcode::DupTop);
                self.compile_store_target(target)?;
            }

            _ => {
                // For any unhandled expressions, emit a placeholder
                let none_idx = self.emitter().add_constant(Constant::None);
                self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
            }
        }
        Ok(())
    }

    /// Compile a name load
    fn compile_load_name(&mut self, name: &str) -> CompileResult<()> {
        let scope = self.current_scope();

        // Check if it's a cell variable
        if let Some(idx) = scope.get_cell_index(name) {
            self.emitter().emit_arg(DpbOpcode::LoadDeref, idx);
            return Ok(());
        }

        // Check if it's a local variable
        if let Some(idx) = scope.get_local_index(name) {
            self.emitter().emit_arg(DpbOpcode::LoadFast, idx);
            return Ok(());
        }

        // Check if it's a free variable
        if let Some(idx) = scope.get_free_index(name) {
            // Free vars come after cell vars in the closure tuple
            let offset = scope.cell_vars.len() as u16;
            self.emitter().emit_arg(DpbOpcode::LoadDeref, offset + idx);
            return Ok(());
        }

        // Check if it's explicitly global
        if scope.explicit_globals.contains(name) {
            let name_idx = self.emitter().add_name(name);
            self.emitter().emit_arg(DpbOpcode::LoadGlobal, name_idx);
            return Ok(());
        }

        // Default: load as global/builtin
        let name_idx = self.emitter().add_name(name);
        self.emitter().emit_arg(DpbOpcode::LoadGlobal, name_idx);
        Ok(())
    }

    /// Compile a comparison expression
    fn compile_comparison(&mut self, left: &Expression, ops: &[CmpOp], comparators: &[Expression]) -> CompileResult<()> {
        if ops.len() == 1 {
            // Simple comparison: a < b
            self.compile_expression(left)?;
            self.compile_expression(&comparators[0])?;
            let opcode = self.cmpop_to_opcode(ops[0]);
            self.emitter().emit(opcode);
        } else {
            // Chained comparison: a < b < c
            // Becomes: a < b and b < c (but b is only evaluated once)
            self.compile_expression(left)?;

            let end_label = self.emitter().new_label();
            let mut cleanup_labels = Vec::new();

            for (i, (op, comparator)) in ops.iter().zip(comparators.iter()).enumerate() {
                self.compile_expression(comparator)?;

                if i < ops.len() - 1 {
                    // Not the last comparison, need to duplicate and check
                    self.emitter().emit(DpbOpcode::DupTop);
                    self.emitter().emit_arg(DpbOpcode::RotN, 3);
                    let opcode = self.cmpop_to_opcode(*op);
                    self.emitter().emit(opcode);

                    let cleanup = self.emitter().new_label();
                    cleanup_labels.push(cleanup);
                    self.emitter().emit_jump(DpbOpcode::JumpIfFalseOrPop, cleanup);
                } else {
                    // Last comparison
                    let opcode = self.cmpop_to_opcode(*op);
                    self.emitter().emit(opcode);
                }
            }

            self.emitter().emit_jump(DpbOpcode::Jump, end_label);

            // Cleanup: pop the duplicated value and leave False
            for cleanup in cleanup_labels {
                self.emitter().define_label(cleanup);
                self.emitter().emit_arg(DpbOpcode::RotN, 2);
                self.emitter().emit(DpbOpcode::PopTop);
            }

            self.emitter().define_label(end_label);
        }
        Ok(())
    }

    /// Compile a boolean operation (and/or)
    fn compile_boolop(&mut self, op: BoolOp, values: &[Expression]) -> CompileResult<()> {
        let end_label = self.emitter().new_label();

        for (i, value) in values.iter().enumerate() {
            self.compile_expression(value)?;

            if i < values.len() - 1 {
                match op {
                    BoolOp::And => {
                        self.emitter().emit_jump(DpbOpcode::JumpIfFalseOrPop, end_label);
                    }
                    BoolOp::Or => {
                        self.emitter().emit_jump(DpbOpcode::JumpIfTrueOrPop, end_label);
                    }
                }
            }
        }

        self.emitter().define_label(end_label);
        Ok(())
    }

    /// Compile a function call
    fn compile_call(&mut self, func: &Expression, args: &[Expression], keywords: &[dx_py_parser::Keyword]) -> CompileResult<()> {
        // Check for method call optimization
        if let Expression::Attribute { value, attr, .. } = func {
            self.compile_expression(value)?;
            let name_idx = self.emitter().add_name(attr);
            self.emitter().emit_arg(DpbOpcode::LoadMethod, name_idx);

            for arg in args {
                self.compile_expression(arg)?;
            }

            if keywords.is_empty() {
                self.emitter().emit_arg(DpbOpcode::CallMethod, args.len() as u16);
            } else {
                // Fall back to regular call for keyword args
                for kw in keywords {
                    self.compile_expression(&kw.value)?;
                }
                self.emitter().emit_arg(DpbOpcode::CallKw, (args.len() + keywords.len()) as u16);
            }
        } else {
            // Regular function call
            self.compile_expression(func)?;

            for arg in args {
                self.compile_expression(arg)?;
            }

            if keywords.is_empty() {
                self.emitter().emit_arg(DpbOpcode::Call, args.len() as u16);
            } else {
                for kw in keywords {
                    self.compile_expression(&kw.value)?;
                }
                self.emitter().emit_arg(DpbOpcode::CallKw, (args.len() + keywords.len()) as u16);
            }
        }
        Ok(())
    }

    /// Compile a dictionary literal
    fn compile_dict(&mut self, keys: &[Option<Expression>], values: &[Expression]) -> CompileResult<()> {
        let mut has_splat = false;
        for key in keys {
            if key.is_none() {
                has_splat = true;
                break;
            }
        }

        if !has_splat {
            // Simple dict: {k1: v1, k2: v2}
            for (key, value) in keys.iter().zip(values.iter()) {
                if let Some(k) = key {
                    self.compile_expression(k)?;
                }
                self.compile_expression(value)?;
            }
            self.emitter().emit_arg(DpbOpcode::BuildDict, keys.len() as u16);
        } else {
            // Dict with splat: {**d1, k: v, **d2}
            self.emitter().emit_arg(DpbOpcode::BuildDict, 0);
            for (key, value) in keys.iter().zip(values.iter()) {
                if let Some(k) = key {
                    self.compile_expression(k)?;
                    self.compile_expression(value)?;
                    self.emitter().emit_arg(DpbOpcode::MapAdd, 1);
                } else {
                    self.compile_expression(value)?;
                    self.emitter().emit_arg(DpbOpcode::DictUpdate, 1);
                }
            }
        }
        Ok(())
    }

    /// Compile a conditional expression (ternary)
    fn compile_ifexp(&mut self, test: &Expression, body: &Expression, orelse: &Expression) -> CompileResult<()> {
        let else_label = self.emitter().new_label();
        let end_label = self.emitter().new_label();

        self.compile_expression(test)?;
        self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, else_label);

        self.compile_expression(body)?;
        self.emitter().emit_jump(DpbOpcode::Jump, end_label);

        self.emitter().define_label(else_label);
        self.compile_expression(orelse)?;

        self.emitter().define_label(end_label);
        Ok(())
    }

    /// Compile a list comprehension
    fn compile_listcomp(&mut self, elt: &Expression, generators: &[Comprehension]) -> CompileResult<()> {
        // For now, compile as a simple loop
        // TODO: Create a nested code object for proper scoping
        self.emitter().emit_arg(DpbOpcode::BuildList, 0);

        if let Some(gen) = generators.first() {
            self.compile_expression(&gen.iter)?;
            self.emitter().emit(DpbOpcode::GetIter);

            let loop_label = self.emitter().new_label();
            let end_label = self.emitter().new_label();

            self.emitter().define_label(loop_label);
            self.emitter().emit_jump(DpbOpcode::ForIter, end_label);

            // Store loop variable
            self.compile_store_target(&gen.target)?;

            // Compile conditions
            let mut skip_label = None;
            for cond in &gen.ifs {
                self.compile_expression(cond)?;
                let skip = self.emitter().new_label();
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, skip);
                skip_label = Some(skip);
            }

            // Compile element and append
            self.compile_expression(elt)?;
            self.emitter().emit_arg(DpbOpcode::ListAppend, 2);

            if let Some(skip) = skip_label {
                self.emitter().define_label(skip);
            }

            self.emitter().emit_jump(DpbOpcode::Jump, loop_label);
            self.emitter().define_label(end_label);
        }

        Ok(())
    }

    /// Compile a slice expression
    fn compile_slice(&mut self, lower: &Option<Box<Expression>>, upper: &Option<Box<Expression>>, step: &Option<Box<Expression>>) -> CompileResult<()> {
        let mut count = 2u8;

        if let Some(l) = lower {
            self.compile_expression(l)?;
        } else {
            let none_idx = self.emitter().add_constant(Constant::None);
            self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
        }

        if let Some(u) = upper {
            self.compile_expression(u)?;
        } else {
            let none_idx = self.emitter().add_constant(Constant::None);
            self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
        }

        if let Some(s) = step {
            self.compile_expression(s)?;
            count = 3;
        }

        self.emitter().emit_arg(DpbOpcode::BuildSlice, count as u16);
        Ok(())
    }

    /// Compile a lambda expression
    fn compile_lambda(&mut self, _args: &Arguments, body: &Expression) -> CompileResult<()> {
        // TODO: Create a proper code object for the lambda
        // For now, just compile the body inline (incorrect but functional for simple cases)
        self.compile_expression(body)?;
        Ok(())
    }

    /// Compile an f-string
    fn compile_fstring(&mut self, values: &[Expression]) -> CompileResult<()> {
        for value in values {
            self.compile_expression(value)?;
        }
        self.emitter().emit_arg(DpbOpcode::BuildString, values.len() as u16);
        Ok(())
    }

    /// Compile a formatted value in an f-string
    fn compile_formatted_value(&mut self, value: &Expression, conversion: Option<char>, format_spec: &Option<Box<Expression>>) -> CompileResult<()> {
        self.compile_expression(value)?;

        let mut flags = 0u8;
        if let Some(conv) = conversion {
            flags |= match conv {
                's' => 1,
                'r' => 2,
                'a' => 3,
                _ => 0,
            };
        }

        if let Some(spec) = format_spec {
            self.compile_expression(spec)?;
            flags |= 4;
        }

        self.emitter().emit_arg(DpbOpcode::FormatValue, flags as u16);
        Ok(())
    }

    /// Compile a store to a target
    fn compile_store_target(&mut self, target: &Expression) -> CompileResult<()> {
        match target {
            Expression::Name { id, .. } => {
                self.compile_store_name(id)?;
            }
            Expression::Attribute { value, attr, .. } => {
                self.compile_expression(value)?;
                let name_idx = self.emitter().add_name(attr);
                self.emitter().emit_arg(DpbOpcode::StoreAttr, name_idx);
            }
            Expression::Subscript { value, slice, .. } => {
                self.compile_expression(value)?;
                self.compile_expression(slice)?;
                self.emitter().emit(DpbOpcode::StoreSubscr);
            }
            Expression::Tuple { elts, .. } | Expression::List { elts, .. } => {
                self.emitter().emit_arg(DpbOpcode::UnpackSequence, elts.len() as u16);
                for elt in elts {
                    self.compile_store_target(elt)?;
                }
            }
            Expression::Starred { value, .. } => {
                // Starred in assignment target - handled by UnpackEx
                self.compile_store_target(value)?;
            }
            _ => {
                return Err(CompileError::codegen_error("Invalid assignment target"));
            }
        }
        Ok(())
    }

    /// Compile a name store
    fn compile_store_name(&mut self, name: &str) -> CompileResult<()> {
        let scope = self.current_scope();

        // Check if it's a cell variable
        if let Some(idx) = scope.get_cell_index(name) {
            self.emitter().emit_arg(DpbOpcode::StoreDeref, idx);
            return Ok(());
        }

        // Check if it's a local variable
        if let Some(idx) = scope.get_local_index(name) {
            self.emitter().emit_arg(DpbOpcode::StoreFast, idx);
            return Ok(());
        }

        // Check if it's a free variable
        if let Some(idx) = scope.get_free_index(name) {
            let offset = scope.cell_vars.len() as u16;
            self.emitter().emit_arg(DpbOpcode::StoreDeref, offset + idx);
            return Ok(());
        }

        // Check if it's explicitly global
        if scope.explicit_globals.contains(name) {
            let name_idx = self.emitter().add_name(name);
            self.emitter().emit_arg(DpbOpcode::StoreGlobal, name_idx);
            return Ok(());
        }

        // Default: store as global (for module level)
        let name_idx = self.emitter().add_name(name);
        self.emitter().emit_arg(DpbOpcode::StoreGlobal, name_idx);
        Ok(())
    }

    /// Convert AST constant to bytecode constant
    fn ast_constant_to_bytecode(&self, value: &AstConstant) -> Constant {
        match value {
            AstConstant::None => Constant::None,
            AstConstant::Bool(b) => Constant::Bool(*b),
            AstConstant::Int(i) => Constant::Int(*i),
            AstConstant::Float(f) => Constant::Float(*f),
            AstConstant::Complex { real, imag } => Constant::Complex(*real, *imag),
            AstConstant::Str(s) => Constant::String(s.clone()),
            AstConstant::Bytes(b) => Constant::Bytes(b.clone()),
            AstConstant::Ellipsis => Constant::Ellipsis,
        }
    }

    /// Convert binary operator to opcode
    fn binop_to_opcode(&self, op: BinOp) -> DpbOpcode {
        match op {
            BinOp::Add => DpbOpcode::BinaryAdd,
            BinOp::Sub => DpbOpcode::BinarySub,
            BinOp::Mult => DpbOpcode::BinaryMul,
            BinOp::Div => DpbOpcode::BinaryDiv,
            BinOp::FloorDiv => DpbOpcode::BinaryFloorDiv,
            BinOp::Mod => DpbOpcode::BinaryMod,
            BinOp::Pow => DpbOpcode::BinaryPow,
            BinOp::LShift => DpbOpcode::BinaryLshift,
            BinOp::RShift => DpbOpcode::BinaryRshift,
            BinOp::BitOr => DpbOpcode::BinaryOr,
            BinOp::BitXor => DpbOpcode::BinaryXor,
            BinOp::BitAnd => DpbOpcode::BinaryAnd,
            BinOp::MatMult => DpbOpcode::BinaryMatMul,
        }
    }

    /// Convert unary operator to opcode
    fn unaryop_to_opcode(&self, op: UnaryOp) -> DpbOpcode {
        match op {
            UnaryOp::Invert => DpbOpcode::UnaryInvert,
            UnaryOp::Not => DpbOpcode::UnaryNot,
            UnaryOp::UAdd => DpbOpcode::UnaryPos,
            UnaryOp::USub => DpbOpcode::UnaryNeg,
        }
    }

    /// Convert comparison operator to opcode
    fn cmpop_to_opcode(&self, op: CmpOp) -> DpbOpcode {
        match op {
            CmpOp::Eq => DpbOpcode::CompareEq,
            CmpOp::NotEq => DpbOpcode::CompareNe,
            CmpOp::Lt => DpbOpcode::CompareLt,
            CmpOp::LtE => DpbOpcode::CompareLe,
            CmpOp::Gt => DpbOpcode::CompareGt,
            CmpOp::GtE => DpbOpcode::CompareGe,
            CmpOp::Is => DpbOpcode::CompareIs,
            CmpOp::IsNot => DpbOpcode::CompareIsNot,
            CmpOp::In => DpbOpcode::CompareIn,
            CmpOp::NotIn => DpbOpcode::CompareNotIn,
        }
    }

    /// Compile a statement
    fn compile_statement(&mut self, stmt: &Statement) -> CompileResult<()> {
        match stmt {
            Statement::Expr { value, location } => {
                self.emitter().set_line(location.line);
                self.compile_expression(value)?;
                self.emitter().emit(DpbOpcode::PopTop);
            }

            Statement::Assign { targets, value, location } => {
                self.emitter().set_line(location.line);
                self.compile_expression(value)?;
                for (i, target) in targets.iter().enumerate() {
                    if i < targets.len() - 1 {
                        self.emitter().emit(DpbOpcode::DupTop);
                    }
                    self.compile_store_target(target)?;
                }
            }

            Statement::AugAssign { target, op, value, location } => {
                self.emitter().set_line(location.line);
                self.compile_augassign(target, *op, value)?;
            }

            Statement::AnnAssign { target, value, .. } => {
                // Annotated assignment - just compile the value if present
                if let Some(v) = value {
                    self.compile_expression(v)?;
                    self.compile_store_target(target)?;
                }
            }

            Statement::Return { value, location } => {
                self.emitter().set_line(location.line);
                if let Some(v) = value {
                    self.compile_expression(v)?;
                } else {
                    let none_idx = self.emitter().add_constant(Constant::None);
                    self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
                }
                self.emitter().emit(DpbOpcode::Return);
            }

            Statement::If { test, body, orelse, location } => {
                self.emitter().set_line(location.line);
                self.compile_if(test, body, orelse)?;
            }

            Statement::While { test, body, orelse, location } => {
                self.emitter().set_line(location.line);
                self.compile_while(test, body, orelse)?;
            }

            Statement::For { target, iter, body, orelse, location, .. } => {
                self.emitter().set_line(location.line);
                self.compile_for(target, iter, body, orelse)?;
            }

            Statement::Try { body, handlers, orelse, finalbody, location } => {
                self.emitter().set_line(location.line);
                self.compile_try(body, handlers, orelse, finalbody)?;
            }

            Statement::With { items, body, location, .. } => {
                self.emitter().set_line(location.line);
                self.compile_with(items, body)?;
            }

            Statement::FunctionDef { name, args, body, decorators, returns, is_async, location } => {
                self.emitter().set_line(location.line);
                self.compile_function_def(name, args, body, decorators, returns, *is_async)?;
            }

            Statement::ClassDef { name, bases, keywords, body, decorators, location } => {
                self.emitter().set_line(location.line);
                self.compile_class_def(name, bases, keywords, body, decorators)?;
            }

            Statement::Import { names, location } => {
                self.emitter().set_line(location.line);
                self.compile_import(names)?;
            }

            Statement::ImportFrom { module, names, level, location } => {
                self.emitter().set_line(location.line);
                self.compile_import_from(module.as_deref(), names, *level)?;
            }

            Statement::Raise { exc, cause, location } => {
                self.emitter().set_line(location.line);
                self.compile_raise(exc, cause)?;
            }

            Statement::Assert { test, msg, location } => {
                self.emitter().set_line(location.line);
                self.compile_assert(test, msg)?;
            }

            Statement::Delete { targets, location } => {
                self.emitter().set_line(location.line);
                for target in targets {
                    self.compile_delete(target)?;
                }
            }

            Statement::Global { .. } | Statement::Nonlocal { .. } => {
                // These are handled during symbol analysis, no bytecode needed
            }

            Statement::Pass { .. } => {
                // No-op
            }

            Statement::Break { location } => {
                self.emitter().set_line(location.line);
                // Break is handled by the loop compilation
                // For now, emit a placeholder jump that will be patched
                self.emitter().emit_arg(DpbOpcode::Jump, 0);
            }

            Statement::Continue { location } => {
                self.emitter().set_line(location.line);
                // Continue is handled by the loop compilation
                self.emitter().emit_arg(DpbOpcode::Jump, 0);
            }

            Statement::Match { subject, cases, location } => {
                self.emitter().set_line(location.line);
                self.compile_match(subject, cases)?;
            }
        }
        Ok(())
    }

    /// Compile augmented assignment (+=, -=, etc.)
    fn compile_augassign(&mut self, target: &Expression, op: BinOp, value: &Expression) -> CompileResult<()> {
        // Load the target value
        self.compile_expression(target)?;
        // Load the value to add/subtract/etc.
        self.compile_expression(value)?;
        // Perform the operation
        let opcode = match op {
            BinOp::Add => DpbOpcode::InplaceAdd,
            BinOp::Sub => DpbOpcode::InplaceSub,
            BinOp::Mult => DpbOpcode::InplaceMul,
            BinOp::Div => DpbOpcode::InplaceDiv,
            BinOp::FloorDiv => DpbOpcode::InplaceFloorDiv,
            BinOp::Mod => DpbOpcode::InplaceMod,
            BinOp::Pow => DpbOpcode::InplacePow,
            BinOp::LShift => DpbOpcode::InplaceLshift,
            BinOp::RShift => DpbOpcode::InplaceRshift,
            BinOp::BitOr => DpbOpcode::InplaceOr,
            BinOp::BitXor => DpbOpcode::InplaceXor,
            BinOp::BitAnd => DpbOpcode::InplaceAnd,
            BinOp::MatMult => DpbOpcode::InplaceMatMul,
        };
        self.emitter().emit(opcode);
        // Store back to target
        self.compile_store_target(target)?;
        Ok(())
    }

    /// Compile if statement
    fn compile_if(&mut self, test: &Expression, body: &[Statement], orelse: &[Statement]) -> CompileResult<()> {
        let else_label = self.emitter().new_label();
        let end_label = self.emitter().new_label();

        // Compile test
        self.compile_expression(test)?;
        self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, else_label);

        // Compile body
        for stmt in body {
            self.compile_statement(stmt)?;
        }

        if !orelse.is_empty() {
            self.emitter().emit_jump(DpbOpcode::Jump, end_label);
        }

        // Else clause
        self.emitter().define_label(else_label);
        for stmt in orelse {
            self.compile_statement(stmt)?;
        }

        if !orelse.is_empty() {
            self.emitter().define_label(end_label);
        }

        Ok(())
    }

    /// Compile while loop
    fn compile_while(&mut self, test: &Expression, body: &[Statement], orelse: &[Statement]) -> CompileResult<()> {
        let loop_label = self.emitter().new_label();
        let else_label = self.emitter().new_label();
        let end_label = self.emitter().new_label();

        // Loop start
        self.emitter().define_label(loop_label);

        // Compile test
        self.compile_expression(test)?;
        self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, else_label);

        // Compile body
        for stmt in body {
            self.compile_statement(stmt)?;
        }

        // Jump back to loop start
        self.emitter().emit_jump(DpbOpcode::Jump, loop_label);

        // Else clause (executed if loop completes normally)
        self.emitter().define_label(else_label);
        for stmt in orelse {
            self.compile_statement(stmt)?;
        }

        self.emitter().define_label(end_label);
        Ok(())
    }

    /// Compile for loop
    fn compile_for(&mut self, target: &Expression, iter: &Expression, body: &[Statement], orelse: &[Statement]) -> CompileResult<()> {
        let loop_label = self.emitter().new_label();
        let else_label = self.emitter().new_label();
        let end_label = self.emitter().new_label();

        // Get iterator
        self.compile_expression(iter)?;
        self.emitter().emit(DpbOpcode::GetIter);

        // Loop start
        self.emitter().define_label(loop_label);
        self.emitter().emit_jump(DpbOpcode::ForIter, else_label);

        // Store loop variable
        self.compile_store_target(target)?;

        // Compile body
        for stmt in body {
            self.compile_statement(stmt)?;
        }

        // Jump back to loop start
        self.emitter().emit_jump(DpbOpcode::Jump, loop_label);

        // Else clause
        self.emitter().define_label(else_label);
        for stmt in orelse {
            self.compile_statement(stmt)?;
        }

        self.emitter().define_label(end_label);
        Ok(())
    }

    /// Compile try/except/finally
    fn compile_try(&mut self, body: &[Statement], handlers: &[dx_py_parser::ExceptHandler], orelse: &[Statement], finalbody: &[Statement]) -> CompileResult<()> {
        let except_label = self.emitter().new_label();
        let else_label = self.emitter().new_label();
        let end_label = self.emitter().new_label();

        // Setup try block
        self.emitter().emit_jump(DpbOpcode::SetupTry, except_label);

        // Compile try body
        for stmt in body {
            self.compile_statement(stmt)?;
        }

        // Pop exception handler
        self.emitter().emit_arg(DpbOpcode::PopExcept, 0);

        // Jump to else clause
        self.emitter().emit_jump(DpbOpcode::Jump, else_label);

        // Exception handlers
        self.emitter().define_label(except_label);
        for handler in handlers {
            let next_handler = self.emitter().new_label();

            if let Some(typ) = &handler.typ {
                // Check exception type
                self.emitter().emit(DpbOpcode::DupTop);
                self.compile_expression(typ)?;
                self.emitter().emit_arg(DpbOpcode::CheckExcMatch, 0);
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, next_handler);
            }

            // Pop exception from stack
            self.emitter().emit(DpbOpcode::PopTop);

            // Bind exception to name if specified
            if let Some(name) = &handler.name {
                self.compile_store_name(name)?;
            }

            // Compile handler body
            for stmt in &handler.body {
                self.compile_statement(stmt)?;
            }

            self.emitter().emit_jump(DpbOpcode::Jump, end_label);
            self.emitter().define_label(next_handler);
        }

        // Re-raise if no handler matched
        self.emitter().emit(DpbOpcode::Reraise);

        // Else clause
        self.emitter().define_label(else_label);
        for stmt in orelse {
            self.compile_statement(stmt)?;
        }

        self.emitter().define_label(end_label);

        // Finally clause
        for stmt in finalbody {
            self.compile_statement(stmt)?;
        }

        Ok(())
    }

    /// Compile with statement
    fn compile_with(&mut self, items: &[dx_py_parser::WithItem], body: &[Statement]) -> CompileResult<()> {
        // For each context manager
        for item in items {
            self.compile_expression(&item.context_expr)?;
            self.emitter().emit_arg(DpbOpcode::BeforeWith, 0);

            if let Some(vars) = &item.optional_vars {
                self.compile_store_target(vars)?;
            } else {
                self.emitter().emit(DpbOpcode::PopTop);
            }
        }

        // Compile body
        for stmt in body {
            self.compile_statement(stmt)?;
        }

        // Exit context managers (in reverse order)
        for _ in items {
            let none_idx = self.emitter().add_constant(Constant::None);
            self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
            self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
            self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
            // Call __exit__
            self.emitter().emit_arg(DpbOpcode::Call, 3);
            self.emitter().emit(DpbOpcode::PopTop);
        }

        Ok(())
    }

    /// Compile function definition
    fn compile_function_def(
        &mut self,
        name: &str,
        args: &Arguments,
        body: &[Statement],
        decorators: &[Expression],
        _returns: &Option<Box<Expression>>,
        is_async: bool,
    ) -> CompileResult<()> {
        // Compile decorators (in order, will be applied in reverse)
        for decorator in decorators {
            self.compile_expression(decorator)?;
        }

        // Calculate argument counts
        let argcount = args.args.len() as u32;
        let posonlyargcount = args.posonlyargs.len() as u32;
        let kwonlyargcount = args.kwonlyargs.len() as u32;

        // Build flags
        let mut flags = CodeFlags::OPTIMIZED | CodeFlags::NEWLOCALS;
        if args.vararg.is_some() {
            flags |= CodeFlags::VARARGS;
        }
        if args.kwarg.is_some() {
            flags |= CodeFlags::VARKEYWORDS;
        }
        if is_async {
            flags |= CodeFlags::COROUTINE;
        }

        // Compile default values
        let num_defaults = args.defaults.len();
        for default in &args.defaults {
            self.compile_expression(default)?;
        }
        if num_defaults > 0 {
            self.emitter().emit_arg(DpbOpcode::BuildTuple, num_defaults as u16);
        }

        // Compile keyword-only defaults
        let mut num_kw_defaults = 0;
        for (i, default) in args.kw_defaults.iter().enumerate() {
            if let Some(d) = default {
                let kwarg_name = &args.kwonlyargs[i].arg;
                let name_idx = self.emitter().add_constant(Constant::String(kwarg_name.clone()));
                self.emitter().emit_arg(DpbOpcode::LoadConst, name_idx);
                self.compile_expression(d)?;
                num_kw_defaults += 1;
            }
        }
        if num_kw_defaults > 0 {
            self.emitter().emit_arg(DpbOpcode::BuildDict, num_kw_defaults as u16);
        }

        // Create a placeholder code object for the function body
        // TODO: Properly compile nested function body
        let func_code = CodeObject {
            name: name.to_string(),
            qualname: name.to_string(),
            filename: self.filename.to_string_lossy().to_string(),
            firstlineno: 1,
            argcount,
            posonlyargcount,
            kwonlyargcount,
            nlocals: argcount + kwonlyargcount,
            stacksize: 10,
            flags,
            code: vec![
                DpbOpcode::LoadConst as u8, 0, 0,
                DpbOpcode::Return as u8,
            ],
            constants: vec![Constant::None],
            names: vec![],
            varnames: args.args.iter().map(|a| a.arg.clone())
                .chain(args.kwonlyargs.iter().map(|a| a.arg.clone()))
                .collect(),
            freevars: vec![],
            cellvars: vec![],
        };

        let code_idx = self.emitter().add_constant(Constant::Code(Box::new(func_code)));
        self.emitter().emit_arg(DpbOpcode::LoadConst, code_idx);

        let name_idx = self.emitter().add_constant(Constant::String(name.to_string()));
        self.emitter().emit_arg(DpbOpcode::LoadConst, name_idx);

        let mut make_flags = 0u16;
        if num_defaults > 0 {
            make_flags |= 0x01;
        }
        if num_kw_defaults > 0 {
            make_flags |= 0x02;
        }
        self.emitter().emit_arg(DpbOpcode::MakeFunction, make_flags);

        for _ in decorators {
            self.emitter().emit_arg(DpbOpcode::Call, 1);
        }

        self.compile_store_name(name)?;
        let _ = body;
        Ok(())
    }

    /// Compile class definition
    fn compile_class_def(
        &mut self,
        name: &str,
        bases: &[Expression],
        keywords: &[dx_py_parser::Keyword],
        body: &[Statement],
        decorators: &[Expression],
    ) -> CompileResult<()> {
        for decorator in decorators {
            self.compile_expression(decorator)?;
        }

        let build_class_idx = self.emitter().add_name("__build_class__");
        self.emitter().emit_arg(DpbOpcode::LoadGlobal, build_class_idx);

        let class_code = CodeObject {
            name: name.to_string(),
            qualname: name.to_string(),
            filename: self.filename.to_string_lossy().to_string(),
            firstlineno: 1,
            argcount: 0,
            posonlyargcount: 0,
            kwonlyargcount: 0,
            nlocals: 0,
            stacksize: 2,
            flags: CodeFlags::empty(),
            code: vec![
                DpbOpcode::LoadConst as u8, 0, 0,
                DpbOpcode::Return as u8,
            ],
            constants: vec![Constant::None],
            names: vec![],
            varnames: vec![],
            freevars: vec![],
            cellvars: vec![],
        };

        let code_idx = self.emitter().add_constant(Constant::Code(Box::new(class_code)));
        self.emitter().emit_arg(DpbOpcode::LoadConst, code_idx);

        let name_const_idx = self.emitter().add_constant(Constant::String(name.to_string()));
        self.emitter().emit_arg(DpbOpcode::LoadConst, name_const_idx);

        self.emitter().emit_arg(DpbOpcode::MakeFunction, 0);
        self.emitter().emit_arg(DpbOpcode::LoadConst, name_const_idx);

        for base in bases {
            self.compile_expression(base)?;
        }

        let total_args = 2 + bases.len();
        if keywords.is_empty() {
            self.emitter().emit_arg(DpbOpcode::Call, total_args as u16);
        } else {
            for kw in keywords {
                self.compile_expression(&kw.value)?;
            }
            self.emitter().emit_arg(DpbOpcode::CallKw, (total_args + keywords.len()) as u16);
        }

        for _ in decorators {
            self.emitter().emit_arg(DpbOpcode::Call, 1);
        }

        self.compile_store_name(name)?;
        let _ = body;
        Ok(())
    }

    /// Compile import statement
    fn compile_import(&mut self, names: &[dx_py_parser::Alias]) -> CompileResult<()> {
        for alias in names {
            let zero_idx = self.emitter().add_constant(Constant::Int(0));
            self.emitter().emit_arg(DpbOpcode::LoadConst, zero_idx);

            let none_idx = self.emitter().add_constant(Constant::None);
            self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);

            let name_idx = self.emitter().add_name(&alias.name);
            self.emitter().emit_arg(DpbOpcode::ImportName, name_idx);

            let store_name = if let Some(asname) = &alias.asname {
                asname.clone()
            } else if let Some(dot_pos) = alias.name.find('.') {
                alias.name[..dot_pos].to_string()
            } else {
                alias.name.clone()
            };
            self.compile_store_name(&store_name)?;
        }
        Ok(())
    }

    /// Compile from...import statement
    fn compile_import_from(&mut self, module: Option<&str>, names: &[dx_py_parser::Alias], level: usize) -> CompileResult<()> {
        let level_idx = self.emitter().add_constant(Constant::Int(level as i64));
        self.emitter().emit_arg(DpbOpcode::LoadConst, level_idx);

        let fromlist: Vec<Constant> = names.iter()
            .map(|a| Constant::String(a.name.clone()))
            .collect();
        let fromlist_idx = self.emitter().add_constant(Constant::Tuple(fromlist));
        self.emitter().emit_arg(DpbOpcode::LoadConst, fromlist_idx);

        let module_name = module.unwrap_or("");
        let name_idx = self.emitter().add_name(module_name);
        self.emitter().emit_arg(DpbOpcode::ImportName, name_idx);

        if names.len() == 1 && names[0].name == "*" {
            self.emitter().emit_arg(DpbOpcode::ImportStar, 0);
        } else {
            for alias in names {
                let attr_idx = self.emitter().add_name(&alias.name);
                self.emitter().emit_arg(DpbOpcode::ImportFrom, attr_idx);

                let store_name = alias.asname.as_ref().unwrap_or(&alias.name);
                self.compile_store_name(store_name)?;
            }
            self.emitter().emit(DpbOpcode::PopTop);
        }

        Ok(())
    }

    /// Compile raise statement
    fn compile_raise(&mut self, exc: &Option<Expression>, cause: &Option<Expression>) -> CompileResult<()> {
        match (exc, cause) {
            (None, None) => {
                self.emitter().emit(DpbOpcode::Reraise);
            }
            (Some(e), None) => {
                self.compile_expression(e)?;
                self.emitter().emit_arg(DpbOpcode::Raise, 1);
            }
            (Some(e), Some(c)) => {
                self.compile_expression(e)?;
                self.compile_expression(c)?;
                self.emitter().emit_arg(DpbOpcode::Raise, 2);
            }
            (None, Some(_)) => {
                return Err(CompileError::codegen_error("Cannot use 'from' without exception"));
            }
        }
        Ok(())
    }

    /// Compile assert statement
    fn compile_assert(&mut self, test: &Expression, msg: &Option<Expression>) -> CompileResult<()> {
        let end_label = self.emitter().new_label();

        self.compile_expression(test)?;
        self.emitter().emit_jump(DpbOpcode::PopJumpIfTrue, end_label);

        let assert_error_idx = self.emitter().add_name("AssertionError");
        self.emitter().emit_arg(DpbOpcode::LoadGlobal, assert_error_idx);

        if let Some(m) = msg {
            self.compile_expression(m)?;
            self.emitter().emit_arg(DpbOpcode::Call, 1);
        } else {
            self.emitter().emit_arg(DpbOpcode::Call, 0);
        }

        self.emitter().emit_arg(DpbOpcode::Raise, 1);
        self.emitter().define_label(end_label);
        Ok(())
    }

    /// Compile delete target
    fn compile_delete(&mut self, target: &Expression) -> CompileResult<()> {
        match target {
            Expression::Name { id, .. } => {
                let scope = self.current_scope();
                if let Some(idx) = scope.get_local_index(id) {
                    self.emitter().emit_arg(DpbOpcode::DeleteFast, idx);
                } else if scope.explicit_globals.contains(id) {
                    let name_idx = self.emitter().add_name(id);
                    self.emitter().emit_arg(DpbOpcode::DeleteGlobal, name_idx);
                } else {
                    let name_idx = self.emitter().add_name(id);
                    self.emitter().emit_arg(DpbOpcode::DeleteGlobal, name_idx);
                }
            }
            Expression::Attribute { value, attr, .. } => {
                self.compile_expression(value)?;
                let name_idx = self.emitter().add_name(attr);
                self.emitter().emit_arg(DpbOpcode::DeleteAttr, name_idx);
            }
            Expression::Subscript { value, slice, .. } => {
                self.compile_expression(value)?;
                self.compile_expression(slice)?;
                self.emitter().emit(DpbOpcode::DeleteSubscr);
            }
            Expression::Tuple { elts, .. } | Expression::List { elts, .. } => {
                for elt in elts {
                    self.compile_delete(elt)?;
                }
            }
            _ => {
                return Err(CompileError::codegen_error("Invalid delete target"));
            }
        }
        Ok(())
    }

    /// Compile match statement
    fn compile_match(&mut self, subject: &Expression, cases: &[dx_py_parser::MatchCase]) -> CompileResult<()> {
        use crate::emitter::Label;

        self.compile_expression(subject)?;

        let end_label = self.emitter().new_label();
        let mut case_labels: Vec<Label> = Vec::new();

        for _ in cases {
            case_labels.push(self.emitter().new_label());
        }

        for (i, case) in cases.iter().enumerate() {
            let next_case = if i + 1 < cases.len() {
                case_labels[i + 1]
            } else {
                end_label
            };

            self.emitter().emit(DpbOpcode::DupTop);
            self.compile_pattern(&case.pattern, next_case)?;

            if let Some(guard) = &case.guard {
                self.compile_expression(guard)?;
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, next_case);
            }

            self.emitter().emit(DpbOpcode::PopTop);

            for stmt in &case.body {
                self.compile_statement(stmt)?;
            }

            self.emitter().emit_jump(DpbOpcode::Jump, end_label);

            if i + 1 < cases.len() {
                self.emitter().define_label(case_labels[i + 1]);
            }
        }

        self.emitter().define_label(end_label);
        self.emitter().emit(DpbOpcode::PopTop);

        Ok(())
    }

    /// Compile a pattern for match statement
    fn compile_pattern(&mut self, pattern: &dx_py_parser::Pattern, fail_label: crate::emitter::Label) -> CompileResult<()> {
        use dx_py_parser::Pattern;

        match pattern {
            Pattern::MatchValue { value, .. } => {
                self.compile_expression(value)?;
                self.emitter().emit(DpbOpcode::CompareEq);
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, fail_label);
            }

            Pattern::MatchSingleton { value, .. } => {
                let const_val = self.ast_constant_to_bytecode(value);
                let idx = self.emitter().add_constant(const_val);
                self.emitter().emit_arg(DpbOpcode::LoadConst, idx);
                self.emitter().emit(DpbOpcode::CompareIs);
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, fail_label);
            }

            Pattern::MatchSequence { patterns, .. } => {
                self.emitter().emit(DpbOpcode::GetLen);
                let len_idx = self.emitter().add_constant(Constant::Int(patterns.len() as i64));
                self.emitter().emit_arg(DpbOpcode::LoadConst, len_idx);
                self.emitter().emit(DpbOpcode::CompareEq);
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, fail_label);

                for (i, pat) in patterns.iter().enumerate() {
                    self.emitter().emit(DpbOpcode::DupTop);
                    let idx = self.emitter().add_constant(Constant::Int(i as i64));
                    self.emitter().emit_arg(DpbOpcode::LoadConst, idx);
                    self.emitter().emit(DpbOpcode::LoadSubscr);
                    self.compile_pattern(pat, fail_label)?;
                    self.emitter().emit(DpbOpcode::PopTop);
                }
            }

            Pattern::MatchMapping { keys, patterns, rest, .. } => {
                for (key, pat) in keys.iter().zip(patterns.iter()) {
                    self.emitter().emit(DpbOpcode::DupTop);
                    self.compile_expression(key)?;
                    self.emitter().emit(DpbOpcode::LoadSubscr);
                    self.compile_pattern(pat, fail_label)?;
                    self.emitter().emit(DpbOpcode::PopTop);
                }
                if let Some(_name) = rest {
                    // TODO: Capture remaining keys
                }
            }

            Pattern::MatchClass { cls, patterns, kwd_attrs, kwd_patterns, .. } => {
                self.emitter().emit(DpbOpcode::DupTop);
                self.compile_expression(cls)?;
                self.emitter().emit_arg(DpbOpcode::CheckExcMatch, 0);
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, fail_label);

                for (i, pat) in patterns.iter().enumerate() {
                    self.emitter().emit(DpbOpcode::DupTop);
                    let idx = self.emitter().add_constant(Constant::Int(i as i64));
                    self.emitter().emit_arg(DpbOpcode::LoadConst, idx);
                    self.emitter().emit(DpbOpcode::LoadSubscr);
                    self.compile_pattern(pat, fail_label)?;
                    self.emitter().emit(DpbOpcode::PopTop);
                }

                for (attr, pat) in kwd_attrs.iter().zip(kwd_patterns.iter()) {
                    self.emitter().emit(DpbOpcode::DupTop);
                    let attr_idx = self.emitter().add_name(attr);
                    self.emitter().emit_arg(DpbOpcode::LoadAttr, attr_idx);
                    self.compile_pattern(pat, fail_label)?;
                    self.emitter().emit(DpbOpcode::PopTop);
                }
            }

            Pattern::MatchStar { name, .. } => {
                if let Some(n) = name {
                    self.compile_store_name(n)?;
                }
            }

            Pattern::MatchAs { pattern, name, .. } => {
                if let Some(pat) = pattern {
                    self.compile_pattern(pat, fail_label)?;
                }
                if let Some(n) = name {
                    self.emitter().emit(DpbOpcode::DupTop);
                    self.compile_store_name(n)?;
                }
            }

            Pattern::MatchOr { patterns, .. } => {
                let success_label = self.emitter().new_label();

                for (i, pat) in patterns.iter().enumerate() {
                    let next_pattern = if i + 1 < patterns.len() {
                        self.emitter().new_label()
                    } else {
                        fail_label
                    };

                    self.emitter().emit(DpbOpcode::DupTop);
                    self.compile_pattern(pat, next_pattern)?;
                    self.emitter().emit_jump(DpbOpcode::Jump, success_label);

                    if i + 1 < patterns.len() {
                        self.emitter().define_label(next_pattern);
                    }
                }

                self.emitter().define_label(success_label);
            }
        }

        Ok(())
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
        let code = result.unwrap();
        assert!(!code.code.is_empty());
    }

    #[test]
    fn test_compile_binary_op() {
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source("x = 1 + 2");
        assert!(result.is_ok());
        let code = result.unwrap();
        // Should have: LoadConst 1, LoadConst 2, BinaryAdd, StoreGlobal x, LoadConst None, Return
        assert!(code.code.len() > 5);
    }

    #[test]
    fn test_compile_comparison() {
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source("x = 1 < 2");
        assert!(result.is_ok());
    }

    #[test]
    fn test_compile_function_call() {
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source("print(1)");
        assert!(result.is_ok());
    }

    #[test]
    fn test_compile_list_literal() {
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source("x = [1, 2, 3]");
        assert!(result.is_ok());
    }

    #[test]
    fn test_compile_dict_literal() {
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source("x = {'a': 1, 'b': 2}");
        assert!(result.is_ok());
    }

    #[test]
    fn test_compile_attribute_access() {
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source("x = obj.attr");
        assert!(result.is_ok());
    }

    #[test]
    fn test_compile_subscript() {
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source("x = lst[0]");
        assert!(result.is_ok());
    }

    #[test]
    fn test_compile_ternary() {
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source("x = 1 if True else 2");
        assert!(result.is_ok());
    }

    #[test]
    fn test_compile_boolean_ops() {
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source("x = a and b or c");
        assert!(result.is_ok());
    }
}
    fn compile_augassign(&mut self, target: &Expression, op: BinOp, value: &Expression) -> CompileResult<()> {
        // Load the target value
        self.compile_expression(target)?;
        // Load the value to add/subtract/etc.
        self.compile_expression(value)?;
        // Perform the operation
        let opcode = match op {
            BinOp::Add => DpbOpcode::InplaceAdd,
            BinOp::Sub => DpbOpcode::InplaceSub,
            BinOp::Mult => DpbOpcode::InplaceMul,
            BinOp::Div => DpbOpcode::InplaceDiv,
            BinOp::FloorDiv => DpbOpcode::InplaceFloorDiv,
            BinOp::Mod => DpbOpcode::InplaceMod,
            BinOp::Pow => DpbOpcode::InplacePow,
            BinOp::LShift => DpbOpcode::InplaceLshift,
            BinOp::RShift => DpbOpcode::InplaceRshift,
            BinOp::BitOr => DpbOpcode::InplaceOr,
            BinOp::BitXor => DpbOpcode::InplaceXor,
            BinOp::BitAnd => DpbOpcode::InplaceAnd,
            BinOp::MatMult => DpbOpcode::InplaceMatMul,
        };
        self.emitter().emit(opcode);
        // Store back to target
        self.compile_store_target(target)?;
        Ok(())
    }

    /// Compile if statement
    fn compile_if(&mut self, test: &Expression, body: &[Statement], orelse: &[Statement]) -> CompileResult<()> {
        let else_label = self.emitter().new_label();
        let end_label = self.emitter().new_label();

        // Compile test
        self.compile_expression(test)?;
        self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, else_label);

        // Compile body
        for stmt in body {
            self.compile_statement(stmt)?;
        }

        if !orelse.is_empty() {
            self.emitter().emit_jump(DpbOpcode::Jump, end_label);
        }

        // Else clause
        self.emitter().define_label(else_label);
        for stmt in orelse {
            self.compile_statement(stmt)?;
        }

        if !orelse.is_empty() {
            self.emitter().define_label(end_label);
        }

        Ok(())
    }

    /// Compile while loop
    fn compile_while(&mut self, test: &Expression, body: &[Statement], orelse: &[Statement]) -> CompileResult<()> {
        let loop_label = self.emitter().new_label();
        let else_label = self.emitter().new_label();
        let end_label = self.emitter().new_label();

        // Loop start
        self.emitter().define_label(loop_label);

        // Compile test
        self.compile_expression(test)?;
        self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, else_label);

        // Compile body
        for stmt in body {
            self.compile_statement(stmt)?;
        }

        // Jump back to loop start
        self.emitter().emit_jump(DpbOpcode::Jump, loop_label);

        // Else clause (executed if loop completes normally)
        self.emitter().define_label(else_label);
        for stmt in orelse {
            self.compile_statement(stmt)?;
        }

        self.emitter().define_label(end_label);
        Ok(())
    }

    /// Compile for loop
    fn compile_for(&mut self, target: &Expression, iter: &Expression, body: &[Statement], orelse: &[Statement]) -> CompileResult<()> {
        let loop_label = self.emitter().new_label();
        let else_label = self.emitter().new_label();
        let end_label = self.emitter().new_label();

        // Get iterator
        self.compile_expression(iter)?;
        self.emitter().emit(DpbOpcode::GetIter);

        // Loop start
        self.emitter().define_label(loop_label);
        self.emitter().emit_jump(DpbOpcode::ForIter, else_label);

        // Store loop variable
        self.compile_store_target(target)?;

        // Compile body
        for stmt in body {
            self.compile_statement(stmt)?;
        }

        // Jump back to loop start
        self.emitter().emit_jump(DpbOpcode::Jump, loop_label);

        // Else clause
        self.emitter().define_label(else_label);
        for stmt in orelse {
            self.compile_statement(stmt)?;
        }

        self.emitter().define_label(end_label);
        Ok(())
    }

    /// Compile try/except/finally
    fn compile_try(&mut self, body: &[Statement], handlers: &[dx_py_parser::ExceptHandler], orelse: &[Statement], finalbody: &[Statement]) -> CompileResult<()> {
        let except_label = self.emitter().new_label();
        let else_label = self.emitter().new_label();
        let end_label = self.emitter().new_label();

        // Setup try block
        self.emitter().emit_jump(DpbOpcode::SetupTry, except_label);

        // Compile try body
        for stmt in body {
            self.compile_statement(stmt)?;
        }

        // Pop exception handler
        self.emitter().emit_arg(DpbOpcode::PopExcept, 0);

        // Jump to else clause
        self.emitter().emit_jump(DpbOpcode::Jump, else_label);

        // Exception handlers
        self.emitter().define_label(except_label);
        for handler in handlers {
            let next_handler = self.emitter().new_label();

            if let Some(typ) = &handler.typ {
                // Check exception type
                self.emitter().emit(DpbOpcode::DupTop);
                self.compile_expression(typ)?;
                self.emitter().emit_arg(DpbOpcode::CheckExcMatch, 0);
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, next_handler);
            }

            // Pop exception from stack
            self.emitter().emit(DpbOpcode::PopTop);

            // Bind exception to name if specified
            if let Some(name) = &handler.name {
                self.compile_store_name(name)?;
            }

            // Compile handler body
            for stmt in &handler.body {
                self.compile_statement(stmt)?;
            }

            self.emitter().emit_jump(DpbOpcode::Jump, end_label);
            self.emitter().define_label(next_handler);
        }

        // Re-raise if no handler matched
        self.emitter().emit(DpbOpcode::Reraise);

        // Else clause
        self.emitter().define_label(else_label);
        for stmt in orelse {
            self.compile_statement(stmt)?;
        }

        self.emitter().define_label(end_label);

        // Finally clause
        for stmt in finalbody {
            self.compile_statement(stmt)?;
        }

        Ok(())
    }

    /// Compile with statement
    fn compile_with(&mut self, items: &[dx_py_parser::WithItem], body: &[Statement]) -> CompileResult<()> {
        // For each context manager
        for item in items {
            self.compile_expression(&item.context_expr)?;
            self.emitter().emit_arg(DpbOpcode::BeforeWith, 0);

            if let Some(vars) = &item.optional_vars {
                self.compile_store_target(vars)?;
            } else {
                self.emitter().emit(DpbOpcode::PopTop);
            }
        }

        // Compile body
        for stmt in body {
            self.compile_statement(stmt)?;
        }

        // Exit context managers (in reverse order)
        for _ in items {
            let none_idx = self.emitter().add_constant(Constant::None);
            self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
            self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
            self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);
            // Call __exit__
            self.emitter().emit_arg(DpbOpcode::Call, 3);
            self.emitter().emit(DpbOpcode::PopTop);
        }

        Ok(())
    }

impl SourceCompiler {
    /// Compile function definition
    fn compile_function_def(
        &mut self,
        name: &str,
        args: &Arguments,
        body: &[Statement],
        decorators: &[Expression],
        _returns: &Option<Box<Expression>>,
        is_async: bool,
    ) -> CompileResult<()> {
        // Compile decorators (in order, will be applied in reverse)
        for decorator in decorators {
            self.compile_expression(decorator)?;
        }

        // TODO: Create a proper nested code object for the function
        // For now, create a simplified code object
        
        // Calculate argument counts
        let argcount = args.args.len() as u32;
        let posonlyargcount = args.posonlyargs.len() as u32;
        let kwonlyargcount = args.kwonlyargs.len() as u32;

        // Build flags
        let mut flags = CodeFlags::OPTIMIZED | CodeFlags::NEWLOCALS;
        if args.vararg.is_some() {
            flags |= CodeFlags::VARARGS;
        }
        if args.kwarg.is_some() {
            flags |= CodeFlags::VARKEYWORDS;
        }
        if is_async {
            flags |= CodeFlags::COROUTINE;
        }

        // Compile default values
        let num_defaults = args.defaults.len();
        for default in &args.defaults {
            self.compile_expression(default)?;
        }
        if num_defaults > 0 {
            self.emitter().emit_arg(DpbOpcode::BuildTuple, num_defaults as u16);
        }

        // Compile keyword-only defaults
        let mut num_kw_defaults = 0;
        for (i, default) in args.kw_defaults.iter().enumerate() {
            if let Some(d) = default {
                let kwarg_name = &args.kwonlyargs[i].arg;
                let name_idx = self.emitter().add_constant(Constant::String(kwarg_name.clone()));
                self.emitter().emit_arg(DpbOpcode::LoadConst, name_idx);
                self.compile_expression(d)?;
                num_kw_defaults += 1;
            }
        }
        if num_kw_defaults > 0 {
            self.emitter().emit_arg(DpbOpcode::BuildDict, num_kw_defaults as u16);
        }

        // Create a nested code object for the function body
        // For now, we'll create a placeholder code object
        let func_code = CodeObject {
            name: name.to_string(),
            qualname: name.to_string(),
            filename: self.filename.to_string_lossy().to_string(),
            firstlineno: 1,
            argcount,
            posonlyargcount,
            kwonlyargcount,
            nlocals: argcount + kwonlyargcount,
            stacksize: 10, // Placeholder
            flags,
            code: vec![
                DpbOpcode::LoadConst as u8, 0, 0, // Load None
                DpbOpcode::Return as u8,
            ],
            constants: vec![Constant::None],
            names: vec![],
            varnames: args.args.iter().map(|a| a.arg.clone())
                .chain(args.kwonlyargs.iter().map(|a| a.arg.clone()))
                .collect(),
            freevars: vec![],
            cellvars: vec![],
        };

        // Add code object as constant
        let code_idx = self.emitter().add_constant(Constant::Code(Box::new(func_code)));
        self.emitter().emit_arg(DpbOpcode::LoadConst, code_idx);

        // Load function name
        let name_idx = self.emitter().add_constant(Constant::String(name.to_string()));
        self.emitter().emit_arg(DpbOpcode::LoadConst, name_idx);

        // Make function
        let mut make_flags = 0u16;
        if num_defaults > 0 {
            make_flags |= 0x01; // Has defaults
        }
        if num_kw_defaults > 0 {
            make_flags |= 0x02; // Has kwonly defaults
        }
        self.emitter().emit_arg(DpbOpcode::MakeFunction, make_flags);

        // Apply decorators (in reverse order)
        for _ in decorators {
            self.emitter().emit_arg(DpbOpcode::Call, 1);
        }

        // Store the function
        self.compile_store_name(name)?;

        // Note: In a full implementation, we would:
        // 1. Push a new scope for the function
        // 2. Compile the function body
        // 3. Pop the scope and create the code object
        // This is simplified for now
        let _ = body; // Suppress unused warning

        Ok(())
    }

    /// Compile class definition
    fn compile_class_def(
        &mut self,
        name: &str,
        bases: &[Expression],
        keywords: &[dx_py_parser::Keyword],
        body: &[Statement],
        decorators: &[Expression],
    ) -> CompileResult<()> {
        // Compile decorators
        for decorator in decorators {
            self.compile_expression(decorator)?;
        }

        // Load __build_class__ builtin
        let build_class_idx = self.emitter().add_name("__build_class__");
        self.emitter().emit_arg(DpbOpcode::LoadGlobal, build_class_idx);

        // Create a code object for the class body
        // For now, create a placeholder
        let class_code = CodeObject {
            name: name.to_string(),
            qualname: name.to_string(),
            filename: self.filename.to_string_lossy().to_string(),
            firstlineno: 1,
            argcount: 0,
            posonlyargcount: 0,
            kwonlyargcount: 0,
            nlocals: 0,
            stacksize: 2,
            flags: CodeFlags::empty(),
            code: vec![
                DpbOpcode::LoadConst as u8, 0, 0, // Load None
                DpbOpcode::Return as u8,
            ],
            constants: vec![Constant::None],
            names: vec![],
            varnames: vec![],
            freevars: vec![],
            cellvars: vec![],
        };

        let code_idx = self.emitter().add_constant(Constant::Code(Box::new(class_code)));
        self.emitter().emit_arg(DpbOpcode::LoadConst, code_idx);

        // Load class name
        let name_const_idx = self.emitter().add_constant(Constant::String(name.to_string()));
        self.emitter().emit_arg(DpbOpcode::LoadConst, name_const_idx);

        // Make function for class body
        self.emitter().emit_arg(DpbOpcode::MakeFunction, 0);

        // Load class name again for __build_class__
        self.emitter().emit_arg(DpbOpcode::LoadConst, name_const_idx);

        // Compile base classes
        for base in bases {
            self.compile_expression(base)?;
        }

        // Call __build_class__(func, name, *bases, **keywords)
        let total_args = 2 + bases.len();
        if keywords.is_empty() {
            self.emitter().emit_arg(DpbOpcode::Call, total_args as u16);
        } else {
            for kw in keywords {
                self.compile_expression(&kw.value)?;
            }
            self.emitter().emit_arg(DpbOpcode::CallKw, (total_args + keywords.len()) as u16);
        }

        // Apply decorators (in reverse order)
        for _ in decorators {
            self.emitter().emit_arg(DpbOpcode::Call, 1);
        }

        // Store the class
        self.compile_store_name(name)?;

        let _ = body; // Suppress unused warning - body compiled in class code object

        Ok(())
    }

    /// Compile import statement
    fn compile_import(&mut self, names: &[dx_py_parser::Alias]) -> CompileResult<()> {
        for alias in names {
            // Load import level (0 for absolute import)
            let zero_idx = self.emitter().add_constant(Constant::Int(0));
            self.emitter().emit_arg(DpbOpcode::LoadConst, zero_idx);

            // Load None for fromlist
            let none_idx = self.emitter().add_constant(Constant::None);
            self.emitter().emit_arg(DpbOpcode::LoadConst, none_idx);

            // Import the module
            let name_idx = self.emitter().add_name(&alias.name);
            self.emitter().emit_arg(DpbOpcode::ImportName, name_idx);

            // Store with alias or first part of dotted name
            let store_name = if let Some(asname) = &alias.asname {
                asname.clone()
            } else if let Some(dot_pos) = alias.name.find('.') {
                alias.name[..dot_pos].to_string()
            } else {
                alias.name.clone()
            };
            self.compile_store_name(&store_name)?;
        }
        Ok(())
    }

    /// Compile from...import statement
    fn compile_import_from(&mut self, module: Option<&str>, names: &[dx_py_parser::Alias], level: usize) -> CompileResult<()> {
        // Load import level
        let level_idx = self.emitter().add_constant(Constant::Int(level as i64));
        self.emitter().emit_arg(DpbOpcode::LoadConst, level_idx);

        // Build fromlist tuple
        let fromlist: Vec<Constant> = names.iter()
            .map(|a| Constant::String(a.name.clone()))
            .collect();
        let fromlist_idx = self.emitter().add_constant(Constant::Tuple(fromlist));
        self.emitter().emit_arg(DpbOpcode::LoadConst, fromlist_idx);

        // Import the module
        let module_name = module.unwrap_or("");
        let name_idx = self.emitter().add_name(module_name);
        self.emitter().emit_arg(DpbOpcode::ImportName, name_idx);

        // Check for "from x import *"
        if names.len() == 1 && names[0].name == "*" {
            self.emitter().emit_arg(DpbOpcode::ImportStar, 0);
        } else {
            // Import each name
            for alias in names {
                let attr_idx = self.emitter().add_name(&alias.name);
                self.emitter().emit_arg(DpbOpcode::ImportFrom, attr_idx);

                let store_name = alias.asname.as_ref().unwrap_or(&alias.name);
                self.compile_store_name(store_name)?;
            }
            // Pop the module
            self.emitter().emit(DpbOpcode::PopTop);
        }

        Ok(())
    }

    /// Compile raise statement
    fn compile_raise(&mut self, exc: &Option<Expression>, cause: &Option<Expression>) -> CompileResult<()> {
        match (exc, cause) {
            (None, None) => {
                // Bare raise - re-raise current exception
                self.emitter().emit(DpbOpcode::Reraise);
            }
            (Some(e), None) => {
                // raise exc
                self.compile_expression(e)?;
                self.emitter().emit_arg(DpbOpcode::Raise, 1);
            }
            (Some(e), Some(c)) => {
                // raise exc from cause
                self.compile_expression(e)?;
                self.compile_expression(c)?;
                self.emitter().emit_arg(DpbOpcode::Raise, 2);
            }
            (None, Some(_)) => {
                // Invalid: raise from cause (without exception)
                return Err(CompileError::codegen_error("Cannot use 'from' without exception"));
            }
        }
        Ok(())
    }

    /// Compile assert statement
    fn compile_assert(&mut self, test: &Expression, msg: &Option<Expression>) -> CompileResult<()> {
        let end_label = self.emitter().new_label();

        // Compile test
        self.compile_expression(test)?;
        self.emitter().emit_jump(DpbOpcode::PopJumpIfTrue, end_label);

        // Load AssertionError
        let assert_error_idx = self.emitter().add_name("AssertionError");
        self.emitter().emit_arg(DpbOpcode::LoadGlobal, assert_error_idx);

        // Compile message if present
        if let Some(m) = msg {
            self.compile_expression(m)?;
            self.emitter().emit_arg(DpbOpcode::Call, 1);
        } else {
            self.emitter().emit_arg(DpbOpcode::Call, 0);
        }

        // Raise the assertion error
        self.emitter().emit_arg(DpbOpcode::Raise, 1);

        self.emitter().define_label(end_label);
        Ok(())
    }

    /// Compile delete target
    fn compile_delete(&mut self, target: &Expression) -> CompileResult<()> {
        match target {
            Expression::Name { id, .. } => {
                let scope = self.current_scope();
                if let Some(idx) = scope.get_local_index(id) {
                    self.emitter().emit_arg(DpbOpcode::DeleteFast, idx);
                } else if scope.explicit_globals.contains(id) {
                    let name_idx = self.emitter().add_name(id);
                    self.emitter().emit_arg(DpbOpcode::DeleteGlobal, name_idx);
                } else {
                    let name_idx = self.emitter().add_name(id);
                    self.emitter().emit_arg(DpbOpcode::DeleteGlobal, name_idx);
                }
            }
            Expression::Attribute { value, attr, .. } => {
                self.compile_expression(value)?;
                let name_idx = self.emitter().add_name(attr);
                self.emitter().emit_arg(DpbOpcode::DeleteAttr, name_idx);
            }
            Expression::Subscript { value, slice, .. } => {
                self.compile_expression(value)?;
                self.compile_expression(slice)?;
                self.emitter().emit(DpbOpcode::DeleteSubscr);
            }
            Expression::Tuple { elts, .. } | Expression::List { elts, .. } => {
                for elt in elts {
                    self.compile_delete(elt)?;
                }
            }
            _ => {
                return Err(CompileError::codegen_error("Invalid delete target"));
            }
        }
        Ok(())
    }

    /// Compile match statement
    fn compile_match(&mut self, subject: &Expression, cases: &[dx_py_parser::MatchCase]) -> CompileResult<()> {
        // Compile subject
        self.compile_expression(subject)?;

        let end_label = self.emitter().new_label();
        let mut case_labels: Vec<u16> = Vec::new();

        // Generate labels for each case
        for _ in cases {
            case_labels.push(self.emitter().new_label());
        }

        // Compile each case
        for (i, case) in cases.iter().enumerate() {
            let next_case = if i + 1 < cases.len() {
                case_labels[i + 1]
            } else {
                end_label
            };

            // Duplicate subject for pattern matching
            self.emitter().emit(DpbOpcode::DupTop);

            // Compile pattern
            self.compile_pattern(&case.pattern, next_case)?;

            // Compile guard if present
            if let Some(guard) = &case.guard {
                self.compile_expression(guard)?;
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, next_case);
            }

            // Pop the subject copy
            self.emitter().emit(DpbOpcode::PopTop);

            // Compile case body
            for stmt in &case.body {
                self.compile_statement(stmt)?;
            }

            // Jump to end
            self.emitter().emit_jump(DpbOpcode::Jump, end_label);

            // Define next case label
            if i + 1 < cases.len() {
                self.emitter().define_label(case_labels[i + 1]);
            }
        }

        // Pop subject at end
        self.emitter().define_label(end_label);
        self.emitter().emit(DpbOpcode::PopTop);

        Ok(())
    }

    /// Compile a pattern for match statement
    fn compile_pattern(&mut self, pattern: &dx_py_parser::Pattern, fail_label: u16) -> CompileResult<()> {
        use dx_py_parser::Pattern;

        match pattern {
            Pattern::MatchValue { value, .. } => {
                // Compare subject with value
                self.compile_expression(value)?;
                self.emitter().emit(DpbOpcode::CompareEq);
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, fail_label);
            }

            Pattern::MatchSingleton { value, .. } => {
                // Compare with singleton (None, True, False)
                let const_val = self.ast_constant_to_bytecode(value);
                let idx = self.emitter().add_constant(const_val);
                self.emitter().emit_arg(DpbOpcode::LoadConst, idx);
                self.emitter().emit(DpbOpcode::CompareIs);
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, fail_label);
            }

            Pattern::MatchSequence { patterns, .. } => {
                // Check if subject is a sequence and has correct length
                self.emitter().emit(DpbOpcode::GetLen);
                let len_idx = self.emitter().add_constant(Constant::Int(patterns.len() as i64));
                self.emitter().emit_arg(DpbOpcode::LoadConst, len_idx);
                self.emitter().emit(DpbOpcode::CompareEq);
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, fail_label);

                // Match each element
                for (i, pat) in patterns.iter().enumerate() {
                    self.emitter().emit(DpbOpcode::DupTop);
                    let idx = self.emitter().add_constant(Constant::Int(i as i64));
                    self.emitter().emit_arg(DpbOpcode::LoadConst, idx);
                    self.emitter().emit(DpbOpcode::LoadSubscr);
                    self.compile_pattern(pat, fail_label)?;
                    self.emitter().emit(DpbOpcode::PopTop);
                }
            }

            Pattern::MatchMapping { keys, patterns, rest, .. } => {
                // Match dictionary pattern
                for (key, pat) in keys.iter().zip(patterns.iter()) {
                    self.emitter().emit(DpbOpcode::DupTop);
                    self.compile_expression(key)?;
                    self.emitter().emit(DpbOpcode::LoadSubscr);
                    self.compile_pattern(pat, fail_label)?;
                    self.emitter().emit(DpbOpcode::PopTop);
                }

                // Handle rest binding if present
                if let Some(name) = rest {
                    // TODO: Capture remaining keys
                    let _ = name;
                }
            }

            Pattern::MatchClass { cls, patterns, kwd_attrs, kwd_patterns, .. } => {
                // Check instance type
                self.emitter().emit(DpbOpcode::DupTop);
                self.compile_expression(cls)?;
                self.emitter().emit_arg(DpbOpcode::CheckExcMatch, 0);
                self.emitter().emit_jump(DpbOpcode::PopJumpIfFalse, fail_label);

                // Match positional patterns
                for (i, pat) in patterns.iter().enumerate() {
                    self.emitter().emit(DpbOpcode::DupTop);
                    let idx = self.emitter().add_constant(Constant::Int(i as i64));
                    self.emitter().emit_arg(DpbOpcode::LoadConst, idx);
                    self.emitter().emit(DpbOpcode::LoadSubscr);
                    self.compile_pattern(pat, fail_label)?;
                    self.emitter().emit(DpbOpcode::PopTop);
                }

                // Match keyword patterns
                for (attr, pat) in kwd_attrs.iter().zip(kwd_patterns.iter()) {
                    self.emitter().emit(DpbOpcode::DupTop);
                    let attr_idx = self.emitter().add_name(attr);
                    self.emitter().emit_arg(DpbOpcode::LoadAttr, attr_idx);
                    self.compile_pattern(pat, fail_label)?;
                    self.emitter().emit(DpbOpcode::PopTop);
                }
            }

            Pattern::MatchStar { name, .. } => {
                // Capture remaining elements
                if let Some(n) = name {
                    self.compile_store_name(n)?;
                }
            }

            Pattern::MatchAs { pattern, name, .. } => {
                // Match pattern and bind to name
                if let Some(pat) = pattern {
                    self.compile_pattern(pat, fail_label)?;
                }
                if let Some(n) = name {
                    self.emitter().emit(DpbOpcode::DupTop);
                    self.compile_store_name(n)?;
                }
            }

            Pattern::MatchOr { patterns, .. } => {
                // Try each pattern until one matches
                let success_label = self.emitter().new_label();

                for (i, pat) in patterns.iter().enumerate() {
                    let next_pattern = if i + 1 < patterns.len() {
                        self.emitter().new_label()
                    } else {
                        fail_label
                    };

                    self.emitter().emit(DpbOpcode::DupTop);
                    self.compile_pattern(pat, next_pattern)?;
                    self.emitter().emit_jump(DpbOpcode::Jump, success_label);

                    if i + 1 < patterns.len() {
                        self.emitter().define_label(next_pattern);
                    }
                }

                self.emitter().define_label(success_label);
            }
        }

        Ok(())
    }
}
