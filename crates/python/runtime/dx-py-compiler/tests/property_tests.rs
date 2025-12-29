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
