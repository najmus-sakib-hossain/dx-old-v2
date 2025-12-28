//! PyGenerator - Python generator type
//!
//! Implements generators (functions with yield) and coroutines (async functions).

use crate::header::{PyObjectHeader, TypeTag, ObjectFlags};
use crate::pylist::PyValue;
use crate::pyframe::PyFrame;
use crate::pyfunction::PyFunction;
use std::sync::Arc;
use parking_lot::Mutex;

/// Generator state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneratorState {
    /// Generator has not started yet
    Created,
    /// Generator is currently running
    Running,
    /// Generator is suspended at a yield
    Suspended,
    /// Generator has completed normally
    Completed,
    /// Generator raised an exception
    Failed,
}

/// Python generator object
pub struct PyGenerator {
    /// Object header
    pub header: PyObjectHeader,
    /// The generator function
    pub function: Arc<PyFunction>,
    /// The suspended frame
    pub frame: Mutex<Option<PyFrame>>,
    /// Current state
    pub state: Mutex<GeneratorState>,
    /// The value to send on next iteration
    pub send_value: Mutex<Option<PyValue>>,
    /// Exception to throw on next iteration
    pub throw_value: Mutex<Option<PyValue>>,
    /// Generator name (for debugging)
    pub name: String,
    /// Qualified name
    pub qualname: String,
}

impl PyGenerator {
    /// Create a new generator from a function and initial frame
    pub fn new(function: Arc<PyFunction>, frame: PyFrame) -> Self {
        let name = function.name.clone();
        let qualname = function.qualname.clone();
        Self {
            header: PyObjectHeader::new(TypeTag::Generator, ObjectFlags::NONE),
            function,
            frame: Mutex::new(Some(frame)),
            state: Mutex::new(GeneratorState::Created),
            send_value: Mutex::new(None),
            throw_value: Mutex::new(None),
            name,
            qualname,
        }
    }
    
    /// Get the current state
    pub fn get_state(&self) -> GeneratorState {
        *self.state.lock()
    }
    
    /// Check if the generator is exhausted
    pub fn is_exhausted(&self) -> bool {
        matches!(self.get_state(), GeneratorState::Completed | GeneratorState::Failed)
    }
    
    /// Send a value to the generator (implements generator.send())
    pub fn send(&self, value: PyValue) -> GeneratorResult {
        let state = self.get_state();
        
        match state {
            GeneratorState::Created => {
                // First call - value must be None
                if !matches!(value, PyValue::None) {
                    return GeneratorResult::Error(
                        "can't send non-None value to a just-started generator".into()
                    );
                }
                *self.state.lock() = GeneratorState::Running;
                *self.send_value.lock() = Some(value);
                GeneratorResult::NeedExecution
            }
            GeneratorState::Suspended => {
                *self.state.lock() = GeneratorState::Running;
                *self.send_value.lock() = Some(value);
                GeneratorResult::NeedExecution
            }
            GeneratorState::Running => {
                GeneratorResult::Error("generator already executing".into())
            }
            GeneratorState::Completed => {
                GeneratorResult::StopIteration(PyValue::None)
            }
            GeneratorState::Failed => {
                GeneratorResult::Error("generator raised an exception".into())
            }
        }
    }
    
    /// Throw an exception into the generator (implements generator.throw())
    pub fn throw(&self, exc: PyValue) -> GeneratorResult {
        let state = self.get_state();
        
        match state {
            GeneratorState::Created | GeneratorState::Suspended => {
                *self.state.lock() = GeneratorState::Running;
                *self.throw_value.lock() = Some(exc);
                GeneratorResult::NeedExecution
            }
            GeneratorState::Running => {
                GeneratorResult::Error("generator already executing".into())
            }
            GeneratorState::Completed | GeneratorState::Failed => {
                // Re-raise the exception
                GeneratorResult::Error(format!("exception thrown into completed generator"))
            }
        }
    }
    
    /// Close the generator (implements generator.close())
    pub fn close(&self) -> GeneratorResult {
        let state = self.get_state();
        
        match state {
            GeneratorState::Created => {
                *self.state.lock() = GeneratorState::Completed;
                GeneratorResult::Closed
            }
            GeneratorState::Suspended => {
                // Throw GeneratorExit
                *self.state.lock() = GeneratorState::Running;
                *self.throw_value.lock() = Some(PyValue::Str(Arc::from("GeneratorExit")));
                GeneratorResult::NeedExecution
            }
            GeneratorState::Running => {
                GeneratorResult::Error("generator already executing".into())
            }
            GeneratorState::Completed | GeneratorState::Failed => {
                GeneratorResult::Closed
            }
        }
    }
    
    /// Mark the generator as yielded with a value
    pub fn yield_value(&self, _value: PyValue) {
        *self.state.lock() = GeneratorState::Suspended;
    }
    
    /// Mark the generator as completed
    pub fn complete(&self, _value: PyValue) {
        *self.state.lock() = GeneratorState::Completed;
    }
    
    /// Mark the generator as failed
    pub fn fail(&self) {
        *self.state.lock() = GeneratorState::Failed;
    }
    
    /// Take the send value (used by the VM)
    pub fn take_send_value(&self) -> Option<PyValue> {
        self.send_value.lock().take()
    }
    
    /// Take the throw value (used by the VM)
    pub fn take_throw_value(&self) -> Option<PyValue> {
        self.throw_value.lock().take()
    }
    
    /// Get the frame (for execution)
    pub fn get_frame(&self) -> Option<PyFrame> {
        self.frame.lock().take()
    }
    
    /// Set the frame (after yield)
    pub fn set_frame(&self, frame: PyFrame) {
        *self.frame.lock() = Some(frame);
    }
}

/// Result of a generator operation
#[derive(Debug)]
pub enum GeneratorResult {
    /// Generator yielded a value
    Yielded(PyValue),
    /// Generator completed (StopIteration)
    StopIteration(PyValue),
    /// Generator was closed
    Closed,
    /// Generator needs to be executed by the VM
    NeedExecution,
    /// Error occurred
    Error(String),
}

impl std::fmt::Debug for PyGenerator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<generator {} at {:p}>", self.qualname, self)
    }
}

/// Python coroutine object (for async/await)
pub struct PyCoroutine {
    /// Object header
    pub header: PyObjectHeader,
    /// The coroutine function
    pub function: Arc<PyFunction>,
    /// The suspended frame
    pub frame: Mutex<Option<PyFrame>>,
    /// Current state
    pub state: Mutex<CoroutineState>,
    /// The value to send on next iteration
    pub send_value: Mutex<Option<PyValue>>,
    /// Exception to throw on next iteration
    pub throw_value: Mutex<Option<PyValue>>,
    /// Coroutine name
    pub name: String,
    /// Qualified name
    pub qualname: String,
    /// Origin (for debugging)
    pub origin: Option<String>,
}

/// Coroutine state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoroutineState {
    /// Coroutine has not started
    Created,
    /// Coroutine is running
    Running,
    /// Coroutine is suspended (awaiting)
    Suspended,
    /// Coroutine completed
    Completed,
    /// Coroutine raised an exception
    Failed,
}

impl PyCoroutine {
    /// Create a new coroutine
    pub fn new(function: Arc<PyFunction>, frame: PyFrame) -> Self {
        let name = function.name.clone();
        let qualname = function.qualname.clone();
        Self {
            header: PyObjectHeader::new(TypeTag::Coroutine, ObjectFlags::NONE),
            function,
            frame: Mutex::new(Some(frame)),
            state: Mutex::new(CoroutineState::Created),
            send_value: Mutex::new(None),
            throw_value: Mutex::new(None),
            name,
            qualname,
            origin: None,
        }
    }
    
    /// Get the current state
    pub fn get_state(&self) -> CoroutineState {
        *self.state.lock()
    }
    
    /// Check if the coroutine is done
    pub fn is_done(&self) -> bool {
        matches!(self.get_state(), CoroutineState::Completed | CoroutineState::Failed)
    }
    
    /// Send a value to the coroutine
    pub fn send(&self, value: PyValue) -> CoroutineResult {
        let state = self.get_state();
        
        match state {
            CoroutineState::Created => {
                if !matches!(value, PyValue::None) {
                    return CoroutineResult::Error(
                        "can't send non-None value to a just-started coroutine".into()
                    );
                }
                *self.state.lock() = CoroutineState::Running;
                *self.send_value.lock() = Some(value);
                CoroutineResult::NeedExecution
            }
            CoroutineState::Suspended => {
                *self.state.lock() = CoroutineState::Running;
                *self.send_value.lock() = Some(value);
                CoroutineResult::NeedExecution
            }
            CoroutineState::Running => {
                CoroutineResult::Error("coroutine already executing".into())
            }
            CoroutineState::Completed => {
                CoroutineResult::StopIteration(PyValue::None)
            }
            CoroutineState::Failed => {
                CoroutineResult::Error("coroutine raised an exception".into())
            }
        }
    }
    
    /// Throw an exception into the coroutine
    pub fn throw(&self, exc: PyValue) -> CoroutineResult {
        let state = self.get_state();
        
        match state {
            CoroutineState::Created | CoroutineState::Suspended => {
                *self.state.lock() = CoroutineState::Running;
                *self.throw_value.lock() = Some(exc);
                CoroutineResult::NeedExecution
            }
            CoroutineState::Running => {
                CoroutineResult::Error("coroutine already executing".into())
            }
            CoroutineState::Completed | CoroutineState::Failed => {
                CoroutineResult::Error("exception thrown into completed coroutine".into())
            }
        }
    }
    
    /// Close the coroutine
    pub fn close(&self) -> CoroutineResult {
        let state = self.get_state();
        
        match state {
            CoroutineState::Created => {
                *self.state.lock() = CoroutineState::Completed;
                CoroutineResult::Closed
            }
            CoroutineState::Suspended => {
                *self.state.lock() = CoroutineState::Running;
                *self.throw_value.lock() = Some(PyValue::Str(Arc::from("GeneratorExit")));
                CoroutineResult::NeedExecution
            }
            CoroutineState::Running => {
                CoroutineResult::Error("coroutine already executing".into())
            }
            CoroutineState::Completed | CoroutineState::Failed => {
                CoroutineResult::Closed
            }
        }
    }
    
    /// Mark as suspended
    pub fn suspend(&self) {
        *self.state.lock() = CoroutineState::Suspended;
    }
    
    /// Mark as completed
    pub fn complete(&self) {
        *self.state.lock() = CoroutineState::Completed;
    }
    
    /// Mark as failed
    pub fn fail(&self) {
        *self.state.lock() = CoroutineState::Failed;
    }
    
    /// Take the send value
    pub fn take_send_value(&self) -> Option<PyValue> {
        self.send_value.lock().take()
    }
    
    /// Take the throw value
    pub fn take_throw_value(&self) -> Option<PyValue> {
        self.throw_value.lock().take()
    }
    
    /// Get the frame
    pub fn get_frame(&self) -> Option<PyFrame> {
        self.frame.lock().take()
    }
    
    /// Set the frame
    pub fn set_frame(&self, frame: PyFrame) {
        *self.frame.lock() = Some(frame);
    }
}

/// Result of a coroutine operation
#[derive(Debug)]
pub enum CoroutineResult {
    /// Coroutine yielded a value (awaiting)
    Awaiting(PyValue),
    /// Coroutine completed
    StopIteration(PyValue),
    /// Coroutine was closed
    Closed,
    /// Coroutine needs execution
    NeedExecution,
    /// Error occurred
    Error(String),
}

impl std::fmt::Debug for PyCoroutine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<coroutine {} at {:p}>", self.qualname, self)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::pyfunction::{CodeRef, Parameter};
    
    fn make_test_generator_function() -> Arc<PyFunction> {
        let mut func = PyFunction::new(
            "test_gen",
            CodeRef {
                bytecode_offset: 0,
                num_locals: 2,
                stack_size: 4,
                num_args: 0,
                num_kwonly_args: 0,
            },
            vec![],
        );
        func.flags.is_generator = true;
        Arc::new(func)
    }
    
    fn make_test_frame(func: Arc<PyFunction>) -> PyFrame {
        PyFrame::new(func, None)
    }
    
    #[test]
    fn test_generator_creation() {
        let func = make_test_generator_function();
        let frame = make_test_frame(Arc::clone(&func));
        let gen = PyGenerator::new(func, frame);
        
        assert_eq!(gen.get_state(), GeneratorState::Created);
        assert!(!gen.is_exhausted());
    }
    
    #[test]
    fn test_generator_send_initial() {
        let func = make_test_generator_function();
        let frame = make_test_frame(Arc::clone(&func));
        let gen = PyGenerator::new(func, frame);
        
        // First send must be None
        let result = gen.send(PyValue::None);
        assert!(matches!(result, GeneratorResult::NeedExecution));
        assert_eq!(gen.get_state(), GeneratorState::Running);
    }
    
    #[test]
    fn test_generator_send_non_none_initial() {
        let func = make_test_generator_function();
        let frame = make_test_frame(Arc::clone(&func));
        let gen = PyGenerator::new(func, frame);
        
        // First send with non-None should error
        let result = gen.send(PyValue::Int(42));
        assert!(matches!(result, GeneratorResult::Error(_)));
    }
    
    #[test]
    fn test_generator_close() {
        let func = make_test_generator_function();
        let frame = make_test_frame(Arc::clone(&func));
        let gen = PyGenerator::new(func, frame);
        
        // Close a fresh generator
        let result = gen.close();
        assert!(matches!(result, GeneratorResult::Closed));
        assert_eq!(gen.get_state(), GeneratorState::Completed);
    }
    
    #[test]
    fn test_generator_exhausted() {
        let func = make_test_generator_function();
        let frame = make_test_frame(Arc::clone(&func));
        let gen = PyGenerator::new(func, frame);
        
        gen.complete(PyValue::None);
        assert!(gen.is_exhausted());
        
        // Send to exhausted generator should return StopIteration
        let result = gen.send(PyValue::None);
        assert!(matches!(result, GeneratorResult::StopIteration(_)));
    }
    
    #[test]
    fn test_coroutine_creation() {
        let mut func = PyFunction::new(
            "test_coro",
            CodeRef {
                bytecode_offset: 0,
                num_locals: 2,
                stack_size: 4,
                num_args: 0,
                num_kwonly_args: 0,
            },
            vec![],
        );
        func.flags.is_coroutine = true;
        let func = Arc::new(func);
        let frame = make_test_frame(Arc::clone(&func));
        let coro = PyCoroutine::new(func, frame);
        
        assert_eq!(coro.get_state(), CoroutineState::Created);
        assert!(!coro.is_done());
    }
    
    #[test]
    fn test_coroutine_send() {
        let mut func = PyFunction::new(
            "test_coro",
            CodeRef {
                bytecode_offset: 0,
                num_locals: 2,
                stack_size: 4,
                num_args: 0,
                num_kwonly_args: 0,
            },
            vec![],
        );
        func.flags.is_coroutine = true;
        let func = Arc::new(func);
        let frame = make_test_frame(Arc::clone(&func));
        let coro = PyCoroutine::new(func, frame);
        
        let result = coro.send(PyValue::None);
        assert!(matches!(result, CoroutineResult::NeedExecution));
        assert_eq!(coro.get_state(), CoroutineState::Running);
    }
}
