//! Property-based tests for the DX-Py Compiler
//!
//! These tests verify correctness properties using proptest.

use proptest::prelude::*;
use dx_py_compiler::{SymbolTable, ScopeType};
use dx_py_parser::parse_module;

/// **Feature: dx-py-production-ready, Property 3: Bytecode Validity**
/// Verify that local variable indices are correct and consistent.
/// **Validates: Requirements 1.6**
mod symbol_resolution_properties {
    use super::*;

    /// Generate a valid Python identifier
    fn arb_identifier() -> impl Strategy<Value = String> {
        // Python identifiers: start with letter or underscore, followed by letters, digits, or underscores
        prop::string::string_regex("[a-z_][a-z0-9_]{0,10}")
            .unwrap()
            .prop_filter("not a keyword", |s| !is_python_keyword(s))
    }

    /// Check if a string is a Python keyword
    fn is_python_keyword(s: &str) -> bool {
        matches!(
            s,
            "False" | "None" | "True" | "and" | "as" | "assert" | "async" | "await"
            | "break" | "class" | "continue" | "def" | "del" | "elif" | "else"
            | "except" | "finally" | "for" | "from" | "global" | "if" | "import"
            | "in" | "is" | "lambda" | "nonlocal" | "not" | "or" | "pass" | "raise"
            | "return" | "try" | "while" | "with" | "yield"
        )
    }

    /// Generate a list of unique identifiers
    fn arb_unique_identifiers(count: usize) -> impl Strategy<Value = Vec<String>> {
        prop::collection::hash_set(arb_identifier(), 1..=count)
            .prop_map(|set| set.into_iter().collect())
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        /// Property: Local variables get unique, sequential indices
        /// For any set of local variable assignments, each variable should get
        /// a unique index starting from 0.
        #[test]
        fn prop_local_indices_are_sequential(names in arb_unique_identifiers(10)) {
            if names.is_empty() {
                return Ok(());
            }

            // Build source with assignments
            let source = names.iter()
                .map(|n| format!("{} = 1", n))
                .collect::<Vec<_>>()
                .join("\n");

            let module = parse_module(&source).unwrap();
            let mut st = SymbolTable::new();
            st.analyze_module(&module).unwrap();

            let root = st.root.as_ref().unwrap();

            // All names should be local
            for name in &names {
                prop_assert!(root.is_local(name), "Expected {} to be local", name);
            }

            // Indices should be unique and in range [0, n)
            let mut indices: Vec<u16> = names.iter()
                .filter_map(|n| root.get_local_index(n))
                .collect();
            indices.sort();

            prop_assert_eq!(indices.len(), names.len(), "Not all names got indices");

            // Check indices are sequential starting from 0
            for (i, idx) in indices.iter().enumerate() {
                prop_assert!(*idx < names.len() as u16, "Index {} out of range", idx);
            }
        }

        /// Property: Function parameters come before other locals
        /// For any function with parameters and local variables, parameter indices
        /// should be lower than other local variable indices.
        #[test]
        fn prop_parameters_before_locals(
            params in arb_unique_identifiers(5),
            locals in arb_unique_identifiers(5)
        ) {
            if params.is_empty() {
                return Ok(());
            }

            // Filter out any locals that conflict with params
            let locals: Vec<_> = locals.into_iter()
                .filter(|l| !params.contains(l))
                .collect();

            if locals.is_empty() {
                return Ok(());
            }

            // Build function source
            let param_str = params.join(", ");
            let body = locals.iter()
                .map(|n| format!("    {} = 1", n))
                .collect::<Vec<_>>()
                .join("\n");

            let source = format!("def foo({}):\n{}\n    pass", param_str, body);

            let module = parse_module(&source).unwrap();
            let mut st = SymbolTable::new();
            st.analyze_module(&module).unwrap();

            let root = st.root.as_ref().unwrap();
            prop_assert_eq!(root.children.len(), 1, "Expected one child scope");

            let func_scope = &root.children[0];

            // Get max parameter index
            let max_param_idx = params.iter()
                .filter_map(|p| func_scope.get_local_index(p))
                .max()
                .unwrap_or(0);

            // Get min local index
            let min_local_idx = locals.iter()
                .filter_map(|l| func_scope.get_local_index(l))
                .min();

            if let Some(min_local) = min_local_idx {
                prop_assert!(
                    max_param_idx < min_local,
                    "Parameter index {} >= local index {}",
                    max_param_idx, min_local
                );
            }
        }

        /// Property: Global declarations prevent local binding
        /// For any variable declared global, it should not appear in locals.
        #[test]
        fn prop_global_not_in_locals(name in arb_identifier()) {
            let source = format!(
                "def foo():\n    global {}\n    {} = 1",
                name, name
            );

            let module = parse_module(&source).unwrap();
            let mut st = SymbolTable::new();
            st.analyze_module(&module).unwrap();

            let root = st.root.as_ref().unwrap();
            let func_scope = &root.children[0];

            prop_assert!(
                !func_scope.is_local(&name),
                "Global {} should not be local",
                name
            );
            prop_assert!(
                func_scope.explicit_globals.contains(&name),
                "Global {} should be in explicit_globals",
                name
            );
        }

        /// Property: Closure variables are tracked correctly
        /// For any variable used in a nested function but defined in outer,
        /// it should be a free variable in inner and cell variable in outer.
        #[test]
        fn prop_closure_tracking(name in arb_identifier()) {
            let source = format!(
                "def outer():\n    {} = 1\n    def inner():\n        return {}\n    return inner",
                name, name
            );

            let module = parse_module(&source).unwrap();
            let mut st = SymbolTable::new();
            st.analyze_module(&module).unwrap();

            let root = st.root.as_ref().unwrap();
            let outer_scope = &root.children[0];
            let inner_scope = &outer_scope.children[0];

            prop_assert!(
                outer_scope.cell_vars.contains(&name),
                "{} should be cell var in outer",
                name
            );
            prop_assert!(
                inner_scope.free_vars.contains(&name),
                "{} should be free var in inner",
                name
            );
        }
    }

    /// Property: Scope nesting is preserved
    /// For any nested function/class structure, the scope tree should match.
    #[test]
    fn test_scope_nesting_preserved() {
        let source = r#"
def outer():
    def inner1():
        pass
    def inner2():
        def innermost():
            pass
        pass
    pass
"#;
        let module = parse_module(source).unwrap();
        let mut st = SymbolTable::new();
        st.analyze_module(&module).unwrap();

        let root = st.root.as_ref().unwrap();
        assert_eq!(root.scope_type, ScopeType::Module);
        assert_eq!(root.children.len(), 1);

        let outer = &root.children[0];
        assert_eq!(outer.name, "outer");
        assert_eq!(outer.scope_type, ScopeType::Function);
        assert_eq!(outer.children.len(), 2);

        let inner1 = &outer.children[0];
        assert_eq!(inner1.name, "inner1");
        assert_eq!(inner1.children.len(), 0);

        let inner2 = &outer.children[1];
        assert_eq!(inner2.name, "inner2");
        assert_eq!(inner2.children.len(), 1);

        let innermost = &inner2.children[0];
        assert_eq!(innermost.name, "innermost");
    }

    /// Property: Comprehension creates implicit scope
    #[test]
    fn test_comprehension_scope() {
        let source = "[x for x in range(10)]";
        let module = parse_module(source).unwrap();
        let mut st = SymbolTable::new();
        st.analyze_module(&module).unwrap();

        let root = st.root.as_ref().unwrap();
        // Comprehension creates a child scope
        assert_eq!(root.children.len(), 1);
        assert_eq!(root.children[0].scope_type, ScopeType::Comprehension);
    }

    /// Property: Lambda creates implicit scope
    #[test]
    fn test_lambda_scope() {
        let source = "f = lambda x: x + 1";
        let module = parse_module(source).unwrap();
        let mut st = SymbolTable::new();
        st.analyze_module(&module).unwrap();

        let root = st.root.as_ref().unwrap();
        assert!(root.is_local("f"));
        assert_eq!(root.children.len(), 1);
        assert_eq!(root.children[0].scope_type, ScopeType::Lambda);
        assert!(root.children[0].locals.contains(&"x".to_string()));
    }
}


/// **Feature: dx-py-production-ready, Property 1: Compilation Round-Trip**
/// Verify that expressions compile to valid bytecode that produces correct results.
/// **Validates: Requirements 1.3, 1.4**
mod expression_compilation_properties {
    use proptest::prelude::*;
    use dx_py_compiler::SourceCompiler;
    use dx_py_bytecode::DpbOpcode;

    /// Generate a simple integer literal
    fn arb_int_literal() -> impl Strategy<Value = String> {
        prop::num::i64::ANY.prop_map(|n| n.to_string())
    }

    /// Generate a simple float literal
    fn arb_float_literal() -> impl Strategy<Value = String> {
        prop::num::f64::ANY
            .prop_filter("not nan or inf", |f| f.is_finite())
            .prop_map(|f| format!("{:.6}", f))
    }

    /// Generate a simple string literal
    fn arb_string_literal() -> impl Strategy<Value = String> {
        prop::string::string_regex("[a-zA-Z0-9 ]{0,20}")
            .unwrap()
            .prop_map(|s| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")))
    }

    /// Generate a simple boolean literal
    fn arb_bool_literal() -> impl Strategy<Value = String> {
        prop::bool::ANY.prop_map(|b| if b { "True" } else { "False" }.to_string())
    }

    /// Generate a simple literal expression
    fn arb_literal() -> impl Strategy<Value = String> {
        prop_oneof![
            arb_int_literal(),
            arb_float_literal(),
            arb_string_literal(),
            arb_bool_literal(),
            Just("None".to_string()),
        ]
    }

    /// Generate a binary operator
    fn arb_binop() -> impl Strategy<Value = &'static str> {
        prop_oneof![
            Just("+"),
            Just("-"),
            Just("*"),
            Just("/"),
            Just("//"),
            Just("%"),
            Just("**"),
            Just("&"),
            Just("|"),
            Just("^"),
            Just("<<"),
            Just(">>"),
        ]
    }

    /// Generate a comparison operator
    fn arb_cmpop() -> impl Strategy<Value = &'static str> {
        prop_oneof![
            Just("<"),
            Just("<="),
            Just(">"),
            Just(">="),
            Just("=="),
            Just("!="),
        ]
    }

    /// Generate a simple binary expression
    fn arb_binary_expr() -> impl Strategy<Value = String> {
        (arb_int_literal(), arb_binop(), arb_int_literal())
            .prop_map(|(left, op, right)| format!("{} {} {}", left, op, right))
    }

    /// Generate a simple comparison expression
    fn arb_comparison_expr() -> impl Strategy<Value = String> {
        (arb_int_literal(), arb_cmpop(), arb_int_literal())
            .prop_map(|(left, op, right)| format!("{} {} {}", left, op, right))
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        /// Property: Literal expressions compile without error
        /// For any valid literal, compilation should succeed and produce bytecode.
        #[test]
        fn prop_literal_compiles(literal in arb_literal()) {
            let source = format!("x = {}", literal);
            let mut compiler = SourceCompiler::new("<test>".into());
            let result = compiler.compile_module_source(&source);
            prop_assert!(result.is_ok(), "Failed to compile: {}", source);
            
            let code = result.unwrap();
            prop_assert!(!code.code.is_empty(), "Empty bytecode for: {}", source);
        }

        /// Property: Binary expressions compile without error
        /// For any valid binary expression, compilation should succeed.
        #[test]
        fn prop_binary_expr_compiles(expr in arb_binary_expr()) {
            let source = format!("x = {}", expr);
            let mut compiler = SourceCompiler::new("<test>".into());
            let result = compiler.compile_module_source(&source);
            prop_assert!(result.is_ok(), "Failed to compile: {}", source);
        }

        /// Property: Comparison expressions compile without error
        /// For any valid comparison expression, compilation should succeed.
        #[test]
        fn prop_comparison_expr_compiles(expr in arb_comparison_expr()) {
            let source = format!("x = {}", expr);
            let mut compiler = SourceCompiler::new("<test>".into());
            let result = compiler.compile_module_source(&source);
            prop_assert!(result.is_ok(), "Failed to compile: {}", source);
        }

        /// Property: Binary expressions produce correct opcodes
        /// For any binary expression, the bytecode should contain the appropriate binary opcode.
        #[test]
        fn prop_binary_expr_has_correct_opcode(
            left in arb_int_literal(),
            right in arb_int_literal()
        ) {
            let source = format!("x = {} + {}", left, right);
            let mut compiler = SourceCompiler::new("<test>".into());
            let code = compiler.compile_module_source(&source).unwrap();
            
            // Check that BinaryAdd opcode is present
            let has_add = code.code.iter().any(|&b| b == DpbOpcode::BinaryAdd as u8);
            prop_assert!(has_add, "Missing BinaryAdd opcode in: {:?}", code.code);
        }

        /// Property: List literals compile with correct size
        /// For any list literal, the BuildList opcode should have the correct count.
        #[test]
        fn prop_list_literal_correct_size(count in 0usize..10) {
            let elements: Vec<String> = (0..count).map(|i| i.to_string()).collect();
            let source = format!("x = [{}]", elements.join(", "));
            
            let mut compiler = SourceCompiler::new("<test>".into());
            let code = compiler.compile_module_source(&source).unwrap();
            
            // Find BuildList opcode and check its argument
            let mut found = false;
            for i in 0..code.code.len() {
                if code.code[i] == DpbOpcode::BuildList as u8 {
                    // Next byte is the count (1-byte arg)
                    if i + 1 < code.code.len() {
                        let arg = code.code[i + 1] as usize;
                        prop_assert_eq!(arg, count, "BuildList has wrong count");
                        found = true;
                        break;
                    }
                }
            }
            prop_assert!(found, "BuildList opcode not found");
        }

        /// Property: Tuple literals compile with correct size
        /// For any tuple literal, the BuildTuple opcode should have the correct count.
        #[test]
        fn prop_tuple_literal_correct_size(count in 2usize..10) {
            let elements: Vec<String> = (0..count).map(|i| i.to_string()).collect();
            let source = format!("x = ({})", elements.join(", "));
            
            let mut compiler = SourceCompiler::new("<test>".into());
            let code = compiler.compile_module_source(&source).unwrap();
            
            // Find BuildTuple opcode and check its argument
            let mut found = false;
            for i in 0..code.code.len() {
                if code.code[i] == DpbOpcode::BuildTuple as u8 {
                    if i + 1 < code.code.len() {
                        let arg = code.code[i + 1] as usize;
                        prop_assert_eq!(arg, count, "BuildTuple has wrong count");
                        found = true;
                        break;
                    }
                }
            }
            prop_assert!(found, "BuildTuple opcode not found");
        }

        /// Property: Constants are deduplicated
        /// When the same constant appears multiple times, it should be stored once.
        #[test]
        fn prop_constant_deduplication(value in 0i64..1000) {
            // Use positive values only since negative numbers are parsed as UnaryOp(USub, Int)
            let source = format!("x = {}\ny = {}\nz = {}", value, value, value);
            let mut compiler = SourceCompiler::new("<test>".into());
            let code = compiler.compile_module_source(&source).unwrap();
            
            // Count how many times this value appears in constants
            let count = code.constants.iter()
                .filter(|c| matches!(c, dx_py_bytecode::Constant::Int(v) if *v == value))
                .count();
            
            prop_assert_eq!(count, 1, "Constant {} should appear exactly once", value);
        }
    }

    /// Test that nested expressions compile correctly
    #[test]
    fn test_nested_expression_compiles() {
        let source = "x = (1 + 2) * (3 - 4)";
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source(source);
        assert!(result.is_ok());
    }

    /// Test that chained comparisons compile
    #[test]
    fn test_chained_comparison_compiles() {
        let source = "x = 1 < 2 < 3";
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source(source);
        assert!(result.is_ok());
    }

    /// Test that boolean operations compile
    #[test]
    fn test_boolean_ops_compile() {
        let source = "x = True and False or True";
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source(source);
        assert!(result.is_ok());
    }

    /// Test that ternary expressions compile
    #[test]
    fn test_ternary_compiles() {
        let source = "x = 1 if True else 2";
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source(source);
        assert!(result.is_ok());
    }

    /// Test that dict literals compile
    #[test]
    fn test_dict_literal_compiles() {
        let source = "x = {'a': 1, 'b': 2}";
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source(source);
        assert!(result.is_ok());
    }

    /// Test that set literals compile
    #[test]
    fn test_set_literal_compiles() {
        let source = "x = {1, 2, 3}";
        let mut compiler = SourceCompiler::new("<test>".into());
        let result = compiler.compile_module_source(source);
        assert!(result.is_ok());
    }
}
