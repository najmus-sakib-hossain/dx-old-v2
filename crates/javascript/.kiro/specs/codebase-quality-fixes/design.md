# Design Document: DX JavaScript Tooling Quality Fixes

## Overview

This design addresses 24 critical weaknesses in the DX JavaScript tooling codebase. The fixes span across the runtime, bundler, package manager, test runner, and project manager components. The primary goals are:

1. **Functional Completeness**: Implement stub functions that currently return `undefined`
2. **Configuration Correctness**: Fix invalid Rust edition and dependency versions
3. **Robustness**: Replace crash-prone `.unwrap()` calls with proper error handling
4. **Performance**: Implement actual optimizations and caching that currently do nothing
5. **Testability**: Increase property test coverage and iteration counts

## Architecture

The fixes are organized into four architectural layers:

```
┌─────────────────────────────────────────────────────────────┐
│                    Configuration Layer                       │
│  (Cargo.toml fixes, dependency normalization, constants)    │
└─────────────────────────────────────────────────────────────┘
                              │
┌─────────────────────────────────────────────────────────────┐
│                    Shared Value Layer                        │
│  (dx-value crate: unified Value type with NaN-boxing)       │
└─────────────────────────────────────────────────────────────┘
                              │
┌─────────────────────────────────────────────────────────────┐
│                    Runtime Layer                             │
│  (builtins, expressions, control flow, exceptions)          │
└─────────────────────────────────────────────────────────────┘
                              │
┌─────────────────────────────────────────────────────────────┐
│                    Optimization Layer                        │
│  (cache, dead code elimination, constant folding)           │
└─────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Shared Value Crate (`dx-value`)

A new shared crate that defines the unified `Value` type used across all components.

```rust
// dx-value/src/lib.rs
use std::collections::HashMap;

/// NaN-boxed JavaScript value for efficient representation
/// Uses the NaN payload bits to encode type information
#[repr(transparent)]
pub struct Value(u64);

impl Value {
    // Type tags in NaN payload
    const TAG_UNDEFINED: u64 = 0x7FF8_0000_0000_0001;
    const TAG_NULL: u64 = 0x7FF8_0000_0000_0002;
    const TAG_BOOL_FALSE: u64 = 0x7FF8_0000_0000_0003;
    const TAG_BOOL_TRUE: u64 = 0x7FF8_0000_0000_0004;
    const TAG_OBJECT: u64 = 0x7FFC_0000_0000_0000;
    const TAG_STRING: u64 = 0x7FFD_0000_0000_0000;
    const TAG_ARRAY: u64 = 0x7FFE_0000_0000_0000;
    const TAG_FUNCTION: u64 = 0x7FFF_0000_0000_0000;

    pub fn undefined() -> Self { Self(Self::TAG_UNDEFINED) }
    pub fn null() -> Self { Self(Self::TAG_NULL) }
    pub fn boolean(b: bool) -> Self { 
        Self(if b { Self::TAG_BOOL_TRUE } else { Self::TAG_BOOL_FALSE })
    }
    pub fn number(n: f64) -> Self { Self(n.to_bits()) }
    pub fn string(s: String) -> Self { /* box and tag */ }
    pub fn object(obj: Object) -> Self { /* box and tag */ }
    pub fn array(arr: Vec<Value>) -> Self { /* box and tag */ }
    pub fn function(f: Function) -> Self { /* box and tag */ }

    pub fn is_undefined(&self) -> bool { self.0 == Self::TAG_UNDEFINED }
    pub fn is_null(&self) -> bool { self.0 == Self::TAG_NULL }
    pub fn is_number(&self) -> bool { (self.0 & 0x7FF8_0000_0000_0000) != 0x7FF8_0000_0000_0000 }
    // ... other type checks
}

pub struct Object {
    properties: HashMap<String, Value>,
    frozen: bool,
    sealed: bool,
}

pub struct Function {
    name: String,
    code: Box<dyn Fn(&[Value]) -> Result<Value, JsError>>,
    captured_env: Vec<Value>,
}
```

### 2. Builtins Registry (Enhanced)

The builtins registry will be updated to provide real implementations:

```rust
// runtime/src/compiler/builtins_registry.rs

fn builtin_object_keys(args: &[Value]) -> Result<Value, JsError> {
    let obj = args.first().ok_or(JsError::type_error("Object.keys requires an argument"))?;
    let obj = obj.as_object().ok_or(JsError::type_error("Object.keys called on non-object"))?;
    
    let keys: Vec<Value> = obj.enumerable_keys()
        .map(|k| Value::string(k.to_string()))
        .collect();
    
    Ok(Value::array(keys))
}

fn builtin_object_values(args: &[Value]) -> Result<Value, JsError> {
    let obj = args.first().ok_or(JsError::type_error("Object.values requires an argument"))?;
    let obj = obj.as_object().ok_or(JsError::type_error("Object.values called on non-object"))?;
    
    let values: Vec<Value> = obj.enumerable_values().collect();
    Ok(Value::array(values))
}

fn builtin_object_entries(args: &[Value]) -> Result<Value, JsError> {
    let obj = args.first().ok_or(JsError::type_error("Object.entries requires an argument"))?;
    let obj = obj.as_object().ok_or(JsError::type_error("Object.entries called on non-object"))?;
    
    let entries: Vec<Value> = obj.enumerable_entries()
        .map(|(k, v)| Value::array(vec![Value::string(k.to_string()), v.clone()]))
        .collect();
    
    Ok(Value::array(entries))
}

fn builtin_json_parse(args: &[Value]) -> Result<Value, JsError> {
    let s = args.first()
        .and_then(|v| v.as_string())
        .ok_or(JsError::type_error("JSON.parse requires a string"))?;
    
    let json: serde_json::Value = serde_json::from_str(s)
        .map_err(|e| JsError::syntax_error(format!("JSON parse error: {}", e)))?;
    
    json_to_value(json)
}

fn builtin_json_stringify(args: &[Value]) -> Result<Value, JsError> {
    let val = args.first().ok_or(JsError::type_error("JSON.stringify requires an argument"))?;
    
    let json = value_to_json(val, &mut HashSet::new())?;
    let s = serde_json::to_string(&json)
        .map_err(|e| JsError::type_error(format!("JSON stringify error: {}", e)))?;
    
    Ok(Value::string(s))
}
```

### 3. Expression Lowering (Enhanced)

The expression lowering will be updated to properly handle all expression types:

```rust
// runtime/src/compiler/expressions.rs

fn lower_arrow_function(ctx: &mut ExprContext, arrow: &ArrowFunctionExpression) -> DxResult<LocalId> {
    // Capture variables from outer scope
    let captured_vars: Vec<String> = find_free_variables(&arrow.body)
        .into_iter()
        .filter(|name| ctx.variables.contains_key(name))
        .collect();
    
    // Create closure environment
    let env_local = ctx.builder.add_local("_closure_env".to_string(), Type::Array);
    for (i, var_name) in captured_vars.iter().enumerate() {
        let var_local = ctx.variables[var_name];
        ctx.builder.emit(TypedInstruction::ArraySet {
            array: env_local,
            index: i,
            value: var_local,
        });
    }
    
    // Create function object with captured environment
    let func_local = ctx.builder.add_local("_arrow_fn".to_string(), Type::Function);
    ctx.builder.emit(TypedInstruction::CreateFunction {
        dest: func_local,
        body: compile_function_body(&arrow.body, &arrow.params)?,
        captured_env: env_local,
        is_arrow: true,
    });
    
    Ok(func_local)
}

fn lower_call_expression(ctx: &mut ExprContext, call: &CallExpression) -> DxResult<LocalId> {
    // Lower callee
    let callee = lower_expr(ctx, &call.callee)?;
    
    // Lower arguments
    let args: Vec<LocalId> = call.arguments
        .iter()
        .map(|arg| lower_argument(ctx, arg))
        .collect::<DxResult<Vec<_>>>()?;
    
    // Emit call instruction
    let result = ctx.builder.add_local("_call_result".to_string(), Type::Any);
    ctx.builder.emit(TypedInstruction::Call {
        dest: result,
        callee,
        args,
        this_arg: None,
    });
    
    Ok(result)
}

fn lower_member_expression(ctx: &mut ExprContext, obj: LocalId, prop: &str) -> DxResult<LocalId> {
    let result = ctx.builder.add_local("_member".to_string(), Type::Any);
    ctx.builder.emit(TypedInstruction::GetProperty {
        dest: result,
        object: obj,
        property: prop.to_string(),
    });
    Ok(result)
}
```

### 4. Control Flow Implementation

```rust
// runtime/src/compiler/statements.rs

fn lower_for_in_statement(ctx: &mut StmtContext, stmt: &ForInStatement) -> DxResult<()> {
    let obj = lower_expr(&mut ctx.expr_ctx(), &stmt.right)?;
    
    // Get enumerable keys
    let keys = ctx.builder.add_local("_keys".to_string(), Type::Array);
    ctx.builder.emit(TypedInstruction::GetEnumerableKeys { dest: keys, object: obj });
    
    // Loop setup
    let index = ctx.builder.add_local("_index".to_string(), Type::I32);
    ctx.builder.emit(TypedInstruction::Const { dest: index, value: Constant::I32(0) });
    
    let len = ctx.builder.add_local("_len".to_string(), Type::I32);
    ctx.builder.emit(TypedInstruction::ArrayLength { dest: len, array: keys });
    
    // Loop header
    let loop_header = ctx.builder.create_block();
    let loop_body = ctx.builder.create_block();
    let loop_exit = ctx.builder.create_block();
    
    ctx.builder.emit(TypedInstruction::Jump { target: loop_header });
    ctx.builder.switch_to_block(loop_header);
    
    // Condition: index < len
    let cond = ctx.builder.add_local("_cond".to_string(), Type::Bool);
    ctx.builder.emit(TypedInstruction::BinOp {
        dest: cond, op: BinOpKind::Lt, left: index, right: len, op_type: PrimitiveType::I32
    });
    ctx.builder.emit(TypedInstruction::BranchIf { cond, then_block: loop_body, else_block: loop_exit });
    
    // Loop body
    ctx.builder.switch_to_block(loop_body);
    let key = ctx.builder.add_local("_key".to_string(), Type::String);
    ctx.builder.emit(TypedInstruction::ArrayGet { dest: key, array: keys, index });
    
    // Bind loop variable
    bind_for_in_variable(ctx, &stmt.left, key)?;
    
    // Lower body
    lower_statement(ctx, &stmt.body)?;
    
    // Increment and loop back
    ctx.builder.emit(TypedInstruction::BinOp {
        dest: index, op: BinOpKind::Add, left: index, 
        right: ctx.builder.const_i32(1), op_type: PrimitiveType::I32
    });
    ctx.builder.emit(TypedInstruction::Jump { target: loop_header });
    
    ctx.builder.switch_to_block(loop_exit);
    Ok(())
}

fn lower_try_catch_finally(ctx: &mut StmtContext, stmt: &TryStatement) -> DxResult<()> {
    let try_block = ctx.builder.create_block();
    let catch_block = stmt.handler.as_ref().map(|_| ctx.builder.create_block());
    let finally_block = stmt.finalizer.as_ref().map(|_| ctx.builder.create_block());
    let exit_block = ctx.builder.create_block();
    
    // Set up exception handler
    if let Some(catch_blk) = catch_block {
        ctx.builder.emit(TypedInstruction::PushExceptionHandler { handler: catch_blk });
    }
    
    // Try block
    ctx.builder.emit(TypedInstruction::Jump { target: try_block });
    ctx.builder.switch_to_block(try_block);
    lower_block_statement(ctx, &stmt.block)?;
    
    // Pop exception handler after try
    if catch_block.is_some() {
        ctx.builder.emit(TypedInstruction::PopExceptionHandler);
    }
    
    // Jump to finally or exit
    let next = finally_block.unwrap_or(exit_block);
    ctx.builder.emit(TypedInstruction::Jump { target: next });
    
    // Catch block
    if let (Some(catch_blk), Some(handler)) = (catch_block, &stmt.handler) {
        ctx.builder.switch_to_block(catch_blk);
        
        // Bind exception to catch parameter
        if let Some(param) = &handler.param {
            let exc = ctx.builder.add_local("_exception".to_string(), Type::Any);
            ctx.builder.emit(TypedInstruction::GetException { dest: exc });
            bind_pattern(ctx, param, exc)?;
        }
        
        lower_block_statement(ctx, &handler.body)?;
        ctx.builder.emit(TypedInstruction::Jump { target: finally_block.unwrap_or(exit_block) });
    }
    
    // Finally block
    if let (Some(finally_blk), Some(finalizer)) = (finally_block, &stmt.finalizer) {
        ctx.builder.switch_to_block(finally_blk);
        lower_block_statement(ctx, finalizer)?;
        ctx.builder.emit(TypedInstruction::Jump { target: exit_block });
    }
    
    ctx.builder.switch_to_block(exit_block);
    Ok(())
}
```

### 5. Immortal Cache (Fixed)

```rust
// runtime/src/snapshot/immortal.rs

impl ImmortalCache {
    pub fn get(&self, hash: &SourceHash) -> DxResult<Option<CompiledModule>> {
        if let Some(entry) = self.index.get(hash) {
            self.hits.fetch_add(1, Ordering::Relaxed);
            
            // Actually load from disk
            let data = fs::read(&entry.path)?;
            
            // Validate cache header
            if data.len() < 8 || &data[0..7] != b"DXCACHE" {
                // Corrupted cache, remove and return None
                let _ = fs::remove_file(&entry.path);
                return Ok(None);
            }
            
            // Deserialize compiled module
            let module: CompiledModule = bincode::deserialize(&data[8..])
                .map_err(|e| DxError::CacheError(format!("Failed to deserialize: {}", e)))?;
            
            Ok(Some(module))
        } else {
            self.misses.fetch_add(1, Ordering::Relaxed);
            Ok(None)
        }
    }

    pub fn store(&mut self, hash: &SourceHash, module: &CompiledModule) -> DxResult<()> {
        let path = self.cache_path(hash);
        
        // Serialize the compiled module
        let serialized = bincode::serialize(module)
            .map_err(|e| DxError::CacheError(format!("Failed to serialize: {}", e)))?;
        
        // Write with header
        let mut file = File::create(&path)?;
        file.write_all(b"DXCACHE\x00")?;
        file.write_all(&serialized)?;
        
        let size = 8 + serialized.len() as u64;
        self.index.insert(*hash, CacheEntry { path, size });
        
        Ok(())
    }
}
```

### 6. Optimization Pipeline (Implemented)

```rust
// runtime/src/compiler/optimizations.rs

impl OptimizationPipeline {
    pub fn optimize(&mut self, mir: TypedMIR) -> DxResult<TypedMIR> {
        let mut optimized = mir;
        
        // Phase 1: Constant folding
        optimized = self.fold_constants(optimized)?;
        
        // Phase 2: Dead code elimination
        optimized = self.eliminate_dead_code(optimized)?;
        
        // Phase 3: Escape analysis
        optimized = self.escape_analyzer.analyze(optimized)?;
        
        // Phase 4: Loop optimization
        optimized = self.optimize_loops(optimized)?;
        
        Ok(optimized)
    }
    
    fn fold_constants(&self, mut mir: TypedMIR) -> DxResult<TypedMIR> {
        for func in &mut mir.functions {
            let mut i = 0;
            while i < func.instructions.len() {
                if let Some(folded) = self.try_fold(&func.instructions, i) {
                    func.instructions[i] = folded;
                }
                i += 1;
            }
        }
        Ok(mir)
    }
    
    fn try_fold(&self, instrs: &[TypedInstruction], idx: usize) -> Option<TypedInstruction> {
        match &instrs[idx] {
            TypedInstruction::BinOp { dest, op, left, right, op_type } => {
                let left_val = self.get_constant_value(instrs, *left)?;
                let right_val = self.get_constant_value(instrs, *right)?;
                
                let result = match (op, left_val, right_val) {
                    (BinOpKind::Add, Constant::F64(a), Constant::F64(b)) => Constant::F64(a + b),
                    (BinOpKind::Sub, Constant::F64(a), Constant::F64(b)) => Constant::F64(a - b),
                    (BinOpKind::Mul, Constant::F64(a), Constant::F64(b)) => Constant::F64(a * b),
                    (BinOpKind::Div, Constant::F64(a), Constant::F64(b)) => Constant::F64(a / b),
                    _ => return None,
                };
                
                Some(TypedInstruction::Const { dest: *dest, value: result })
            }
            _ => None,
        }
    }
    
    fn eliminate_dead_code(&self, mut mir: TypedMIR) -> DxResult<TypedMIR> {
        for func in &mut mir.functions {
            // Build use-def chains
            let used_locals = self.find_used_locals(func);
            
            // Remove instructions that define unused locals
            func.instructions.retain(|instr| {
                match instr {
                    TypedInstruction::Const { dest, .. } |
                    TypedInstruction::BinOp { dest, .. } => used_locals.contains(dest),
                    _ => true,
                }
            });
        }
        Ok(mir)
    }
}
```

## Data Models

### JavaScript Error Types

```rust
// dx-value/src/error.rs

#[derive(Debug, Clone)]
pub enum JsError {
    TypeError { message: String },
    SyntaxError { message: String, line: Option<usize>, column: Option<usize> },
    ReferenceError { message: String },
    RangeError { message: String },
    EvalError { message: String },
    URIError { message: String },
    Custom { name: String, message: String },
}

impl JsError {
    pub fn type_error(msg: impl Into<String>) -> Self {
        Self::TypeError { message: msg.into() }
    }
    
    pub fn syntax_error(msg: impl Into<String>) -> Self {
        Self::SyntaxError { message: msg.into(), line: None, column: None }
    }
    
    pub fn syntax_error_at(msg: impl Into<String>, line: usize, column: usize) -> Self {
        Self::SyntaxError { message: msg.into(), line: Some(line), column: Some(column) }
    }
}
```

### Promise State

```rust
// dx-value/src/promise.rs

pub enum PromiseState {
    Pending,
    Fulfilled(Value),
    Rejected(Value),
}

pub struct Promise {
    state: RefCell<PromiseState>,
    then_handlers: RefCell<Vec<Box<dyn FnOnce(Value) -> Value>>>,
    catch_handlers: RefCell<Vec<Box<dyn FnOnce(Value) -> Value>>>,
}

impl Promise {
    pub fn all(promises: Vec<Promise>) -> Promise {
        let results = Rc::new(RefCell::new(Vec::with_capacity(promises.len())));
        let remaining = Rc::new(AtomicUsize::new(promises.len()));
        let output = Promise::new();
        
        for (i, promise) in promises.into_iter().enumerate() {
            let results = results.clone();
            let remaining = remaining.clone();
            let output = output.clone();
            
            promise.then(move |value| {
                results.borrow_mut()[i] = value;
                if remaining.fetch_sub(1, Ordering::SeqCst) == 1 {
                    output.resolve(Value::array(results.borrow().clone()));
                }
                Value::undefined()
            });
            
            promise.catch(move |err| {
                output.reject(err);
                Value::undefined()
            });
        }
        
        output
    }
    
    pub fn race(promises: Vec<Promise>) -> Promise {
        let output = Promise::new();
        let settled = Rc::new(AtomicBool::new(false));
        
        for promise in promises {
            let output = output.clone();
            let settled = settled.clone();
            
            promise.then(move |value| {
                if !settled.swap(true, Ordering::SeqCst) {
                    output.resolve(value);
                }
                Value::undefined()
            });
            
            promise.catch(move |err| {
                if !settled.swap(true, Ordering::SeqCst) {
                    output.reject(err);
                }
                Value::undefined()
            });
        }
        
        output
    }
}
```

### Named Constants

```rust
// dx-core/src/constants.rs

/// Hash-related constants
pub const HASH_PREFIX_LEN: usize = 8;
pub const HASH_FULL_LEN: usize = 32;
pub const HASH_HEX_LEN: usize = 64;

/// Buffer sizes
pub const DEFAULT_READ_BUFFER_SIZE: usize = 8192;
pub const MMAP_THRESHOLD_BYTES: usize = 4096;
pub const MAX_JSON_DEPTH: usize = 512;

/// Protocol magic numbers
pub const CACHE_MAGIC: &[u8] = b"DXCACHE\x00";
pub const PACKAGE_MAGIC: &[u8] = b"DXPKG\x00\x00\x00";

/// Timeout values (milliseconds)
pub const DEFAULT_NETWORK_TIMEOUT_MS: u64 = 30_000;
pub const DEFAULT_COMPILE_TIMEOUT_MS: u64 = 60_000;

/// Property test iterations
pub const PROPTEST_MIN_ITERATIONS: u32 = 100;
pub const PROPTEST_CRITICAL_ITERATIONS: u32 = 500;
pub const PROPTEST_CI_ITERATIONS: u32 = 1000;
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

Based on the prework analysis, the following correctness properties will be validated through property-based testing:

### Property 1: Object Methods Consistency

*For any* JavaScript object with enumerable properties, `Object.entries(obj)` SHALL return an array where each element `[key, value]` satisfies `key === Object.keys(obj)[i]` and `value === Object.values(obj)[i]` for the same index `i`.

**Validates: Requirements 1.1, 1.2, 1.3**

### Property 2: JSON Round-Trip

*For any* valid JavaScript value that is JSON-serializable (no circular references, no functions, no undefined), `JSON.parse(JSON.stringify(value))` SHALL produce a value that is deeply equal to the original.

**Validates: Requirements 3.1, 3.2, 3.5**

### Property 3: Array.from Preserves Elements

*For any* iterable with elements `[e0, e1, ..., en]`, `Array.from(iterable)` SHALL return an array where `result[i] === ei` for all valid indices.

**Validates: Requirements 2.1, 2.2, 2.4**

### Property 4: Closure Variable Capture

*For any* arrow function or function expression that references variables from an outer scope, those variables SHALL retain their values when the function is called, even after the outer scope has exited.

**Validates: Requirements 4.1, 4.2, 4.3, 4.4**

### Property 5: Object Literal Allocation

*For any* object literal `{k1: v1, k2: v2, ...}`, the resulting object SHALL have `obj[ki] === vi` for all specified key-value pairs.

**Validates: Requirements 5.1, 5.3, 5.4, 5.5**

### Property 6: For-In Iteration Completeness

*For any* object with enumerable properties, a `for...in` loop SHALL iterate over exactly the set of enumerable property names, with each name visited exactly once.

**Validates: Requirements 6.1, 22.5**

### Property 7: For-Of Iteration Order

*For any* iterable (array, string, Set, Map), a `for...of` loop SHALL iterate over elements in their iteration order, visiting each element exactly once.

**Validates: Requirements 6.2, 22.5**

### Property 8: Switch Case Matching

*For any* switch statement with cases `[c1, c2, ..., cn]` and a discriminant value `v`, the switch SHALL execute the first case `ci` where `v === ci`, or the default case if no match exists.

**Validates: Requirements 6.3**

### Property 9: Exception Propagation

*For any* `throw` statement executed within a try block, execution SHALL transfer to the nearest enclosing catch block, and the catch parameter SHALL receive the thrown value.

**Validates: Requirements 6.4, 6.5, 6.6, 23.1, 23.2, 23.3, 23.4, 23.5**

### Property 10: Finally Always Executes

*For any* try-catch-finally block, the finally block SHALL execute regardless of whether an exception was thrown, caught, or the try block completed normally.

**Validates: Requirements 6.5, 23.3**

### Property 11: Promise.all Semantics

*For any* array of promises where all resolve, `Promise.all(promises)` SHALL resolve with an array of results in the same order. If any promise rejects, `Promise.all` SHALL reject with the first rejection reason.

**Validates: Requirements 7.1**

### Property 12: Promise.race Semantics

*For any* array of promises, `Promise.race(promises)` SHALL settle with the same state (fulfilled or rejected) and value as the first promise to settle.

**Validates: Requirements 7.2**

### Property 13: Cache Round-Trip

*For any* source file, compiling and caching the result, then loading from cache SHALL produce a compiled module that executes identically to fresh compilation.

**Validates: Requirements 8.1, 8.2, 8.5**

### Property 14: Optimization Semantics Preservation

*For any* valid JavaScript program, the optimized compiled code SHALL produce the same observable results (return values, side effects, exceptions) as the unoptimized code.

**Validates: Requirements 9.1, 9.2, 9.3, 9.4, 9.5**

### Property 15: Loop Condition Evaluation

*For any* `for`, `while`, or `do...while` loop, the loop condition SHALL be evaluated before each iteration (after the first for do...while), and the loop SHALL exit when the condition is falsy.

**Validates: Requirements 22.1, 22.2, 22.3, 22.4, 22.5**

### Property 16: Module Resolution Correctness

*For any* package.json with a "main" or "exports" field, module resolution SHALL return the correct file path according to Node.js resolution algorithm.

**Validates: Requirements 14.2, 14.3, 14.5**

### Property 17: Workspace Regeneration Idempotence

*For any* workspace state, regenerating the manifest twice in succession without file changes SHALL produce identical results.

**Validates: Requirements 21.1, 21.2, 21.3, 21.5**

### Property 18: Version Range OR Syntax

*For any* version range containing `||`, the parser SHALL correctly identify all satisfying versions as the union of the individual ranges.

**Validates: Requirements 24.7**

## Error Handling

### Error Handling Strategy

All production code paths will use proper error handling instead of `.unwrap()`:

```rust
// Pattern: Replace unwrap with proper error handling

// BEFORE (crash-prone)
let value = map.get(&key).unwrap();
let parsed: Config = serde_json::from_str(&content).unwrap();

// AFTER (robust)
let value = map.get(&key).ok_or_else(|| DxError::KeyNotFound(key.clone()))?;
let parsed: Config = serde_json::from_str(&content)
    .map_err(|e| DxError::ParseError { source: e.to_string(), file: path.clone() })?;
```

### Error Types

```rust
// dx-core/src/error.rs

#[derive(Debug, thiserror::Error)]
pub enum DxError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Parse error in {file}: {source}")]
    ParseError { source: String, file: String },
    
    #[error("Key not found: {0}")]
    KeyNotFound(String),
    
    #[error("Cache error: {0}")]
    CacheError(String),
    
    #[error("Compile error: {0}")]
    CompileError(String),
    
    #[error("Runtime error: {0}")]
    RuntimeError(String),
    
    #[error("Module not found: {0}")]
    ModuleNotFound(String),
    
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
}

pub type DxResult<T> = Result<T, DxError>;
```

### Graceful Degradation

For non-critical operations, the system will degrade gracefully:

```rust
// Cache miss: recompile instead of crash
pub fn get_or_compile(&mut self, source: &str) -> DxResult<CompiledModule> {
    let hash = self.hash_source(source);
    
    match self.cache.get(&hash) {
        Ok(Some(module)) => Ok(module),
        Ok(None) | Err(_) => {
            // Cache miss or error: compile fresh
            let module = self.compiler.compile(source)?;
            
            // Best-effort cache store (don't fail if cache write fails)
            if let Err(e) = self.cache.store(&hash, &module) {
                tracing::warn!("Failed to cache compiled module: {}", e);
            }
            
            Ok(module)
        }
    }
}
```

## Testing Strategy

### Dual Testing Approach

This project uses both unit tests and property-based tests:

- **Unit tests**: Verify specific examples, edge cases, and error conditions
- **Property tests**: Verify universal properties across many generated inputs

Both are complementary and necessary for comprehensive coverage.

### Property-Based Testing Framework

All property tests will use the `proptest` crate with the following configuration:

```rust
// tests/common/mod.rs

use proptest::prelude::*;

/// Centralized proptest configuration
pub fn proptest_config() -> ProptestConfig {
    let iterations = std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(100);
    
    ProptestConfig {
        cases: iterations,
        max_shrink_iters: 1000,
        ..ProptestConfig::default()
    }
}

/// Configuration for critical properties (round-trip, serialization)
pub fn proptest_critical_config() -> ProptestConfig {
    let iterations = std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(500);
    
    ProptestConfig {
        cases: iterations,
        max_shrink_iters: 2000,
        ..ProptestConfig::default()
    }
}
```

### Test Annotation Format

Each property test must be annotated with the property it validates:

```rust
proptest! {
    #![proptest_config(proptest_config())]
    
    /// Feature: codebase-quality-fixes, Property 2: JSON Round-Trip
    /// Validates: Requirements 3.1, 3.2, 3.5
    #[test]
    fn prop_json_round_trip(value in arb_json_value()) {
        let stringified = json_stringify(&value)?;
        let parsed = json_parse(&stringified)?;
        prop_assert_eq!(value, parsed);
    }
}
```

### Test Generators

```rust
// tests/generators.rs

/// Generate arbitrary JSON-serializable values
pub fn arb_json_value() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::null()),
        any::<bool>().prop_map(Value::boolean),
        any::<f64>().prop_filter("finite", |n| n.is_finite()).prop_map(Value::number),
        "[a-zA-Z0-9 ]{0,100}".prop_map(Value::string),
    ];
    
    leaf.prop_recursive(4, 64, 10, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..10).prop_map(Value::array),
            prop::collection::hash_map("[a-z]{1,10}", inner, 0..10)
                .prop_map(|m| Value::object(m.into_iter().collect())),
        ]
    })
}

/// Generate arbitrary JavaScript objects
pub fn arb_js_object() -> impl Strategy<Value = Object> {
    prop::collection::hash_map(
        "[a-zA-Z_][a-zA-Z0-9_]{0,20}",
        arb_json_value(),
        0..20
    ).prop_map(|props| Object::from_iter(props))
}

/// Generate arbitrary version ranges
pub fn arb_version_range() -> impl Strategy<Value = String> {
    let simple = "[0-9]{1,2}\\.[0-9]{1,2}\\.[0-9]{1,3}";
    let range = prop_oneof![
        simple.clone().prop_map(|v| format!("^{}", v)),
        simple.clone().prop_map(|v| format!("~{}", v)),
        simple.clone().prop_map(|v| format!(">={}", v)),
        (simple.clone(), simple.clone()).prop_map(|(a, b)| format!("{} - {}", a, b)),
    ];
    
    prop::collection::vec(range, 1..4)
        .prop_map(|ranges| ranges.join(" || "))
}
```

### Minimum Iteration Counts

| Property Type | Minimum Iterations | CI Iterations |
|--------------|-------------------|---------------|
| Standard | 100 | 500 |
| Critical (round-trip, serialization) | 500 | 1000 |
| Edge case focused | 100 | 200 |

### Existing Test Fixes

The following property test regressions must be fixed:

1. `prop_xor_patch_efficient_for_similar` - Fix XOR patch efficiency calculation
2. `prop_affected_transitive` - Fix transitive dependency tracking for chain_length=3

After fixes, the `proptest-regressions` directory should be cleared.
