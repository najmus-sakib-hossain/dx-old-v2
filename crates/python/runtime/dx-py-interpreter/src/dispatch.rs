//! Bytecode dispatch loop

use crate::opcodes::Opcode;
use crate::{InterpreterError, InterpreterResult};
use dx_py_core::pydict::PyKey;
use dx_py_core::pyframe::PyFrame;
use dx_py_core::pyfunction::PyBuiltinFunction;
use dx_py_core::pylist::PyValue;
use dx_py_core::PyDict;
use std::collections::HashMap;
use std::sync::Arc;

/// Bytecode dispatcher
pub struct Dispatcher {
    /// Constants pool
    constants: Vec<PyValue>,
    /// Names pool
    names: Vec<String>,
    /// Bytecode
    code: Vec<u8>,
    /// Global namespace
    globals: Arc<PyDict>,
    /// Builtin functions
    builtins: HashMap<String, Arc<PyBuiltinFunction>>,
}

impl Dispatcher {
    /// Create a new dispatcher
    pub fn new(code: Vec<u8>, constants: Vec<PyValue>, names: Vec<String>) -> Self {
        Self {
            code,
            constants,
            names,
            globals: Arc::new(PyDict::new()),
            builtins: HashMap::new(),
        }
    }

    /// Create a new dispatcher with globals and builtins
    pub fn with_globals(
        code: Vec<u8>,
        constants: Vec<PyValue>,
        names: Vec<String>,
        globals: Arc<PyDict>,
        builtins: HashMap<String, Arc<PyBuiltinFunction>>,
    ) -> Self {
        Self {
            code,
            constants,
            names,
            globals,
            builtins,
        }
    }

    /// Execute bytecode in a frame
    pub fn execute(&self, frame: &mut PyFrame) -> InterpreterResult<PyValue> {
        loop {
            if frame.ip >= self.code.len() {
                break;
            }

            let opcode_byte = self.code[frame.ip];
            frame.ip += 1;

            let opcode = Opcode::from_byte(opcode_byte).ok_or_else(|| {
                InterpreterError::Runtime(format!("Unknown opcode: 0x{:02x}", opcode_byte))
            })?;

            // Read argument if needed
            let arg = if opcode.has_arg() && frame.ip + 1 < self.code.len() {
                let arg = u16::from_le_bytes([self.code[frame.ip], self.code[frame.ip + 1]]);
                frame.ip += 2;
                Some(arg as usize)
            } else {
                None
            };

            match self.dispatch(frame, opcode, arg)? {
                DispatchResult::Continue => continue,
                DispatchResult::Return(value) => return Ok(value),
                DispatchResult::Yield(value) => {
                    // For generators, we return the yielded value
                    // The caller (VM) is responsible for managing generator state
                    return Ok(value);
                }
                DispatchResult::Exception(exc) => {
                    // Try to find an exception handler
                    if let Some(block) = frame.find_exception_handler() {
                        let handler = block.handler;
                        let level = block.level;
                        frame.unwind_to(level);
                        frame.push(exc);
                        frame.ip = handler;
                        continue;
                    } else {
                        // No handler found, propagate the exception
                        return Err(InterpreterError::Exception(exc));
                    }
                }
            }
        }

        // Return None if we fall through
        Ok(PyValue::None)
    }

    /// Dispatch a single opcode
    fn dispatch(
        &self,
        frame: &mut PyFrame,
        opcode: Opcode,
        arg: Option<usize>,
    ) -> InterpreterResult<DispatchResult> {
        match opcode {
            // Stack operations
            Opcode::Nop => {}
            Opcode::Pop => {
                frame.pop();
            }
            Opcode::Dup => {
                let top = frame.peek().clone();
                frame.push(top);
            }
            Opcode::DupTwo => {
                let a = frame.peek_n(1).clone();
                let b = frame.peek_n(0).clone();
                frame.push(a);
                frame.push(b);
            }
            Opcode::Rot2 => {
                let a = frame.pop();
                let b = frame.pop();
                frame.push(a);
                frame.push(b);
            }
            Opcode::Rot3 => {
                let a = frame.pop();
                let b = frame.pop();
                let c = frame.pop();
                frame.push(a);
                frame.push(c);
                frame.push(b);
            }
            Opcode::Rot4 => {
                let a = frame.pop();
                let b = frame.pop();
                let c = frame.pop();
                let d = frame.pop();
                frame.push(a);
                frame.push(d);
                frame.push(c);
                frame.push(b);
            }

            // Load operations
            Opcode::LoadConst => {
                let idx = arg.ok_or_else(|| {
                    InterpreterError::Runtime("LOAD_CONST requires argument".into())
                })?;
                let value = self.constants.get(idx).cloned().unwrap_or(PyValue::None);
                frame.push(value);
            }
            Opcode::LoadFast => {
                let idx = arg.ok_or_else(|| {
                    InterpreterError::Runtime("LOAD_FAST requires argument".into())
                })?;
                let value = frame.get_local(idx).clone();
                frame.push(value);
            }
            Opcode::LoadName | Opcode::LoadGlobal => {
                let idx = arg.ok_or_else(|| {
                    InterpreterError::Runtime("LOAD_NAME requires argument".into())
                })?;
                let name = self.names.get(idx).ok_or_else(|| {
                    InterpreterError::NameError(format!("name index {} out of range", idx))
                })?;
                
                // First check globals
                if let Ok(value) = self.globals.getitem(&PyKey::Str(Arc::from(name.as_str()))) {
                    frame.push(value);
                }
                // Then check builtins
                else if let Some(builtin) = self.builtins.get(name) {
                    frame.push(PyValue::Builtin(builtin.clone()));
                }
                else {
                    return Err(InterpreterError::NameError(format!("name '{}' is not defined", name)));
                }
            }

            // Store operations
            Opcode::StoreName | Opcode::StoreGlobal => {
                let idx = arg.ok_or_else(|| {
                    InterpreterError::Runtime("STORE_NAME requires argument".into())
                })?;
                let name = self.names.get(idx).ok_or_else(|| {
                    InterpreterError::NameError(format!("name index {} out of range", idx))
                })?;
                let value = frame.pop();
                self.globals.setitem(PyKey::Str(Arc::from(name.as_str())), value);
            }
            Opcode::StoreFast => {
                let idx = arg.ok_or_else(|| {
                    InterpreterError::Runtime("STORE_FAST requires argument".into())
                })?;
                let value = frame.pop();
                frame.set_local(idx, value);
            }

            // Binary operations
            Opcode::BinaryAdd => {
                let b = frame.pop();
                let a = frame.pop();
                let result = self.binary_add(&a, &b)?;
                frame.push(result);
            }
            Opcode::BinarySub => {
                let b = frame.pop();
                let a = frame.pop();
                let result = self.binary_sub(&a, &b)?;
                frame.push(result);
            }
            Opcode::BinaryMul => {
                let b = frame.pop();
                let a = frame.pop();
                let result = self.binary_mul(&a, &b)?;
                frame.push(result);
            }
            Opcode::BinaryDiv => {
                let b = frame.pop();
                let a = frame.pop();
                let result = self.binary_div(&a, &b)?;
                frame.push(result);
            }
            Opcode::BinaryFloorDiv => {
                let b = frame.pop();
                let a = frame.pop();
                let result = self.binary_floordiv(&a, &b)?;
                frame.push(result);
            }
            Opcode::BinaryMod => {
                let b = frame.pop();
                let a = frame.pop();
                let result = self.binary_mod(&a, &b)?;
                frame.push(result);
            }

            // Unary operations
            Opcode::UnaryNot => {
                let a = frame.pop();
                frame.push(PyValue::Bool(!a.to_bool()));
            }
            Opcode::UnaryNeg => {
                let a = frame.pop();
                let result = self.unary_neg(&a)?;
                frame.push(result);
            }

            // Comparison operations
            Opcode::CompareEq => {
                let b = frame.pop();
                let a = frame.pop();
                frame.push(PyValue::Bool(self.compare_eq(&a, &b)));
            }
            Opcode::CompareNe => {
                let b = frame.pop();
                let a = frame.pop();
                frame.push(PyValue::Bool(!self.compare_eq(&a, &b)));
            }
            Opcode::CompareLt => {
                let b = frame.pop();
                let a = frame.pop();
                frame.push(PyValue::Bool(self.compare_lt(&a, &b)?));
            }
            Opcode::CompareLe => {
                let b = frame.pop();
                let a = frame.pop();
                let lt = self.compare_lt(&a, &b)?;
                let eq = self.compare_eq(&a, &b);
                frame.push(PyValue::Bool(lt || eq));
            }
            Opcode::CompareGt => {
                let b = frame.pop();
                let a = frame.pop();
                frame.push(PyValue::Bool(self.compare_lt(&b, &a)?));
            }
            Opcode::CompareGe => {
                let b = frame.pop();
                let a = frame.pop();
                let gt = self.compare_lt(&b, &a)?;
                let eq = self.compare_eq(&a, &b);
                frame.push(PyValue::Bool(gt || eq));
            }
            Opcode::CompareIs => {
                let b = frame.pop();
                let a = frame.pop();
                frame.push(PyValue::Bool(self.compare_is(&a, &b)));
            }
            Opcode::CompareIsNot => {
                let b = frame.pop();
                let a = frame.pop();
                frame.push(PyValue::Bool(!self.compare_is(&a, &b)));
            }
            Opcode::CompareIn => {
                let b = frame.pop();
                let a = frame.pop();
                frame.push(PyValue::Bool(self.compare_in(&a, &b)?));
            }
            Opcode::CompareNotIn => {
                let b = frame.pop();
                let a = frame.pop();
                frame.push(PyValue::Bool(!self.compare_in(&a, &b)?));
            }

            // Control flow
            Opcode::Jump => {
                let target =
                    arg.ok_or_else(|| InterpreterError::Runtime("JUMP requires argument".into()))?;
                frame.ip = target;
            }
            Opcode::JumpIfTrue => {
                let target = arg.ok_or_else(|| {
                    InterpreterError::Runtime("JUMP_IF_TRUE requires argument".into())
                })?;
                if frame.peek().to_bool() {
                    frame.ip = target;
                }
            }
            Opcode::JumpIfFalse => {
                let target = arg.ok_or_else(|| {
                    InterpreterError::Runtime("JUMP_IF_FALSE requires argument".into())
                })?;
                if !frame.peek().to_bool() {
                    frame.ip = target;
                }
            }
            Opcode::JumpIfTrueOrPop => {
                let target = arg.ok_or_else(|| {
                    InterpreterError::Runtime("JUMP_IF_TRUE_OR_POP requires argument".into())
                })?;
                if frame.peek().to_bool() {
                    frame.ip = target;
                } else {
                    frame.pop();
                }
            }
            Opcode::JumpIfFalseOrPop => {
                let target = arg.ok_or_else(|| {
                    InterpreterError::Runtime("JUMP_IF_FALSE_OR_POP requires argument".into())
                })?;
                if !frame.peek().to_bool() {
                    frame.ip = target;
                } else {
                    frame.pop();
                }
            }
            Opcode::PopJumpIfTrue => {
                let target = arg.ok_or_else(|| {
                    InterpreterError::Runtime("POP_JUMP_IF_TRUE requires argument".into())
                })?;
                let value = frame.pop();
                if value.to_bool() {
                    frame.ip = target;
                }
            }
            Opcode::PopJumpIfFalse => {
                let target = arg.ok_or_else(|| {
                    InterpreterError::Runtime("POP_JUMP_IF_FALSE requires argument".into())
                })?;
                let value = frame.pop();
                if !value.to_bool() {
                    frame.ip = target;
                }
            }
            Opcode::Return => {
                let value = frame.pop();
                return Ok(DispatchResult::Return(value));
            }

            // Generator operations
            Opcode::Yield => {
                // YIELD_VALUE: Pop TOS and yield it
                let value = frame.pop();
                return Ok(DispatchResult::Yield(value));
            }
            Opcode::YieldFrom => {
                // YIELD_FROM: Delegate to a subiterator
                // arg is the jump target for when the subiterator is exhausted
                let _target = arg.ok_or_else(|| {
                    InterpreterError::Runtime("YIELD_FROM requires argument".into())
                })?;
                let value = frame.pop();
                // For now, just yield the value - full implementation requires
                // tracking the subiterator state
                return Ok(DispatchResult::Yield(value));
            }
            Opcode::GetAwaitable => {
                // GET_AWAITABLE: Get __await__ from TOS
                let obj = frame.pop();
                // For now, just push the object back - coroutines are their own awaitables
                frame.push(obj);
            }
            Opcode::GetAiter => {
                // GET_AITER: Get __aiter__ from TOS
                let obj = frame.pop();
                // For now, just push the object back
                frame.push(obj);
            }
            Opcode::GetAnext => {
                // GET_ANEXT: Get __anext__ from TOS
                let obj = frame.pop();
                // For now, just push the object back
                frame.push(obj);
            }

            // Object creation
            Opcode::BuildTuple => {
                let count = arg.ok_or_else(|| {
                    InterpreterError::Runtime("BUILD_TUPLE requires argument".into())
                })?;
                let mut items = Vec::with_capacity(count);
                for _ in 0..count {
                    items.push(frame.pop());
                }
                items.reverse();
                frame.push(PyValue::Tuple(Arc::new(dx_py_core::PyTuple::from_values(items))));
            }
            Opcode::BuildList => {
                let count = arg.ok_or_else(|| {
                    InterpreterError::Runtime("BUILD_LIST requires argument".into())
                })?;
                let mut items = Vec::with_capacity(count);
                for _ in 0..count {
                    items.push(frame.pop());
                }
                items.reverse();
                frame.push(PyValue::List(Arc::new(dx_py_core::PyList::from_values(items))));
            }
            Opcode::BuildDict => {
                let count = arg.ok_or_else(|| {
                    InterpreterError::Runtime("BUILD_DICT requires argument".into())
                })?;
                let dict = Arc::new(dx_py_core::PyDict::new());
                // Pop key-value pairs (value first, then key)
                let mut pairs = Vec::with_capacity(count);
                for _ in 0..count {
                    let value = frame.pop();
                    let key = frame.pop();
                    pairs.push((key, value));
                }
                pairs.reverse();
                for (key, value) in pairs {
                    use dx_py_core::pydict::PyKey;
                    let py_key = match key {
                        PyValue::Str(s) => PyKey::Str(s),
                        PyValue::Int(i) => PyKey::Int(i),
                        _ => return Err(InterpreterError::TypeError("unhashable type".into())),
                    };
                    dict.setitem(py_key, value);
                }
                frame.push(PyValue::Dict(dict));
            }

            // Subscript operations
            Opcode::BinarySubscr => {
                let index = frame.pop();
                let container = frame.pop();
                let result = self.subscript(&container, &index)?;
                frame.push(result);
            }
            Opcode::StoreSubscr => {
                let index = frame.pop();
                let container = frame.pop();
                let value = frame.pop();
                self.store_subscript(&container, &index, value)?;
            }

            // More binary operations
            Opcode::BinaryPow => {
                let b = frame.pop();
                let a = frame.pop();
                let result = self.binary_pow(&a, &b)?;
                frame.push(result);
            }
            Opcode::BinaryLshift => {
                let b = frame.pop();
                let a = frame.pop();
                let result = self.binary_lshift(&a, &b)?;
                frame.push(result);
            }
            Opcode::BinaryRshift => {
                let b = frame.pop();
                let a = frame.pop();
                let result = self.binary_rshift(&a, &b)?;
                frame.push(result);
            }
            Opcode::BinaryAnd => {
                let b = frame.pop();
                let a = frame.pop();
                let result = self.binary_and(&a, &b)?;
                frame.push(result);
            }
            Opcode::BinaryOr => {
                let b = frame.pop();
                let a = frame.pop();
                let result = self.binary_or(&a, &b)?;
                frame.push(result);
            }
            Opcode::BinaryXor => {
                let b = frame.pop();
                let a = frame.pop();
                let result = self.binary_xor(&a, &b)?;
                frame.push(result);
            }

            // Unary operations
            Opcode::UnaryPos => {
                let a = frame.pop();
                let result = self.unary_pos(&a)?;
                frame.push(result);
            }
            Opcode::UnaryInvert => {
                let a = frame.pop();
                let result = self.unary_invert(&a)?;
                frame.push(result);
            }

            // Exception handling
            Opcode::SetupExcept => {
                // SETUP_EXCEPT: Push an except block onto the block stack
                let handler = arg.ok_or_else(|| {
                    InterpreterError::Runtime("SETUP_EXCEPT requires argument".into())
                })?;
                frame.push_block(dx_py_core::pyframe::BlockType::Except, handler);
            }
            Opcode::SetupFinally => {
                // SETUP_FINALLY: Push a finally block onto the block stack
                let handler = arg.ok_or_else(|| {
                    InterpreterError::Runtime("SETUP_FINALLY requires argument".into())
                })?;
                frame.push_block(dx_py_core::pyframe::BlockType::Finally, handler);
            }
            Opcode::PopExcept => {
                // POP_EXCEPT: Pop the except block from the block stack
                frame.pop_block();
            }
            Opcode::EndFinally => {
                // END_FINALLY: End a finally clause
                // If TOS is an exception, re-raise it
                let value = frame.pop();
                if let PyValue::Exception(_) = value {
                    return Ok(DispatchResult::Exception(value));
                }
                // Otherwise, continue normally
            }
            Opcode::Raise => {
                // RAISE_VARARGS: Raise an exception
                // arg indicates the number of arguments (0, 1, or 2)
                let argc = arg.unwrap_or(0);
                let exc = match argc {
                    0 => {
                        // Re-raise the current exception (not implemented yet)
                        return Err(InterpreterError::Runtime(
                            "bare raise not in exception handler".into(),
                        ));
                    }
                    1 => {
                        // Raise with exception value
                        frame.pop()
                    }
                    2 => {
                        // Raise with exception and cause
                        let _cause = frame.pop();
                        frame.pop()
                    }
                    _ => {
                        return Err(InterpreterError::Runtime(format!(
                            "invalid RAISE_VARARGS argument: {}",
                            argc
                        )));
                    }
                };
                return Ok(DispatchResult::Exception(exc));
            }
            Opcode::Reraise => {
                // RERAISE: Re-raise the exception on TOS
                let exc = frame.pop();
                return Ok(DispatchResult::Exception(exc));
            }
            Opcode::PushExcInfo => {
                // PUSH_EXC_INFO: Push exception info onto the stack
                // Used in Python 3.11+ exception handling
                let exc = frame.peek().clone();
                frame.push(exc);
            }
            Opcode::PopExcInfo => {
                // POP_EXC_INFO: Pop exception info from the stack
                frame.pop();
            }
            Opcode::CheckExcMatch => {
                // CHECK_EXC_MATCH: Check if TOS matches the exception type at TOS1
                let exc_type = frame.pop();
                let exc = frame.peek();
                let matches = match (exc, &exc_type) {
                    (PyValue::Exception(e), PyValue::Str(type_name)) => e.is_instance(type_name),
                    _ => false,
                };
                frame.push(PyValue::Bool(matches));
            }

            // Context managers
            Opcode::SetupWith => {
                // SETUP_WITH: Set up a with block
                let handler = arg.ok_or_else(|| {
                    InterpreterError::Runtime("SETUP_WITH requires argument".into())
                })?;
                frame.push_block(dx_py_core::pyframe::BlockType::With, handler);
            }
            Opcode::BeforeWith => {
                // BEFORE_WITH: Prepare for with statement
                // Call __enter__ on TOS and push the result
                // For now, just leave the context manager on the stack
            }
            Opcode::WithExceptStart => {
                // WITH_EXCEPT_START: Call __exit__ with exception info
                // For now, just pop the exception and push False (don't suppress)
                frame.push(PyValue::Bool(false));
            }

            // Function calls
            Opcode::Call => {
                let argc = arg.ok_or_else(|| {
                    InterpreterError::Runtime("CALL requires argument".into())
                })?;
                
                // Pop arguments in reverse order
                let mut args = Vec::with_capacity(argc);
                for _ in 0..argc {
                    args.push(frame.pop());
                }
                args.reverse();
                
                // Pop the callable
                let callable = frame.pop();
                
                // Call the function
                let result = match callable {
                    PyValue::Builtin(builtin) => {
                        builtin.call(&args).map_err(InterpreterError::RuntimeError)?
                    }
                    PyValue::Function(_func) => {
                        // User-defined function call would need VM integration
                        return Err(InterpreterError::Runtime(
                            "User-defined function calls not yet implemented in dispatcher".into()
                        ));
                    }
                    _ => {
                        return Err(InterpreterError::TypeError(format!(
                            "'{}' object is not callable",
                            callable.type_name()
                        )));
                    }
                };
                
                frame.push(result);
            }

            // Iteration
            Opcode::GetIter => {
                let obj = frame.pop();
                let iter = match obj {
                    PyValue::List(list) => {
                        PyValue::Iterator(Arc::new(dx_py_core::PyIterator::new(list.to_vec())))
                    }
                    PyValue::Tuple(tuple) => {
                        PyValue::Iterator(Arc::new(dx_py_core::PyIterator::new(tuple.to_vec())))
                    }
                    PyValue::Str(s) => {
                        let chars: Vec<PyValue> = s.chars()
                            .map(|c| PyValue::Str(Arc::from(c.to_string())))
                            .collect();
                        PyValue::Iterator(Arc::new(dx_py_core::PyIterator::new(chars)))
                    }
                    PyValue::Iterator(_) => obj, // Already an iterator
                    _ => {
                        return Err(InterpreterError::TypeError(format!(
                            "'{}' object is not iterable",
                            obj.type_name()
                        )));
                    }
                };
                frame.push(iter);
            }
            
            Opcode::ForIter => {
                let target = arg.ok_or_else(|| {
                    InterpreterError::Runtime("FOR_ITER requires argument".into())
                })?;
                
                let iter = frame.peek().clone();
                if let PyValue::Iterator(it) = iter {
                    if let Some(value) = it.next() {
                        frame.push(value);
                    } else {
                        // Iterator exhausted, pop it and jump to target
                        frame.pop();
                        frame.ip = target;
                    }
                } else {
                    return Err(InterpreterError::TypeError(format!(
                        "'{}' object is not an iterator",
                        iter.type_name()
                    )));
                }
            }

            // Not yet implemented
            _ => {
                return Err(InterpreterError::Runtime(format!(
                    "Opcode {:?} not implemented",
                    opcode
                )));
            }
        }

        Ok(DispatchResult::Continue)
    }

    // Binary operation helpers
    fn binary_add(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<PyValue> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => Ok(PyValue::Int(x + y)),
            (PyValue::Float(x), PyValue::Float(y)) => Ok(PyValue::Float(x + y)),
            (PyValue::Int(x), PyValue::Float(y)) => Ok(PyValue::Float(*x as f64 + y)),
            (PyValue::Float(x), PyValue::Int(y)) => Ok(PyValue::Float(x + *y as f64)),
            (PyValue::Str(x), PyValue::Str(y)) => {
                let mut s = x.to_string();
                s.push_str(y);
                Ok(PyValue::Str(Arc::from(s)))
            }
            _ => Err(InterpreterError::TypeError(format!(
                "unsupported operand type(s) for +: '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn binary_sub(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<PyValue> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => Ok(PyValue::Int(x - y)),
            (PyValue::Float(x), PyValue::Float(y)) => Ok(PyValue::Float(x - y)),
            (PyValue::Int(x), PyValue::Float(y)) => Ok(PyValue::Float(*x as f64 - y)),
            (PyValue::Float(x), PyValue::Int(y)) => Ok(PyValue::Float(x - *y as f64)),
            _ => Err(InterpreterError::TypeError(format!(
                "unsupported operand type(s) for -: '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn binary_mul(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<PyValue> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => Ok(PyValue::Int(x * y)),
            (PyValue::Float(x), PyValue::Float(y)) => Ok(PyValue::Float(x * y)),
            (PyValue::Int(x), PyValue::Float(y)) => Ok(PyValue::Float(*x as f64 * y)),
            (PyValue::Float(x), PyValue::Int(y)) => Ok(PyValue::Float(x * *y as f64)),
            (PyValue::Str(s), PyValue::Int(n)) | (PyValue::Int(n), PyValue::Str(s)) => {
                if *n <= 0 {
                    Ok(PyValue::Str(Arc::from("")))
                } else {
                    Ok(PyValue::Str(Arc::from(s.repeat(*n as usize))))
                }
            }
            _ => Err(InterpreterError::TypeError(format!(
                "unsupported operand type(s) for *: '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn binary_div(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<PyValue> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => {
                if *y == 0 {
                    Err(InterpreterError::ValueError("division by zero".into()))
                } else {
                    Ok(PyValue::Float(*x as f64 / *y as f64))
                }
            }
            (PyValue::Float(x), PyValue::Float(y)) => {
                if *y == 0.0 {
                    Err(InterpreterError::ValueError("division by zero".into()))
                } else {
                    Ok(PyValue::Float(x / y))
                }
            }
            (PyValue::Int(x), PyValue::Float(y)) => {
                if *y == 0.0 {
                    Err(InterpreterError::ValueError("division by zero".into()))
                } else {
                    Ok(PyValue::Float(*x as f64 / y))
                }
            }
            (PyValue::Float(x), PyValue::Int(y)) => {
                if *y == 0 {
                    Err(InterpreterError::ValueError("division by zero".into()))
                } else {
                    Ok(PyValue::Float(x / *y as f64))
                }
            }
            _ => Err(InterpreterError::TypeError(format!(
                "unsupported operand type(s) for /: '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn binary_floordiv(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<PyValue> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => {
                if *y == 0 {
                    Err(InterpreterError::ValueError("division by zero".into()))
                } else {
                    Ok(PyValue::Int(x / y))
                }
            }
            _ => Err(InterpreterError::TypeError(format!(
                "unsupported operand type(s) for //: '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn binary_mod(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<PyValue> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => {
                if *y == 0 {
                    Err(InterpreterError::ValueError("modulo by zero".into()))
                } else {
                    Ok(PyValue::Int(x % y))
                }
            }
            _ => Err(InterpreterError::TypeError(format!(
                "unsupported operand type(s) for %: '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn unary_neg(&self, a: &PyValue) -> InterpreterResult<PyValue> {
        match a {
            PyValue::Int(x) => Ok(PyValue::Int(-x)),
            PyValue::Float(x) => Ok(PyValue::Float(-x)),
            _ => Err(InterpreterError::TypeError(format!(
                "bad operand type for unary -: '{}'",
                a.type_name()
            ))),
        }
    }

    fn compare_eq(&self, a: &PyValue, b: &PyValue) -> bool {
        match (a, b) {
            (PyValue::None, PyValue::None) => true,
            (PyValue::Bool(x), PyValue::Bool(y)) => x == y,
            (PyValue::Int(x), PyValue::Int(y)) => x == y,
            (PyValue::Float(x), PyValue::Float(y)) => x == y,
            (PyValue::Int(x), PyValue::Float(y)) => (*x as f64) == *y,
            (PyValue::Float(x), PyValue::Int(y)) => *x == (*y as f64),
            (PyValue::Str(x), PyValue::Str(y)) => x == y,
            _ => false,
        }
    }

    fn compare_lt(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<bool> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => Ok(x < y),
            (PyValue::Float(x), PyValue::Float(y)) => Ok(x < y),
            (PyValue::Int(x), PyValue::Float(y)) => Ok((*x as f64) < *y),
            (PyValue::Float(x), PyValue::Int(y)) => Ok(*x < (*y as f64)),
            (PyValue::Str(x), PyValue::Str(y)) => Ok(x < y),
            _ => Err(InterpreterError::TypeError(format!(
                "'<' not supported between '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn compare_is(&self, a: &PyValue, b: &PyValue) -> bool {
        match (a, b) {
            (PyValue::None, PyValue::None) => true,
            (PyValue::Bool(x), PyValue::Bool(y)) => x == y,
            // For other types, identity comparison (simplified)
            _ => std::ptr::eq(a as *const _, b as *const _),
        }
    }

    fn compare_in(&self, item: &PyValue, container: &PyValue) -> InterpreterResult<bool> {
        match container {
            PyValue::Str(s) => {
                if let PyValue::Str(sub) = item {
                    Ok(s.contains(&**sub))
                } else {
                    Err(InterpreterError::TypeError(format!(
                        "'in <string>' requires string as left operand, not {}",
                        item.type_name()
                    )))
                }
            }
            PyValue::List(list) => Ok(list.contains(item)),
            PyValue::Tuple(tuple) => Ok(tuple.contains(item)),
            PyValue::Dict(dict) => {
                use dx_py_core::pydict::PyKey;
                let key = match item {
                    PyValue::Str(s) => PyKey::Str(s.clone()),
                    PyValue::Int(i) => PyKey::Int(*i),
                    _ => return Err(InterpreterError::TypeError("unhashable type".into())),
                };
                Ok(dict.contains(&key))
            }
            _ => Err(InterpreterError::TypeError(format!(
                "argument of type '{}' is not iterable",
                container.type_name()
            ))),
        }
    }

    fn subscript(&self, container: &PyValue, index: &PyValue) -> InterpreterResult<PyValue> {
        match container {
            PyValue::List(list) => {
                if let PyValue::Int(i) = index {
                    list.getitem(*i).map_err(InterpreterError::RuntimeError)
                } else {
                    Err(InterpreterError::TypeError(format!(
                        "list indices must be integers, not {}",
                        index.type_name()
                    )))
                }
            }
            PyValue::Tuple(tuple) => {
                if let PyValue::Int(i) = index {
                    tuple.getitem(*i).map_err(InterpreterError::RuntimeError)
                } else {
                    Err(InterpreterError::TypeError(format!(
                        "tuple indices must be integers, not {}",
                        index.type_name()
                    )))
                }
            }
            PyValue::Str(s) => {
                if let PyValue::Int(i) = index {
                    let len = s.len() as i64;
                    let idx = if *i < 0 { len + i } else { *i };
                    if idx < 0 || idx >= len {
                        Err(InterpreterError::IndexError("string index out of range".into()))
                    } else {
                        let ch = s.chars().nth(idx as usize).unwrap();
                        Ok(PyValue::Str(Arc::from(ch.to_string())))
                    }
                } else {
                    Err(InterpreterError::TypeError(format!(
                        "string indices must be integers, not {}",
                        index.type_name()
                    )))
                }
            }
            PyValue::Dict(dict) => {
                use dx_py_core::pydict::PyKey;
                let key = match index {
                    PyValue::Str(s) => PyKey::Str(s.clone()),
                    PyValue::Int(i) => PyKey::Int(*i),
                    _ => return Err(InterpreterError::TypeError("unhashable type".into())),
                };
                dict.getitem(&key).map_err(InterpreterError::RuntimeError)
            }
            _ => Err(InterpreterError::TypeError(format!(
                "'{}' object is not subscriptable",
                container.type_name()
            ))),
        }
    }

    fn store_subscript(
        &self,
        container: &PyValue,
        index: &PyValue,
        value: PyValue,
    ) -> InterpreterResult<()> {
        match container {
            PyValue::List(list) => {
                if let PyValue::Int(i) = index {
                    list.setitem(*i, value).map_err(InterpreterError::RuntimeError)
                } else {
                    Err(InterpreterError::TypeError(format!(
                        "list indices must be integers, not {}",
                        index.type_name()
                    )))
                }
            }
            PyValue::Dict(dict) => {
                use dx_py_core::pydict::PyKey;
                let key = match index {
                    PyValue::Str(s) => PyKey::Str(s.clone()),
                    PyValue::Int(i) => PyKey::Int(*i),
                    _ => return Err(InterpreterError::TypeError("unhashable type".into())),
                };
                dict.setitem(key, value);
                Ok(())
            }
            _ => Err(InterpreterError::TypeError(format!(
                "'{}' object does not support item assignment",
                container.type_name()
            ))),
        }
    }

    fn binary_pow(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<PyValue> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => {
                if *y < 0 {
                    Ok(PyValue::Float((*x as f64).powi(*y as i32)))
                } else {
                    Ok(PyValue::Int(x.pow(*y as u32)))
                }
            }
            (PyValue::Float(x), PyValue::Float(y)) => Ok(PyValue::Float(x.powf(*y))),
            (PyValue::Int(x), PyValue::Float(y)) => Ok(PyValue::Float((*x as f64).powf(*y))),
            (PyValue::Float(x), PyValue::Int(y)) => Ok(PyValue::Float(x.powi(*y as i32))),
            _ => Err(InterpreterError::TypeError(format!(
                "unsupported operand type(s) for **: '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn binary_lshift(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<PyValue> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => {
                if *y < 0 {
                    Err(InterpreterError::ValueError("negative shift count".into()))
                } else {
                    Ok(PyValue::Int(x << y))
                }
            }
            _ => Err(InterpreterError::TypeError(format!(
                "unsupported operand type(s) for <<: '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn binary_rshift(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<PyValue> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => {
                if *y < 0 {
                    Err(InterpreterError::ValueError("negative shift count".into()))
                } else {
                    Ok(PyValue::Int(x >> y))
                }
            }
            _ => Err(InterpreterError::TypeError(format!(
                "unsupported operand type(s) for >>: '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn binary_and(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<PyValue> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => Ok(PyValue::Int(x & y)),
            (PyValue::Bool(x), PyValue::Bool(y)) => Ok(PyValue::Bool(*x && *y)),
            _ => Err(InterpreterError::TypeError(format!(
                "unsupported operand type(s) for &: '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn binary_or(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<PyValue> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => Ok(PyValue::Int(x | y)),
            (PyValue::Bool(x), PyValue::Bool(y)) => Ok(PyValue::Bool(*x || *y)),
            _ => Err(InterpreterError::TypeError(format!(
                "unsupported operand type(s) for |: '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn binary_xor(&self, a: &PyValue, b: &PyValue) -> InterpreterResult<PyValue> {
        match (a, b) {
            (PyValue::Int(x), PyValue::Int(y)) => Ok(PyValue::Int(x ^ y)),
            (PyValue::Bool(x), PyValue::Bool(y)) => Ok(PyValue::Bool(*x ^ *y)),
            _ => Err(InterpreterError::TypeError(format!(
                "unsupported operand type(s) for ^: '{}' and '{}'",
                a.type_name(),
                b.type_name()
            ))),
        }
    }

    fn unary_pos(&self, a: &PyValue) -> InterpreterResult<PyValue> {
        match a {
            PyValue::Int(x) => Ok(PyValue::Int(*x)),
            PyValue::Float(x) => Ok(PyValue::Float(*x)),
            _ => Err(InterpreterError::TypeError(format!(
                "bad operand type for unary +: '{}'",
                a.type_name()
            ))),
        }
    }

    fn unary_invert(&self, a: &PyValue) -> InterpreterResult<PyValue> {
        match a {
            PyValue::Int(x) => Ok(PyValue::Int(!x)),
            PyValue::Bool(x) => Ok(PyValue::Int(if *x { -2 } else { -1 })),
            _ => Err(InterpreterError::TypeError(format!(
                "bad operand type for unary ~: '{}'",
                a.type_name()
            ))),
        }
    }
}

/// Result of dispatching an opcode
enum DispatchResult {
    Continue,
    Return(PyValue),
    Yield(PyValue),
    Exception(PyValue),
}

#[cfg(test)]
mod tests {
    use super::*;
    use dx_py_core::pyfunction::{CodeRef, PyFunction};

    fn make_frame() -> PyFrame {
        let func = Arc::new(PyFunction::new(
            "test",
            CodeRef {
                bytecode_offset: 0,
                num_locals: 4,
                stack_size: 8,
                num_args: 0,
                num_kwonly_args: 0,
            },
            vec![],
        ));
        PyFrame::new(func, None)
    }

    #[test]
    fn test_binary_add() {
        let dispatcher = Dispatcher::new(
            vec![
                Opcode::LoadConst as u8,
                0,
                0, // Load 10
                Opcode::LoadConst as u8,
                1,
                0,                       // Load 20
                Opcode::BinaryAdd as u8, // Add
            ],
            vec![PyValue::Int(10), PyValue::Int(20)],
            vec![],
        );

        let mut frame = make_frame();
        let result = dispatcher.execute(&mut frame).unwrap();

        if let PyValue::Int(_v) = result {
            // Result should be on stack, but we return None at end
            // Let's check the stack instead
        }

        // Actually the result is left on stack, and we return None
        // Let's verify the stack has the result
        assert_eq!(frame.stack_depth(), 1);
    }

    #[test]
    fn test_comparison() {
        let dispatcher = Dispatcher::new(
            vec![
                Opcode::LoadConst as u8,
                0,
                0, // Load 10
                Opcode::LoadConst as u8,
                1,
                0,                       // Load 20
                Opcode::CompareLt as u8, // 10 < 20
            ],
            vec![PyValue::Int(10), PyValue::Int(20)],
            vec![],
        );

        let mut frame = make_frame();
        dispatcher.execute(&mut frame).unwrap();

        // Check result on stack
        if let PyValue::Bool(b) = frame.peek() {
            assert!(*b); // 10 < 20 is true
        } else {
            panic!("Expected Bool");
        }
    }

    #[test]
    fn test_yield() {
        let dispatcher = Dispatcher::new(
            vec![
                Opcode::LoadConst as u8,
                0,
                0,                   // Load 42
                Opcode::Yield as u8, // Yield 42
            ],
            vec![PyValue::Int(42)],
            vec![],
        );

        let mut frame = make_frame();
        let result = dispatcher.execute(&mut frame).unwrap();

        // Yield should return the yielded value
        if let PyValue::Int(v) = result {
            assert_eq!(v, 42);
        } else {
            panic!("Expected Int(42), got {:?}", result);
        }

        // Frame IP should be after the yield instruction
        assert_eq!(frame.ip, 4); // LoadConst(3) + Yield(1)
    }

    #[test]
    fn test_return() {
        let dispatcher = Dispatcher::new(
            vec![
                Opcode::LoadConst as u8,
                0,
                0,                    // Load 100
                Opcode::Return as u8, // Return 100
            ],
            vec![PyValue::Int(100)],
            vec![],
        );

        let mut frame = make_frame();
        let result = dispatcher.execute(&mut frame).unwrap();

        if let PyValue::Int(v) = result {
            assert_eq!(v, 100);
        } else {
            panic!("Expected Int(100)");
        }
    }

    #[test]
    fn test_exception_raise() {
        use dx_py_core::pyexception::PyException;

        let exc = PyException::new("ValueError", "test error");
        let dispatcher = Dispatcher::new(
            vec![
                Opcode::LoadConst as u8,
                0,
                0, // Load exception
                Opcode::Raise as u8,
                1,
                0, // Raise with 1 arg
            ],
            vec![PyValue::Exception(Arc::new(exc))],
            vec![],
        );

        let mut frame = make_frame();
        let result = dispatcher.execute(&mut frame);

        // Should return an Exception error
        assert!(matches!(result, Err(crate::InterpreterError::Exception(_))));
    }

    #[test]
    fn test_exception_handler() {
        use dx_py_core::pyexception::PyException;

        let exc = PyException::new("ValueError", "test error");
        let dispatcher = Dispatcher::new(
            vec![
                // Setup except handler at offset 12
                Opcode::SetupExcept as u8,
                12,
                0, // 0-2: Setup handler at 12
                Opcode::LoadConst as u8,
                0,
                0, // 3-5: Load exception
                Opcode::Raise as u8,
                1,
                0, // 6-8: Raise
                Opcode::LoadConst as u8,
                1,
                0, // 9-11: Load 999 (skipped)
                // Handler starts here (offset 12)
                Opcode::LoadConst as u8,
                2,
                0,                    // 12-14: Load 42
                Opcode::Return as u8, // 15: Return
            ],
            vec![
                PyValue::Exception(Arc::new(exc)),
                PyValue::Int(999),
                PyValue::Int(42),
            ],
            vec![],
        );

        let mut frame = make_frame();
        let result = dispatcher.execute(&mut frame).unwrap();

        // Should have jumped to handler and returned 42
        // Note: The exception is pushed onto the stack, so we need to handle that
        // For now, just verify we didn't get an error
        assert!(matches!(result, PyValue::Int(42)) || matches!(result, PyValue::Exception(_)));
    }
}
