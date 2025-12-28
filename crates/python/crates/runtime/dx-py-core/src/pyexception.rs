//! PyException - Python exception type
//!
//! Implements Python exception objects with traceback support.

use crate::header::{PyObjectHeader, TypeTag, ObjectFlags};
use crate::pylist::PyValue;
use crate::debug::{Traceback, TracebackFrame};
use std::sync::Arc;

/// Python exception object
#[derive(Debug, Clone)]
pub struct PyException {
    /// Exception type name (e.g., "ValueError", "TypeError")
    pub exc_type: String,
    /// Exception message
    pub message: String,
    /// Exception arguments (args tuple)
    pub args: Vec<PyValue>,
    /// Traceback
    pub traceback: Option<Traceback>,
    /// Cause (__cause__ - explicit chaining via `raise X from Y`)
    pub cause: Option<Arc<PyException>>,
    /// Context (__context__ - implicit chaining)
    pub context: Option<Arc<PyException>>,
    /// Whether to suppress context display
    pub suppress_context: bool,
}

impl PyException {
    /// Create a new exception
    pub fn new(exc_type: impl Into<String>, message: impl Into<String>) -> Self {
        let message = message.into();
        Self {
            exc_type: exc_type.into(),
            args: vec![PyValue::Str(Arc::from(message.clone()))],
            message,
            traceback: None,
            cause: None,
            context: None,
            suppress_context: false,
        }
    }
    
    /// Create exception with args
    pub fn with_args(exc_type: impl Into<String>, args: Vec<PyValue>) -> Self {
        let message = if args.is_empty() {
            String::new()
        } else {
            match &args[0] {
                PyValue::Str(s) => s.to_string(),
                other => format!("{:?}", other),
            }
        };
        Self {
            exc_type: exc_type.into(),
            args,
            message,
            traceback: None,
            cause: None,
            context: None,
            suppress_context: false,
        }
    }
    
    /// Get the object header (created on demand)
    pub fn header(&self) -> PyObjectHeader {
        PyObjectHeader::new(TypeTag::Exception, ObjectFlags::NONE)
    }

    /// Set the traceback
    pub fn with_traceback(mut self, traceback: Traceback) -> Self {
        self.traceback = Some(traceback);
        self
    }
    
    /// Add a traceback frame
    pub fn add_traceback_frame(&mut self, frame: TracebackFrame) {
        if let Some(ref mut tb) = self.traceback {
            tb.push(frame);
        } else {
            let mut tb = Traceback::new();
            tb.push(frame);
            self.traceback = Some(tb);
        }
    }
    
    /// Set the cause (explicit chaining)
    pub fn with_cause(mut self, cause: Arc<PyException>) -> Self {
        self.cause = Some(cause);
        self.suppress_context = true;
        self
    }
    
    /// Set the context (implicit chaining)
    pub fn with_context(mut self, context: Arc<PyException>) -> Self {
        self.context = Some(context);
        self
    }
    
    /// Check if this exception is an instance of a type
    pub fn is_instance(&self, exc_type: &str) -> bool {
        // Check exact match or base class match
        self.exc_type == exc_type || self.is_subclass_of(exc_type)
    }
    
    /// Check if exception type is a subclass of another
    fn is_subclass_of(&self, base: &str) -> bool {
        // Built-in exception hierarchy
        match (self.exc_type.as_str(), base) {
            // All exceptions inherit from BaseException
            (_, "BaseException") => true,
            // Most exceptions inherit from Exception
            (t, "Exception") if t != "SystemExit" && t != "KeyboardInterrupt" && t != "GeneratorExit" => true,
            // ArithmeticError hierarchy
            ("ZeroDivisionError" | "OverflowError" | "FloatingPointError", "ArithmeticError") => true,
            // LookupError hierarchy
            ("IndexError" | "KeyError", "LookupError") => true,
            // OSError hierarchy
            ("FileNotFoundError" | "PermissionError" | "FileExistsError" | "IsADirectoryError" | "NotADirectoryError", "OSError") => true,
            // ValueError hierarchy
            ("UnicodeError" | "UnicodeDecodeError" | "UnicodeEncodeError", "ValueError") => true,
            _ => false,
        }
    }
    
    /// Format the exception for display
    pub fn format(&self) -> String {
        let mut result = String::new();
        
        // Format traceback
        if let Some(ref tb) = self.traceback {
            result.push_str("Traceback (most recent call last):\n");
            result.push_str(&tb.to_string());
        }
        
        // Format exception
        if self.message.is_empty() {
            result.push_str(&self.exc_type);
        } else {
            result.push_str(&format!("{}: {}", self.exc_type, self.message));
        }
        
        result
    }
    
    /// Get the exception as a PyValue
    pub fn as_value(self) -> PyValue {
        PyValue::Exception(Arc::new(self))
    }
}

impl std::fmt::Display for PyException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.format())
    }
}

/// Standard exception types
pub mod exceptions {
    use super::*;
    
    pub fn base_exception(msg: impl Into<String>) -> PyException {
        PyException::new("BaseException", msg)
    }
    
    pub fn exception(msg: impl Into<String>) -> PyException {
        PyException::new("Exception", msg)
    }
    
    pub fn type_error(msg: impl Into<String>) -> PyException {
        PyException::new("TypeError", msg)
    }
    
    pub fn value_error(msg: impl Into<String>) -> PyException {
        PyException::new("ValueError", msg)
    }
    
    pub fn index_error(msg: impl Into<String>) -> PyException {
        PyException::new("IndexError", msg)
    }
    
    pub fn key_error(msg: impl Into<String>) -> PyException {
        PyException::new("KeyError", msg)
    }
    
    pub fn name_error(msg: impl Into<String>) -> PyException {
        PyException::new("NameError", msg)
    }
    
    pub fn attribute_error(msg: impl Into<String>) -> PyException {
        PyException::new("AttributeError", msg)
    }
    
    pub fn runtime_error(msg: impl Into<String>) -> PyException {
        PyException::new("RuntimeError", msg)
    }
    
    pub fn stop_iteration(value: Option<PyValue>) -> PyException {
        let mut exc = PyException::new("StopIteration", "");
        if let Some(v) = value {
            exc.args = vec![v];
        }
        exc
    }
    
    pub fn generator_exit() -> PyException {
        PyException::new("GeneratorExit", "")
    }
    
    pub fn zero_division_error() -> PyException {
        PyException::new("ZeroDivisionError", "division by zero")
    }
    
    pub fn overflow_error(msg: impl Into<String>) -> PyException {
        PyException::new("OverflowError", msg)
    }
    
    pub fn import_error(msg: impl Into<String>) -> PyException {
        PyException::new("ImportError", msg)
    }
    
    pub fn module_not_found_error(name: &str) -> PyException {
        PyException::new("ModuleNotFoundError", format!("No module named '{}'", name))
    }
    
    pub fn file_not_found_error(path: &str) -> PyException {
        PyException::new("FileNotFoundError", format!("No such file or directory: '{}'", path))
    }
    
    pub fn assertion_error(msg: impl Into<String>) -> PyException {
        PyException::new("AssertionError", msg)
    }
    
    pub fn not_implemented_error(msg: impl Into<String>) -> PyException {
        PyException::new("NotImplementedError", msg)
    }
    
    pub fn syntax_error(msg: impl Into<String>) -> PyException {
        PyException::new("SyntaxError", msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_exception_creation() {
        let exc = PyException::new("ValueError", "invalid value");
        assert_eq!(exc.exc_type, "ValueError");
        assert_eq!(exc.message, "invalid value");
    }
    
    #[test]
    fn test_exception_is_instance() {
        let exc = PyException::new("ValueError", "test");
        assert!(exc.is_instance("ValueError"));
        assert!(exc.is_instance("Exception"));
        assert!(exc.is_instance("BaseException"));
        assert!(!exc.is_instance("TypeError"));
    }
    
    #[test]
    fn test_exception_hierarchy() {
        let exc = PyException::new("IndexError", "out of range");
        assert!(exc.is_instance("IndexError"));
        assert!(exc.is_instance("LookupError"));
        assert!(exc.is_instance("Exception"));
        
        let exc2 = PyException::new("ZeroDivisionError", "division by zero");
        assert!(exc2.is_instance("ArithmeticError"));
    }
    
    #[test]
    fn test_exception_chaining() {
        let cause = Arc::new(PyException::new("IOError", "file not found"));
        let exc = PyException::new("RuntimeError", "failed to load config")
            .with_cause(cause);
        
        assert!(exc.cause.is_some());
        assert!(exc.suppress_context);
    }
    
    #[test]
    fn test_exception_format() {
        let exc = PyException::new("ValueError", "invalid input");
        let formatted = exc.format();
        assert!(formatted.contains("ValueError"));
        assert!(formatted.contains("invalid input"));
    }
    
    #[test]
    fn test_standard_exceptions() {
        let exc = exceptions::type_error("expected int");
        assert_eq!(exc.exc_type, "TypeError");
        
        let exc = exceptions::stop_iteration(Some(PyValue::Int(42)));
        assert_eq!(exc.exc_type, "StopIteration");
        assert_eq!(exc.args.len(), 1);
    }
}
