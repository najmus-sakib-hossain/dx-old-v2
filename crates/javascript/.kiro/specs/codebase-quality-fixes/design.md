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
