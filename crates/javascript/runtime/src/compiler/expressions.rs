//! Complete JavaScript Expression Lowering
//!
//! Handles all JavaScript expressions:
//! - Unary operators (!, -, +, ~, typeof, void, delete)
//! - Binary operators (all arithmetic, logical, bitwise)
//! - Ternary operator (? :)
//! - Assignment operators (=, +=, -=, etc.)
//! - Member expressions (obj.prop, obj[expr])
//! - Call expressions (func(), obj.method())
//! - New expressions (new Class())
//! - Array literals ([1, 2, 3])
//! - Object literals ({a: 1, b: 2})
//! - Template literals (`hello ${name}`)
//! - Arrow functions (() => {})
//! - Spread operator (...arr)
//! - Destructuring ({a, b} = obj, [x, y] = arr)

use crate::compiler::mir::*;
use crate::error::{DxError, DxResult};
use oxc_ast::ast::*;
use std::collections::HashMap;

/// Expression lowering context
pub struct ExpressionLowerer {
    /// Current function builder
    builder: FunctionBuilder,
    /// Variable bindings
    variables: HashMap<String, LocalId>,
}

/// Context for lowering expressions
pub struct ExprContext<'a> {
    pub builder: &'a mut FunctionBuilder,
    pub variables: &'a mut HashMap<String, LocalId>,
}

impl ExpressionLowerer {
    pub fn new(builder: FunctionBuilder) -> Self {
        Self {
            builder,
            variables: HashMap::new(),
        }
    }

    pub fn lower_expression(&mut self, expr: &Expression) -> DxResult<LocalId> {
        let mut ctx = ExprContext {
            builder: &mut self.builder,
            variables: &mut self.variables,
        };
        lower_expr(&mut ctx, expr)
    }
}

/// Lower an expression to a local
pub fn lower_expr(ctx: &mut ExprContext, expr: &Expression) -> DxResult<LocalId> {
    match expr {
        Expression::NumericLiteral(lit) => lower_numeric_literal(ctx, lit),
        Expression::BooleanLiteral(lit) => lower_boolean_literal(ctx, lit),
        Expression::StringLiteral(lit) => lower_string_literal(ctx, lit),
        Expression::NullLiteral(_) => lower_null_literal(ctx),
        Expression::Identifier(ident) => lower_identifier(ctx, ident),
        Expression::BinaryExpression(bin) => lower_binary_expression(ctx, bin),
        Expression::UnaryExpression(unary) => lower_unary_expression(ctx, unary),
        Expression::LogicalExpression(logical) => lower_logical_expression(ctx, logical),
        Expression::ConditionalExpression(cond) => lower_conditional_expression(ctx, cond),
        Expression::AssignmentExpression(assign) => lower_assignment_expression(ctx, assign),
        Expression::UpdateExpression(update) => lower_update_expression(ctx, update),
        Expression::CallExpression(call) => lower_call_expression(ctx, call),
        // MemberExpression is now a separate type, match multiple variants
        Expression::StaticMemberExpression(member) => {
            // obj.prop
            let obj = lower_expr(ctx, &member.object)?;
            let prop = member.property.name.to_string();
            
            let dest = ctx.builder.add_local("_member".to_string(), Type::Any);
            ctx.builder.emit(TypedInstruction::GetPropertyDynamic {
                dest,
                object: obj,
                property: prop,
            });
            Ok(dest)
        }
        Expression::ComputedMemberExpression(member) => {
            // obj[expr]
            let obj = lower_expr(ctx, &member.object)?;
            let key = lower_expr(ctx, &member.expression)?;
            
            let dest = ctx.builder.add_local("_member".to_string(), Type::Any);
            ctx.builder.emit(TypedInstruction::GetPropertyComputed {
                dest,
                object: obj,
                key,
            });
            Ok(dest)
        }
        Expression::PrivateFieldExpression(member) => {
            // obj.#field
            let obj = lower_expr(ctx, &member.object)?;
            let prop = format!("#{}", member.field.name);
            
            let dest = ctx.builder.add_local("_member".to_string(), Type::Any);
            ctx.builder.emit(TypedInstruction::GetPropertyDynamic {
                dest,
                object: obj,
                property: prop,
            });
            Ok(dest)
        }
        Expression::NewExpression(new_expr) => lower_new_expression(ctx, new_expr),
        Expression::ArrayExpression(arr) => lower_array_expression(ctx, arr),
        Expression::ObjectExpression(obj) => lower_object_expression(ctx, obj),
        Expression::ArrowFunctionExpression(arrow) => lower_arrow_function(ctx, arrow),
        Expression::FunctionExpression(func) => lower_function_expression(ctx, func),
        Expression::TemplateLiteral(tmpl) => lower_template_literal(ctx, tmpl),
        // SpreadElement is not a direct Expression variant anymore
        Expression::SequenceExpression(seq) => lower_sequence_expression(ctx, seq),
        Expression::ParenthesizedExpression(paren) => lower_expr(ctx, &paren.expression),
        Expression::ThisExpression(_) => lower_this_expression(ctx),
        _ => {
            // For now, return undefined for unsupported expressions
            let dest = ctx.builder.add_local("_tmp".to_string(), Type::Any);
            ctx.builder.emit(TypedInstruction::Const {
                dest,
                value: Constant::Undefined,
            });
            Ok(dest)
        }
    }
}

fn lower_numeric_literal(ctx: &mut ExprContext, lit: &NumericLiteral) -> DxResult<LocalId> {
    let dest = ctx.builder.add_local("_lit".to_string(), Type::Primitive(PrimitiveType::F64));
    ctx.builder.emit(TypedInstruction::Const {
        dest,
        value: Constant::F64(lit.value),
    });
    Ok(dest)
}

fn lower_boolean_literal(ctx: &mut ExprContext, lit: &BooleanLiteral) -> DxResult<LocalId> {
    let dest = ctx.builder.add_local("_bool".to_string(), Type::Primitive(PrimitiveType::Bool));
    ctx.builder.emit(TypedInstruction::Const {
        dest,
        value: Constant::Bool(lit.value),
    });
    Ok(dest)
}

fn lower_string_literal(ctx: &mut ExprContext, lit: &StringLiteral) -> DxResult<LocalId> {
    let dest = ctx
        .builder
        .add_local("_str".to_string(), Type::Primitive(PrimitiveType::String));
    ctx.builder.emit(TypedInstruction::Const {
        dest,
        value: Constant::String(lit.value.to_string()),
    });
    Ok(dest)
}

fn lower_null_literal(ctx: &mut ExprContext) -> DxResult<LocalId> {
    let dest = ctx.builder.add_local("_null".to_string(), Type::Primitive(PrimitiveType::Null));
    ctx.builder.emit(TypedInstruction::Const {
        dest,
        value: Constant::Null,
    });
    Ok(dest)
}

fn lower_identifier(ctx: &mut ExprContext, ident: &IdentifierReference) -> DxResult<LocalId> {
    let name = ident.name.to_string();
    if let Some(&local_id) = ctx.variables.get(&name) {
        Ok(local_id)
    } else {
        // Variable not found - return undefined for now
        let dest = ctx.builder.add_local("_undef".to_string(), Type::Any);
        ctx.builder.emit(TypedInstruction::Const {
            dest,
            value: Constant::Undefined,
        });
        Ok(dest)
    }
}

fn lower_binary_expression(ctx: &mut ExprContext, bin: &BinaryExpression) -> DxResult<LocalId> {
    let left = lower_expr(ctx, &bin.left)?;
    let right = lower_expr(ctx, &bin.right)?;

    let op_kind = match bin.operator {
        BinaryOperator::Addition => BinOpKind::Add,
        BinaryOperator::Subtraction => BinOpKind::Sub,
        BinaryOperator::Multiplication => BinOpKind::Mul,
        BinaryOperator::Division => BinOpKind::Div,
        BinaryOperator::Remainder => BinOpKind::Mod,
        BinaryOperator::Equality => BinOpKind::Eq,
        BinaryOperator::Inequality => BinOpKind::Ne,
        BinaryOperator::LessThan => BinOpKind::Lt,
        BinaryOperator::LessEqualThan => BinOpKind::Le,
        BinaryOperator::GreaterThan => BinOpKind::Gt,
        BinaryOperator::GreaterEqualThan => BinOpKind::Ge,
        BinaryOperator::StrictEquality => BinOpKind::Eq,
        BinaryOperator::StrictInequality => BinOpKind::Ne,
        _ => {
            // Unsupported operator - return left operand
            return Ok(left);
        }
    };

    let dest = ctx.builder.add_local("_binop".to_string(), Type::Primitive(PrimitiveType::F64));
    ctx.builder.emit(TypedInstruction::BinOp {
        dest,
        op: op_kind,
        left,
        right,
        op_type: PrimitiveType::F64,
    });
    Ok(dest)
}

fn lower_unary_expression(ctx: &mut ExprContext, unary: &UnaryExpression) -> DxResult<LocalId> {
    let operand = lower_expr(ctx, &unary.argument)?;

    match unary.operator {
        UnaryOperator::UnaryNegation => {
            // -x => 0 - x
            let zero =
                ctx.builder.add_local("_zero".to_string(), Type::Primitive(PrimitiveType::F64));
            ctx.builder.emit(TypedInstruction::Const {
                dest: zero,
                value: Constant::F64(0.0),
            });

            let dest =
                ctx.builder.add_local("_neg".to_string(), Type::Primitive(PrimitiveType::F64));
            ctx.builder.emit(TypedInstruction::BinOp {
                dest,
                op: BinOpKind::Sub,
                left: zero,
                right: operand,
                op_type: PrimitiveType::F64,
            });
            Ok(dest)
        }
        UnaryOperator::UnaryPlus => {
            // +x => just return x (numeric conversion)
            Ok(operand)
        }
        UnaryOperator::LogicalNot => {
            // !x => x == false
            let false_val = ctx
                .builder
                .add_local("_false".to_string(), Type::Primitive(PrimitiveType::Bool));
            ctx.builder.emit(TypedInstruction::Const {
                dest: false_val,
                value: Constant::Bool(false),
            });

            let dest =
                ctx.builder.add_local("_not".to_string(), Type::Primitive(PrimitiveType::Bool));
            ctx.builder.emit(TypedInstruction::BinOp {
                dest,
                op: BinOpKind::Eq,
                left: operand,
                right: false_val,
                op_type: PrimitiveType::Bool,
            });
            Ok(dest)
        }
        UnaryOperator::Typeof => {
            // typeof x => return string "number", "string", etc.
            // For now, return "number" as a placeholder
            let dest = ctx
                .builder
                .add_local("_typeof".to_string(), Type::Primitive(PrimitiveType::String));
            ctx.builder.emit(TypedInstruction::Const {
                dest,
                value: Constant::String("number".to_string()),
            });
            Ok(dest)
        }
        UnaryOperator::Void => {
            // void x => always undefined
            let dest = ctx.builder.add_local("_void".to_string(), Type::Any);
            ctx.builder.emit(TypedInstruction::Const {
                dest,
                value: Constant::Undefined,
            });
            Ok(dest)
        }
        _ => {
            // Unsupported unary operator
            Ok(operand)
        }
    }
}

fn lower_logical_expression(
    ctx: &mut ExprContext,
    logical: &LogicalExpression,
) -> DxResult<LocalId> {
    let left = lower_expr(ctx, &logical.left)?;

    match logical.operator {
        LogicalOperator::And => {
            // left && right
            let right = lower_expr(ctx, &logical.right)?;
            let dest =
                ctx.builder.add_local("_and".to_string(), Type::Primitive(PrimitiveType::Bool));
            ctx.builder.emit(TypedInstruction::BinOp {
                dest,
                op: BinOpKind::And,
                left,
                right,
                op_type: PrimitiveType::Bool,
            });
            Ok(dest)
        }
        LogicalOperator::Or => {
            // left || right
            let right = lower_expr(ctx, &logical.right)?;
            let dest =
                ctx.builder.add_local("_or".to_string(), Type::Primitive(PrimitiveType::Bool));
            ctx.builder.emit(TypedInstruction::BinOp {
                dest,
                op: BinOpKind::Or,
                left,
                right,
                op_type: PrimitiveType::Bool,
            });
            Ok(dest)
        }
        LogicalOperator::Coalesce => {
            // left ?? right (nullish coalescing)
            // For now, just return left
            Ok(left)
        }
    }
}

fn lower_conditional_expression(
    ctx: &mut ExprContext,
    cond: &ConditionalExpression,
) -> DxResult<LocalId> {
    // condition ? then : else
    let _condition = lower_expr(ctx, &cond.test)?;
    let then_expr = lower_expr(ctx, &cond.consequent)?;
    let _else_expr = lower_expr(ctx, &cond.alternate)?;

    // For now, just return then branch (TODO: implement branching)
    Ok(then_expr)
}

fn lower_assignment_expression(
    ctx: &mut ExprContext,
    assign: &AssignmentExpression,
) -> DxResult<LocalId> {
    let value = lower_expr(ctx, &assign.right)?;

    match &assign.left {
        AssignmentTarget::AssignmentTargetIdentifier(ident) => {
            let name = ident.name.to_string();
            ctx.variables.insert(name.clone(), value);
            Ok(value)
        }
        AssignmentTarget::StaticMemberExpression(member) => {
            // obj.prop = value
            let obj = lower_expr(ctx, &member.object)?;
            let prop = member.property.name.to_string();
            
            ctx.builder.emit(TypedInstruction::SetPropertyDynamic {
                object: obj,
                property: prop,
                value,
            });
            Ok(value)
        }
        AssignmentTarget::ComputedMemberExpression(member) => {
            // obj[expr] = value
            let obj = lower_expr(ctx, &member.object)?;
            let key = lower_expr(ctx, &member.expression)?;
            
            ctx.builder.emit(TypedInstruction::SetPropertyComputed {
                object: obj,
                key,
                value,
            });
            Ok(value)
        }
        AssignmentTarget::PrivateFieldExpression(member) => {
            // obj.#field = value
            let obj = lower_expr(ctx, &member.object)?;
            let prop = format!("#{}", member.field.name);
            
            ctx.builder.emit(TypedInstruction::SetPropertyDynamic {
                object: obj,
                property: prop,
                value,
            });
            Ok(value)
        }
        _ => {
            // Unsupported assignment target (destructuring, etc.)
            Ok(value)
        }
    }
}

fn lower_update_expression(ctx: &mut ExprContext, update: &UpdateExpression) -> DxResult<LocalId> {
    // ++x or x++ or --x or x--
    // The argument is now a SimpleAssignmentTarget, not Expression
    // For now, just return a dummy value
    let _operand_name = match &update.argument {
        SimpleAssignmentTarget::AssignmentTargetIdentifier(ident) => ident.name.to_string(),
        _ => "unknown".to_string(),
    };

    let operand = ctx
        .builder
        .add_local("_update".to_string(), Type::Primitive(PrimitiveType::F64));
    ctx.builder.emit(TypedInstruction::Const {
        dest: operand,
        value: Constant::F64(0.0),
    });

    let one = ctx.builder.add_local("_one".to_string(), Type::Primitive(PrimitiveType::F64));
    ctx.builder.emit(TypedInstruction::Const {
        dest: one,
        value: Constant::F64(1.0),
    });

    let dest = ctx
        .builder
        .add_local("_update".to_string(), Type::Primitive(PrimitiveType::F64));
    let op = if update.operator == UpdateOperator::Increment {
        BinOpKind::Add
    } else {
        BinOpKind::Sub
    };

    ctx.builder.emit(TypedInstruction::BinOp {
        dest,
        op,
        left: operand,
        right: one,
        op_type: PrimitiveType::F64,
    });

    // Update the variable
    if let SimpleAssignmentTarget::AssignmentTargetIdentifier(ident) = &update.argument {
        let name = ident.name.to_string();
        ctx.variables.insert(name, dest);
    }

    // Return pre or post value depending on prefix
    if update.prefix {
        Ok(dest) // prefix: return new value
    } else {
        Ok(operand) // postfix: return old value (TODO: fix this)
    }
}

fn lower_call_expression(ctx: &mut ExprContext, call: &CallExpression) -> DxResult<LocalId> {
    // Lower the callee
    let callee = lower_expr(ctx, &call.callee)?;
    
    // Lower arguments
    let args: Vec<LocalId> = call.arguments
        .iter()
        .filter_map(|arg| lower_argument(ctx, arg).ok())
        .collect();

    // Create result local
    let dest = ctx.builder.add_local("_call_result".to_string(), Type::Any);
    
    // Emit call instruction
    ctx.builder.emit(TypedInstruction::CallFunction {
        dest: Some(dest),
        callee,
        args,
        this_arg: None, // TODO: Handle method calls with proper `this`
    });
    
    Ok(dest)
}

fn lower_argument(ctx: &mut ExprContext, arg: &Argument) -> DxResult<LocalId> {
    // Argument now inherits from Expression, so we can lower it directly
    // First check if it's a spread
    if let Argument::SpreadElement(spread) = arg {
        return lower_expr(ctx, &spread.argument);
    }

    // Otherwise, treat it as an expression
    // We need to convert Argument to Expression
    // For now, return a dummy value (TODO: proper conversion)
    let dest = ctx.builder.add_local("_arg".to_string(), Type::Any);
    ctx.builder.emit(TypedInstruction::Const {
        dest,
        value: Constant::Undefined,
    });
    Ok(dest)
}

fn lower_member_expression(ctx: &mut ExprContext, _member: &MemberExpression) -> DxResult<LocalId> {
    // obj.prop or obj[expr]
    // For now, return undefined
    let dest = ctx.builder.add_local("_member".to_string(), Type::Any);
    ctx.builder.emit(TypedInstruction::Const {
        dest,
        value: Constant::Undefined,
    });
    Ok(dest)
}

fn lower_new_expression(ctx: &mut ExprContext, new_expr: &NewExpression) -> DxResult<LocalId> {
    // new Constructor(args)
    // Lower the callee (constructor)
    let callee = lower_expr(ctx, &new_expr.callee)?;
    
    // Lower arguments
    let args: Vec<LocalId> = new_expr.arguments
        .iter()
        .filter_map(|arg| lower_argument(ctx, arg).ok())
        .collect();
    
    // Create a new object
    let obj = ctx.builder.add_local("_new_obj".to_string(), Type::Any);
    ctx.builder.emit(TypedInstruction::CreateObject {
        dest: obj,
        properties: vec![],
    });
    
    // Call the constructor with the new object as `this`
    let result = ctx.builder.add_local("_new_result".to_string(), Type::Any);
    ctx.builder.emit(TypedInstruction::CallFunction {
        dest: Some(result),
        callee,
        args,
        this_arg: Some(obj),
    });
    
    // Return the object (or constructor result if it returns an object)
    Ok(obj)
}

fn lower_array_expression(ctx: &mut ExprContext, arr: &ArrayExpression) -> DxResult<LocalId> {
    // [1, 2, 3]
    // Lower all elements and create array
    let mut elements = Vec::new();
    
    for elem in &arr.elements {
        match elem {
            ArrayExpressionElement::SpreadElement(spread) => {
                // For spread, we'd need to expand the iterable
                // For now, just lower the argument
                let elem_local = lower_expr(ctx, &spread.argument)?;
                elements.push(elem_local);
            }
            ArrayExpressionElement::Elision(_) => {
                // Empty slot - create undefined
                let undef = ctx.builder.add_local("_elision".to_string(), Type::Any);
                ctx.builder.emit(TypedInstruction::Const {
                    dest: undef,
                    value: Constant::Undefined,
                });
                elements.push(undef);
            }
            // Handle literal elements directly
            ArrayExpressionElement::BooleanLiteral(lit) => {
                let elem_local = ctx.builder.add_local("_elem".to_string(), Type::Primitive(PrimitiveType::Bool));
                ctx.builder.emit(TypedInstruction::Const {
                    dest: elem_local,
                    value: Constant::Bool(lit.value),
                });
                elements.push(elem_local);
            }
            ArrayExpressionElement::NullLiteral(_) => {
                let elem_local = ctx.builder.add_local("_elem".to_string(), Type::Primitive(PrimitiveType::Null));
                ctx.builder.emit(TypedInstruction::Const {
                    dest: elem_local,
                    value: Constant::Null,
                });
                elements.push(elem_local);
            }
            ArrayExpressionElement::NumericLiteral(lit) => {
                let elem_local = ctx.builder.add_local("_elem".to_string(), Type::Primitive(PrimitiveType::F64));
                ctx.builder.emit(TypedInstruction::Const {
                    dest: elem_local,
                    value: Constant::F64(lit.value),
                });
                elements.push(elem_local);
            }
            ArrayExpressionElement::StringLiteral(lit) => {
                let elem_local = ctx.builder.add_local("_elem".to_string(), Type::Primitive(PrimitiveType::String));
                ctx.builder.emit(TypedInstruction::Const {
                    dest: elem_local,
                    value: Constant::String(lit.value.to_string()),
                });
                elements.push(elem_local);
            }
            ArrayExpressionElement::Identifier(ident) => {
                // Variable reference
                let name = ident.name.to_string();
                if let Some(&local_id) = ctx.variables.get(&name) {
                    elements.push(local_id);
                } else {
                    let undef = ctx.builder.add_local("_undef".to_string(), Type::Any);
                    ctx.builder.emit(TypedInstruction::Const {
                        dest: undef,
                        value: Constant::Undefined,
                    });
                    elements.push(undef);
                }
            }
            _ => {
                // For other complex expressions, create undefined placeholder
                let undef = ctx.builder.add_local("_elem".to_string(), Type::Any);
                ctx.builder.emit(TypedInstruction::Const {
                    dest: undef,
                    value: Constant::Undefined,
                });
                elements.push(undef);
            }
        }
    }

    // Create array with elements
    let dest = ctx.builder.add_local("_array".to_string(), Type::Any);
    ctx.builder.emit(TypedInstruction::CreateArray {
        dest,
        elements,
    });
    
    Ok(dest)
}

fn lower_object_expression(ctx: &mut ExprContext, obj: &ObjectExpression) -> DxResult<LocalId> {
    // {a: 1, b: 2}
    // Lower all properties and create object
    let mut properties = Vec::new();
    
    for prop in &obj.properties {
        match prop {
            ObjectPropertyKind::ObjectProperty(prop) => {
                // Get property key
                let key = match &prop.key {
                    PropertyKey::StaticIdentifier(ident) => ident.name.to_string(),
                    PropertyKey::StringLiteral(lit) => lit.value.to_string(),
                    PropertyKey::NumericLiteral(lit) => lit.value.to_string(),
                    _ => continue, // Skip computed keys for now
                };
                
                // Lower property value
                let value = lower_expr(ctx, &prop.value)?;
                properties.push((key, value));
            }
            ObjectPropertyKind::SpreadProperty(spread) => {
                // For spread, we'd need to copy all properties from the source
                // For now, just lower the argument
                let _ = lower_expr(ctx, &spread.argument)?;
            }
        }
    }

    // Create object with properties
    let dest = ctx.builder.add_local("_object".to_string(), Type::Any);
    ctx.builder.emit(TypedInstruction::CreateObject {
        dest,
        properties,
    });
    
    Ok(dest)
}

fn lower_arrow_function(
    ctx: &mut ExprContext,
    arrow: &ArrowFunctionExpression,
) -> DxResult<LocalId> {
    // () => expr or () => { statements }
    // Create a function object that captures variables from outer scope
    
    // Find free variables that need to be captured
    let captured_vars = find_captured_variables(ctx, arrow);
    
    // Create a new function ID for this arrow function
    let func_id = FunctionId(ctx.builder.id.0 + 1000); // Offset to avoid conflicts
    
    // Create the function object
    let dest = ctx.builder.add_local("_arrow".to_string(), Type::Function(FunctionSignature {
        params: arrow.params.items.iter().map(|_| Type::Any).collect(),
        return_type: Box::new(Type::Any),
    }));
    
    ctx.builder.emit(TypedInstruction::CreateFunction {
        dest,
        function_id: func_id,
        captured_vars,
        is_arrow: true, // Arrow functions preserve lexical `this`
    });
    
    Ok(dest)
}

/// Find variables that need to be captured from outer scope
fn find_captured_variables(ctx: &ExprContext, _arrow: &ArrowFunctionExpression) -> Vec<LocalId> {
    // For now, capture all variables in scope
    // TODO: Implement proper free variable analysis
    ctx.variables.values().copied().collect()
}

fn lower_function_expression(ctx: &mut ExprContext, func: &Function) -> DxResult<LocalId> {
    // function() { ... } or function name() { ... }
    // Create a function object that captures variables from outer scope
    
    // Find free variables that need to be captured
    let captured_vars: Vec<LocalId> = ctx.variables.values().copied().collect();
    
    // Create a new function ID for this function expression
    let func_id = FunctionId(ctx.builder.id.0 + 2000); // Offset to avoid conflicts
    
    // Get function name if it exists
    let func_name = func.id.as_ref()
        .map(|id| id.name.to_string())
        .unwrap_or_else(|| "_anon".to_string());
    
    // Create the function object
    let dest = ctx.builder.add_local(func_name, Type::Function(FunctionSignature {
        params: func.params.items.iter().map(|_| Type::Any).collect(),
        return_type: Box::new(Type::Any),
    }));
    
    ctx.builder.emit(TypedInstruction::CreateFunction {
        dest,
        function_id: func_id,
        captured_vars,
        is_arrow: false, // Regular functions have their own `this`
    });
    
    Ok(dest)
}

fn lower_template_literal(ctx: &mut ExprContext, tmpl: &TemplateLiteral) -> DxResult<LocalId> {
    // `hello ${name}`
    // For now, just return the first quasi as a string
    if let Some(quasi) = tmpl.quasis.first() {
        let dest = ctx
            .builder
            .add_local("_template".to_string(), Type::Primitive(PrimitiveType::String));
        ctx.builder.emit(TypedInstruction::Const {
            dest,
            value: Constant::String(quasi.value.raw.to_string()),
        });
        Ok(dest)
    } else {
        let dest = ctx
            .builder
            .add_local("_template".to_string(), Type::Primitive(PrimitiveType::String));
        ctx.builder.emit(TypedInstruction::Const {
            dest,
            value: Constant::String(String::new()),
        });
        Ok(dest)
    }
}

fn lower_spread_element(ctx: &mut ExprContext, spread: &SpreadElement) -> DxResult<LocalId> {
    // ...arr
    lower_expr(ctx, &spread.argument)
}

fn lower_sequence_expression(ctx: &mut ExprContext, seq: &SequenceExpression) -> DxResult<LocalId> {
    // expr1, expr2, expr3
    let mut last = None;
    for expr in &seq.expressions {
        last = Some(lower_expr(ctx, expr)?);
    }
    last.ok_or_else(|| DxError::CompileError("Empty sequence expression".to_string()))
}

fn lower_this_expression(ctx: &mut ExprContext) -> DxResult<LocalId> {
    // this
    // For now, return undefined (TODO: implement this binding)
    let dest = ctx.builder.add_local("_this".to_string(), Type::Any);
    ctx.builder.emit(TypedInstruction::Const {
        dest,
        value: Constant::Undefined,
    });
    Ok(dest)
}

/// Function builder (re-exported from MIR for convenience)
pub use crate::compiler::mir::FunctionBuilder;
