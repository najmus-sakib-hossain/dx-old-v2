# Design Document: DX-Py Production Readiness

## Overview

This design document describes the architecture and implementation approach for completing DX-Py to production-ready status. The design builds upon the existing solid foundation of the parser, VM, and package manager, filling in the critical gaps: source-to-bytecode compilation, JIT code generation, stdlib implementation, and full Python semantics.

The implementation follows a layered architecture where each component has clear responsibilities and well-defined interfaces. The design prioritizes correctness first, then performance, ensuring Python semantics are preserved exactly.

## Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                           DX-Py CLI                                  │
├─────────────────────────────────────────────────────────────────────┤
│  REPL  │  File Executor  │  Package Manager  │  Test Runner         │
├─────────────────────────────────────────────────────────────────────┤
│                        Import System                                 │
├──────────────────┬──────────────────┬───────────────────────────────┤
│   Source Compiler │    Bytecode VM   │      JIT Compiler            │
│   ┌────────────┐ │  ┌────────────┐  │  ┌─────────────────────────┐ │
│   │   Parser   │ │  │ Dispatcher │  │  │  Baseline (Cranelift)   │ │
│   │   (AST)    │ │  │   Frame    │  │  │  Optimizing (Type Spec) │ │
│   │  Compiler  │ │  │   Stack    │  │  │  Deoptimization         │ │
│   └────────────┘ │  └────────────┘  │  └─────────────────────────┘ │
├──────────────────┴──────────────────┴───────────────────────────────┤
│                      Standard Library                                │
│  builtins │ sys │ os │ io │ json │ re │ collections │ itertools    │
├─────────────────────────────────────────────────────────────────────┤
│                      Object System                                   │
│  PyObject │ PyType │ PyDict │ PyList │ PyStr │ Descriptors │ MRO   │
├─────────────────────────────────────────────────────────────────────┤
│                      Memory Management                               │
│  Reference Counting │ Epoch GC │ Weak References │ Finalizers       │
├─────────────────────────────────────────────────────────────────────┤
│                      FFI / C Extension Layer                         │
│  CPython C API │ Buffer Protocol │ GIL Emulation │ NumPy Support    │
└─────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Source Compiler (`dx-py-compiler`)

The source compiler bridges the existing parser to bytecode generation.

```rust
/// Main compiler interface
pub struct SourceCompiler {
    /// Symbol table for name resolution
    symbol_table: SymbolTable,
    /// Bytecode emitter
    emitter: BytecodeEmitter,
    /// Constant pool
    constants: ConstantPool,
    /// Current compilation scope
    scope_stack: Vec<CompilationScope>,
}

impl SourceCompiler {
    /// Compile a Python source file to a code object
    pub fn compile_file(&mut self, path: &Path) -> Result<CodeObject, CompileError>;
    
    /// Compile a single expression (for REPL)
    pub fn compile_expr(&mut self, source: &str) -> Result<CodeObject, CompileError>;
    
    /// Compile a module from AST
    pub fn compile_module(&mut self, ast: &Module) -> Result<CodeObject, CompileError>;
}

/// Symbol table for tracking variable scopes
pub struct SymbolTable {
    scopes: Vec<Scope>,
}

pub struct Scope {
    /// Variable name -> binding info
    symbols: HashMap<String, Symbol>,
    /// Scope type (module, class, function)
    scope_type: ScopeType,
    /// Free variables (closures)
    free_vars: Vec<String>,
    /// Cell variables (captured by nested functions)
    cell_vars: Vec<String>,
}


pub enum Symbol {
    Local { index: u16 },
    Global { name: String },
    Free { index: u16 },
    Cell { index: u16 },
    Builtin { name: String },
}

/// Bytecode emitter
pub struct BytecodeEmitter {
    /// Bytecode buffer
    code: Vec<u8>,
    /// Line number table
    line_table: Vec<(u32, u32)>,
    /// Jump targets for patching
    jump_targets: HashMap<Label, u32>,
    /// Pending jumps to patch
    pending_jumps: Vec<(u32, Label)>,
}

impl BytecodeEmitter {
    pub fn emit(&mut self, opcode: Opcode);
    pub fn emit_arg(&mut self, opcode: Opcode, arg: u16);
    pub fn emit_jump(&mut self, opcode: Opcode, label: Label);
    pub fn define_label(&mut self, label: Label);
    pub fn patch_jumps(&mut self);
}
```

### 2. JIT Compiler (`dx-py-jit`)

The JIT compiler implements tiered compilation using Cranelift.

```rust
/// Baseline JIT compiler using Cranelift
pub struct BaselineCompiler {
    /// Cranelift module
    module: JITModule,
    /// Function builder context
    builder_ctx: FunctionBuilderContext,
    /// Compiled function cache
    cache: DashMap<FunctionId, CompiledCode>,
}

impl BaselineCompiler {
    /// Compile bytecode to native code
    pub fn compile(
        &mut self,
        func_id: FunctionId,
        bytecode: &[u8],
        constants: &[PyValue],
        names: &[String],
    ) -> Result<*const u8, JitError>;
    
    /// Translate a single bytecode instruction to Cranelift IR
    fn translate_instruction(
        &mut self,
        builder: &mut FunctionBuilder,
        opcode: Opcode,
        arg: u16,
        state: &mut TranslationState,
    ) -> Result<(), JitError>;
}

/// Translation state for tracking values during compilation
pub struct TranslationState {
    /// Stack of Cranelift values (mirrors Python stack)
    stack: Vec<Value>,
    /// Local variable slots
    locals: Vec<Variable>,
    /// Current block
    current_block: Block,
}


/// Optimizing JIT with type specialization
pub struct OptimizingCompiler {
    baseline: BaselineCompiler,
    /// Type feedback from profiling
    type_feedback: Arc<TypeFeedback>,
    /// Inline cache manager
    inline_caches: InlineCacheManager,
}

impl OptimizingCompiler {
    /// Compile with type specialization
    pub fn compile_optimized(
        &mut self,
        func_id: FunctionId,
        bytecode: &[u8],
        profile: &FunctionProfile,
    ) -> Result<*const u8, JitError>;
    
    /// Generate specialized code for monomorphic site
    fn specialize_monomorphic(
        &mut self,
        builder: &mut FunctionBuilder,
        observed_type: PyType,
        operation: BinaryOp,
    ) -> Value;
    
    /// Generate inline cache for polymorphic site
    fn generate_inline_cache(
        &mut self,
        builder: &mut FunctionBuilder,
        types: &[PyType],
        operation: BinaryOp,
    ) -> Value;
}

/// Deoptimization support
pub struct DeoptManager {
    /// Deopt points in compiled code
    deopt_points: HashMap<*const u8, DeoptInfo>,
}

pub struct DeoptInfo {
    /// Bytecode offset to resume at
    bytecode_offset: u32,
    /// How to reconstruct locals from registers/stack
    value_locations: Vec<ValueLocation>,
    /// Frame state
    frame_state: FrameState,
}

impl DeoptManager {
    /// Deoptimize and return to interpreter
    pub fn deoptimize(&self, deopt_point: *const u8) -> InterpreterFrame;
}
```

### 3. Import System (`dx-py-modules`)

The import system handles module loading and caching.

```rust
/// Import system implementation
pub struct ImportSystem {
    /// Module cache (sys.modules equivalent)
    modules: DashMap<String, Arc<PyModule>>,
    /// Search paths (sys.path equivalent)
    paths: Vec<PathBuf>,
    /// Finder chain
    finders: Vec<Box<dyn ModuleFinder>>,
    /// Loader registry
    loaders: HashMap<String, Box<dyn ModuleLoader>>,
}

pub trait ModuleFinder: Send + Sync {
    /// Find a module spec for the given name
    fn find_spec(&self, name: &str, path: Option<&[PathBuf]>) -> Option<ModuleSpec>;
}

pub trait ModuleLoader: Send + Sync {
    /// Load a module from its spec
    fn load(&self, spec: &ModuleSpec) -> Result<Arc<PyModule>, ImportError>;
    /// Execute module code in its namespace
    fn exec_module(&self, module: &PyModule) -> Result<(), ImportError>;
}


pub struct ModuleSpec {
    name: String,
    loader: String,
    origin: Option<PathBuf>,
    submodule_search_locations: Option<Vec<PathBuf>>,
    cached: Option<PathBuf>,
    parent: Option<String>,
    has_location: bool,
}

/// Source file finder
pub struct SourceFileFinder {
    paths: Vec<PathBuf>,
}

impl ModuleFinder for SourceFileFinder {
    fn find_spec(&self, name: &str, path: Option<&[PathBuf]>) -> Option<ModuleSpec> {
        let search_paths = path.unwrap_or(&self.paths);
        for base in search_paths {
            // Check for package (directory with __init__.py)
            let pkg_path = base.join(name.replace('.', "/"));
            if pkg_path.join("__init__.py").exists() {
                return Some(ModuleSpec::package(name, pkg_path));
            }
            // Check for module file
            let mod_path = base.join(format!("{}.py", name.replace('.', "/")));
            if mod_path.exists() {
                return Some(ModuleSpec::source_file(name, mod_path));
            }
        }
        None
    }
}
```

### 4. Standard Library Implementation

The stdlib is implemented as a mix of Rust builtins and Python code.

```rust
/// Builtin module registry
pub struct StdlibRegistry {
    /// Rust-implemented modules
    builtin_modules: HashMap<String, Box<dyn BuiltinModule>>,
    /// Python source modules (bundled)
    source_modules: HashMap<String, &'static str>,
}

pub trait BuiltinModule: Send + Sync {
    /// Get module name
    fn name(&self) -> &str;
    /// Initialize module and return its dict
    fn init(&self) -> Arc<PyDict>;
}

/// builtins module implementation
pub struct BuiltinsModule;

impl BuiltinModule for BuiltinsModule {
    fn name(&self) -> &str { "builtins" }
    
    fn init(&self) -> Arc<PyDict> {
        let dict = PyDict::new();
        // Type constructors
        dict.set("int", PyValue::Type(INT_TYPE.clone()));
        dict.set("float", PyValue::Type(FLOAT_TYPE.clone()));
        dict.set("str", PyValue::Type(STR_TYPE.clone()));
        dict.set("bool", PyValue::Type(BOOL_TYPE.clone()));
        dict.set("list", PyValue::Type(LIST_TYPE.clone()));
        dict.set("dict", PyValue::Type(DICT_TYPE.clone()));
        dict.set("tuple", PyValue::Type(TUPLE_TYPE.clone()));
        dict.set("set", PyValue::Type(SET_TYPE.clone()));
        dict.set("frozenset", PyValue::Type(FROZENSET_TYPE.clone()));
        dict.set("bytes", PyValue::Type(BYTES_TYPE.clone()));
        dict.set("bytearray", PyValue::Type(BYTEARRAY_TYPE.clone()));
        
        // Functions
        dict.set("print", builtin_print());
        dict.set("len", builtin_len());
        dict.set("range", builtin_range());
        dict.set("enumerate", builtin_enumerate());
        dict.set("zip", builtin_zip());
        dict.set("map", builtin_map());
        dict.set("filter", builtin_filter());
        dict.set("sorted", builtin_sorted());
        dict.set("reversed", builtin_reversed());
        dict.set("iter", builtin_iter());
        dict.set("next", builtin_next());
        dict.set("open", builtin_open());
        dict.set("input", builtin_input());
        dict.set("repr", builtin_repr());
        dict.set("hash", builtin_hash());
        dict.set("id", builtin_id());
        dict.set("isinstance", builtin_isinstance());
        dict.set("issubclass", builtin_issubclass());
        dict.set("hasattr", builtin_hasattr());
        dict.set("getattr", builtin_getattr());
        dict.set("setattr", builtin_setattr());
        dict.set("delattr", builtin_delattr());
        dict.set("callable", builtin_callable());
        dict.set("dir", builtin_dir());
        dict.set("vars", builtin_vars());
        dict.set("globals", builtin_globals());
        dict.set("locals", builtin_locals());
        dict.set("exec", builtin_exec());
        dict.set("eval", builtin_eval());
        dict.set("compile", builtin_compile());
        // ... and more
        
        Arc::new(dict)
    }
}

```

### 5. Object System

The object system implements Python's data model.

```rust
/// Base object header (all Python objects start with this)
#[repr(C)]
pub struct PyObjectHeader {
    /// Reference count
    refcount: AtomicU64,
    /// Type pointer
    type_ptr: *const PyType,
    /// GC flags
    gc_flags: AtomicU32,
}

/// Type object (metaclass)
pub struct PyType {
    header: PyObjectHeader,
    /// Type name
    name: Arc<str>,
    /// Base classes
    bases: Vec<Arc<PyType>>,
    /// Method Resolution Order
    mro: Vec<Arc<PyType>>,
    /// Type dict (__dict__)
    dict: Arc<PyDict>,
    /// Slots
    slots: TypeSlots,
}

/// Type slots for fast dispatch
pub struct TypeSlots {
    // Object protocol
    pub tp_new: Option<NewFunc>,
    pub tp_init: Option<InitFunc>,
    pub tp_del: Option<DelFunc>,
    pub tp_repr: Option<ReprFunc>,
    pub tp_str: Option<StrFunc>,
    pub tp_hash: Option<HashFunc>,
    pub tp_call: Option<CallFunc>,
    pub tp_getattr: Option<GetAttrFunc>,
    pub tp_setattr: Option<SetAttrFunc>,
    pub tp_delattr: Option<DelAttrFunc>,
    
    // Numeric protocol
    pub tp_add: Option<BinaryFunc>,
    pub tp_sub: Option<BinaryFunc>,
    pub tp_mul: Option<BinaryFunc>,
    pub tp_truediv: Option<BinaryFunc>,
    pub tp_floordiv: Option<BinaryFunc>,
    pub tp_mod: Option<BinaryFunc>,
    pub tp_pow: Option<TernaryFunc>,
    pub tp_neg: Option<UnaryFunc>,
    pub tp_pos: Option<UnaryFunc>,
    pub tp_abs: Option<UnaryFunc>,
    pub tp_bool: Option<BoolFunc>,
    
    // Sequence protocol
    pub tp_len: Option<LenFunc>,
    pub tp_getitem: Option<GetItemFunc>,
    pub tp_setitem: Option<SetItemFunc>,
    pub tp_delitem: Option<DelItemFunc>,
    pub tp_contains: Option<ContainsFunc>,
    pub tp_iter: Option<IterFunc>,
    pub tp_next: Option<NextFunc>,
    
    // Mapping protocol
    pub tp_keys: Option<KeysFunc>,
    pub tp_values: Option<ValuesFunc>,
    pub tp_items: Option<ItemsFunc>,
    
    // Comparison
    pub tp_richcompare: Option<RichCompareFunc>,
    
    // Descriptor protocol
    pub tp_get: Option<DescrGetFunc>,
    pub tp_set: Option<DescrSetFunc>,
}

/// Descriptor protocol implementation
pub fn resolve_attribute(obj: &PyObject, name: &str) -> Result<PyValue, AttributeError> {
    let obj_type = obj.get_type();
    
    // 1. Check type dict for data descriptor
    if let Some(descr) = obj_type.lookup_mro(name) {
        if let Some(get) = descr.get_type().slots.tp_get {
            if descr.get_type().slots.tp_set.is_some() {
                // Data descriptor takes precedence
                return get(&descr, Some(obj), obj_type);
            }
        }
    }
    
    // 2. Check instance dict
    if let Some(instance_dict) = obj.get_dict() {
        if let Some(value) = instance_dict.get(name) {
            return Ok(value);
        }
    }
    
    // 3. Check type dict for non-data descriptor or plain attribute
    if let Some(descr) = obj_type.lookup_mro(name) {
        if let Some(get) = descr.get_type().slots.tp_get {
            return get(&descr, Some(obj), obj_type);
        }
        return Ok(descr);
    }
    
    Err(AttributeError::new(format!(
        "'{}' object has no attribute '{}'",
        obj_type.name, name
    )))
}


/// MRO computation using C3 linearization
pub fn compute_mro(cls: &PyType) -> Result<Vec<Arc<PyType>>, TypeError> {
    fn merge(seqs: &mut Vec<Vec<Arc<PyType>>>) -> Result<Vec<Arc<PyType>>, TypeError> {
        let mut result = Vec::new();
        loop {
            // Remove empty sequences
            seqs.retain(|s| !s.is_empty());
            if seqs.is_empty() {
                return Ok(result);
            }
            
            // Find a good head
            let mut found = None;
            for seq in seqs.iter() {
                let head = &seq[0];
                // Check if head appears in tail of any sequence
                let in_tail = seqs.iter().any(|s| s[1..].contains(head));
                if !in_tail {
                    found = Some(head.clone());
                    break;
                }
            }
            
            let head = found.ok_or_else(|| {
                TypeError::new("Cannot create a consistent MRO")
            })?;
            
            result.push(head.clone());
            
            // Remove head from all sequences
            for seq in seqs.iter_mut() {
                if !seq.is_empty() && Arc::ptr_eq(&seq[0], &head) {
                    seq.remove(0);
                }
            }
        }
    }
    
    let mut seqs = vec![vec![Arc::new(cls.clone())]];
    for base in &cls.bases {
        seqs.push(base.mro.clone());
    }
    seqs.push(cls.bases.clone());
    
    merge(&mut seqs)
}
```

### 6. Generator and Coroutine Implementation

```rust
/// Generator object
pub struct PyGenerator {
    header: PyObjectHeader,
    /// Generator frame (suspended state)
    frame: Option<Box<PyFrame>>,
    /// Generator state
    state: GeneratorState,
    /// Code object
    code: Arc<CodeObject>,
    /// Yielded value
    yielded: Option<PyValue>,
}

pub enum GeneratorState {
    Created,
    Suspended,
    Running,
    Completed,
}

impl PyGenerator {
    /// Send a value into the generator
    pub fn send(&mut self, value: PyValue) -> Result<GeneratorResult, PyException> {
        match self.state {
            GeneratorState::Created => {
                if !value.is_none() {
                    return Err(TypeError::new(
                        "can't send non-None value to a just-started generator"
                    ).into());
                }
                self.resume(value)
            }
            GeneratorState::Suspended => self.resume(value),
            GeneratorState::Running => {
                Err(ValueError::new("generator already executing").into())
            }
            GeneratorState::Completed => {
                Err(StopIteration::new(PyValue::None).into())
            }
        }
    }
    
    fn resume(&mut self, send_value: PyValue) -> Result<GeneratorResult, PyException> {
        self.state = GeneratorState::Running;
        let frame = self.frame.take().unwrap();
        
        // Push send value onto stack (for yield expression result)
        if !send_value.is_none() {
            frame.push(send_value);
        }
        
        // Execute until yield or return
        match execute_frame(frame) {
            FrameResult::Yield(value, frame) => {
                self.frame = Some(frame);
                self.state = GeneratorState::Suspended;
                Ok(GeneratorResult::Yielded(value))
            }
            FrameResult::Return(value) => {
                self.state = GeneratorState::Completed;
                Err(StopIteration::new(value).into())
            }
            FrameResult::Exception(exc) => {
                self.state = GeneratorState::Completed;
                Err(exc)
            }
        }
    }
}


/// Coroutine object (async def)
pub struct PyCoroutine {
    header: PyObjectHeader,
    /// Coroutine frame
    frame: Option<Box<PyFrame>>,
    /// Coroutine state
    state: CoroutineState,
    /// Awaited object
    awaiting: Option<PyValue>,
}

pub enum CoroutineState {
    Created,
    Suspended,
    Running,
    Completed,
}

impl PyCoroutine {
    /// Send a value into the coroutine
    pub fn send(&mut self, value: PyValue) -> Result<CoroutineResult, PyException> {
        // Similar to generator but handles await
        match self.state {
            CoroutineState::Suspended => {
                if let Some(awaiting) = self.awaiting.take() {
                    // Forward to awaited object
                    if let Some(coro) = awaiting.as_coroutine() {
                        match coro.send(value)? {
                            CoroutineResult::Yielded(v) => {
                                self.awaiting = Some(awaiting);
                                return Ok(CoroutineResult::Yielded(v));
                            }
                            CoroutineResult::Returned(v) => {
                                // Awaited coroutine completed, resume this one
                                return self.resume(v);
                            }
                        }
                    }
                }
                self.resume(value)
            }
            _ => self.resume(value),
        }
    }
}

/// Asyncio event loop integration
pub struct EventLoop {
    /// Ready queue of tasks
    ready: VecDeque<Task>,
    /// Tasks waiting on I/O
    waiting: HashMap<RawFd, Task>,
    /// I/O reactor
    reactor: Reactor,
}

impl EventLoop {
    pub fn run_until_complete(&mut self, coro: PyCoroutine) -> Result<PyValue, PyException> {
        let task = Task::new(coro);
        self.ready.push_back(task);
        
        loop {
            // Run ready tasks
            while let Some(mut task) = self.ready.pop_front() {
                match task.step() {
                    TaskResult::Pending(awaitable) => {
                        // Task is waiting on something
                        self.schedule_awaitable(task, awaitable);
                    }
                    TaskResult::Done(result) => {
                        if task.is_main {
                            return result;
                        }
                    }
                }
            }
            
            // Poll I/O
            self.reactor.poll(&mut self.waiting, &mut self.ready)?;
        }
    }
}
```

### 7. FFI / C Extension Layer

```rust
/// CPython C API compatibility layer
#[repr(C)]
pub struct PyObject_C {
    ob_refcnt: isize,
    ob_type: *mut PyTypeObject_C,
}

#[repr(C)]
pub struct PyTypeObject_C {
    ob_base: PyObject_C,
    tp_name: *const c_char,
    tp_basicsize: isize,
    tp_itemsize: isize,
    tp_dealloc: Option<destructor>,
    tp_repr: Option<reprfunc>,
    tp_as_number: *mut PyNumberMethods,
    tp_as_sequence: *mut PySequenceMethods,
    tp_as_mapping: *mut PyMappingMethods,
    tp_hash: Option<hashfunc>,
    tp_call: Option<ternaryfunc>,
    tp_str: Option<reprfunc>,
    tp_getattro: Option<getattrofunc>,
    tp_setattro: Option<setattrofunc>,
    tp_as_buffer: *mut PyBufferProcs,
    tp_flags: c_ulong,
    tp_doc: *const c_char,
    // ... more fields
}


/// Buffer protocol for NumPy compatibility
#[repr(C)]
pub struct Py_buffer {
    buf: *mut c_void,
    obj: *mut PyObject_C,
    len: isize,
    itemsize: isize,
    readonly: c_int,
    ndim: c_int,
    format: *mut c_char,
    shape: *mut isize,
    strides: *mut isize,
    suboffsets: *mut isize,
    internal: *mut c_void,
}

/// Extension module loader
pub struct ExtensionLoader {
    /// Loaded extension handles
    handles: HashMap<String, Library>,
}

impl ExtensionLoader {
    /// Load a C extension module
    pub fn load(&mut self, path: &Path) -> Result<Arc<PyModule>, ImportError> {
        let lib = unsafe { Library::new(path) }
            .map_err(|e| ImportError::new(format!("Failed to load {}: {}", path.display(), e)))?;
        
        // Find PyInit_<modname> function
        let mod_name = path.file_stem().unwrap().to_str().unwrap();
        let init_name = format!("PyInit_{}", mod_name);
        
        let init_func: Symbol<unsafe extern "C" fn() -> *mut PyObject_C> = unsafe {
            lib.get(init_name.as_bytes())
        }.map_err(|_| ImportError::new(format!("No {} function found", init_name)))?;
        
        // Call init function
        let module_ptr = unsafe { init_func() };
        if module_ptr.is_null() {
            return Err(ImportError::new("Module init returned NULL"));
        }
        
        // Convert C module to Rust module
        let module = unsafe { PyModule::from_c_ptr(module_ptr) };
        
        self.handles.insert(mod_name.to_string(), lib);
        Ok(module)
    }
}

/// GIL emulation for thread safety
pub struct GilState {
    /// Current holder thread
    holder: AtomicU64,
    /// Lock
    lock: Mutex<()>,
    /// Condition variable for waiting
    cond: Condvar,
}

impl GilState {
    pub fn acquire(&self) -> GilGuard {
        let thread_id = current_thread_id();
        let _guard = self.lock.lock().unwrap();
        
        while self.holder.load(Ordering::Acquire) != 0 
            && self.holder.load(Ordering::Acquire) != thread_id {
            // Wait for GIL release
            self.cond.wait(&mut _guard).unwrap();
        }
        
        self.holder.store(thread_id, Ordering::Release);
        GilGuard { state: self }
    }
    
    pub fn release(&self) {
        self.holder.store(0, Ordering::Release);
        self.cond.notify_one();
    }
}
```

## Data Models

### Bytecode Format (DPB)

```
┌─────────────────────────────────────────────────────────────┐
│                      DPB Header (64 bytes)                   │
├─────────────────────────────────────────────────────────────┤
│ Magic: "DPB\x00" (4 bytes)                                  │
│ Version: u16                                                 │
│ Flags: u16                                                   │
│ Python Version: u32 (3.12 = 0x030C0000)                     │
│ Timestamp: u64                                               │
│ Source Hash: [u8; 32] (SHA-256)                             │
│ Code Object Offset: u32                                      │
│ Constant Pool Offset: u32                                    │
│ Name Table Offset: u32                                       │
│ Reserved: [u8; 8]                                            │
├─────────────────────────────────────────────────────────────┤
│                    Code Object Section                       │
├─────────────────────────────────────────────────────────────┤
│ Bytecode Length: u32                                         │
│ Bytecode: [u8; ...]                                          │
│ Line Number Table Length: u32                                │
│ Line Number Table: [(u32, u32); ...]                         │
│ Exception Table Length: u32                                  │
│ Exception Table: [ExceptionEntry; ...]                       │
│ Num Locals: u16                                              │
│ Num Args: u16                                                │
│ Num KwOnly Args: u16                                         │
│ Stack Size: u16                                              │
│ Flags: u32                                                   │
├─────────────────────────────────────────────────────────────┤
│                    Constant Pool Section                     │
├─────────────────────────────────────────────────────────────┤
│ Num Constants: u32                                           │
│ Constants: [Constant; ...]                                   │
│   - Type Tag: u8                                             │
│   - Data: varies by type                                     │
├─────────────────────────────────────────────────────────────┤
│                    Name Table Section                        │
├─────────────────────────────────────────────────────────────┤
│ Num Names: u32                                               │
│ Names: [String; ...]                                         │
│   - Length: u16                                              │
│   - UTF-8 Data: [u8; length]                                 │
└─────────────────────────────────────────────────────────────┘
```


## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Compilation Round-Trip

*For any* valid Python source code, compiling to bytecode and then executing SHALL produce the same observable behavior as CPython 3.12+.

**Validates: Requirements 1.1, 1.3, 1.4**

### Property 2: Parser Round-Trip

*For any* valid Python AST, printing to source and then parsing SHALL produce an equivalent AST.

**Validates: Requirements 1.2, 1.9**

### Property 3: Bytecode Validity

*For any* valid Python AST, the generated bytecode SHALL be structurally valid (correct opcodes, valid jump targets, balanced stack operations).

**Validates: Requirements 1.3, 1.6, 1.7, 1.8**

### Property 4: Error Reporting Completeness

*For any* Python source with syntax errors, the compiler SHALL report an error containing the line number where the error occurred.

**Validates: Requirements 1.5**

### Property 5: JIT Semantic Preservation

*For any* function and any valid inputs, executing via JIT-compiled code SHALL produce identical results to interpreter execution.

**Validates: Requirements 2.6, 2.7, 2.8**

### Property 6: JIT Tier Promotion

*For any* function called N times where N >= tier threshold, the JIT SHALL compile the function to the appropriate tier.

**Validates: Requirements 2.1, 3.1**

### Property 7: JIT Fallback Correctness

*For any* JIT compilation failure, the runtime SHALL continue executing correctly via the interpreter.

**Validates: Requirements 2.5**

### Property 8: Deoptimization Correctness

*For any* type guard failure in optimized code, deoptimizing and continuing in the interpreter SHALL produce correct results.

**Validates: Requirements 3.4, 3.5**

### Property 9: Stdlib Function Equivalence

*For any* stdlib function and any valid inputs, the DX-Py implementation SHALL produce identical results to CPython 3.12+.

**Validates: Requirements 4.1-4.13**

### Property 10: Import Caching

*For any* module imported multiple times, the import system SHALL return the same module object.

**Validates: Requirements 5.7**

### Property 11: Import Resolution

*For any* valid import statement and module on sys.path, the import system SHALL successfully load the module.

**Validates: Requirements 5.1, 5.2, 5.3, 5.4, 5.5, 5.6**

### Property 12: Exception Traceback Completeness

*For any* raised exception, the traceback SHALL contain the file path, line number, and function name for each frame.

**Validates: Requirements 6.1, 6.2, 6.6**

### Property 13: Finally Guarantee

*For any* try/finally block, the finally clause SHALL execute regardless of whether an exception was raised.

**Validates: Requirements 6.4**

### Property 14: Exception Chaining

*For any* `raise X from Y` statement, the raised exception SHALL have `__cause__` set to Y.

**Validates: Requirements 6.5**

### Property 15: MRO C3 Linearization

*For any* class hierarchy, the computed MRO SHALL satisfy the C3 linearization algorithm.

**Validates: Requirements 7.1, 7.9**

### Property 16: Descriptor Protocol

*For any* attribute access on an object, the runtime SHALL follow the descriptor protocol (data descriptor > instance dict > non-data descriptor).

**Validates: Requirements 7.3**

### Property 17: Method Binding

*For any* method call, `self` SHALL be bound to the instance, `cls` for classmethods, and nothing for staticmethods.

**Validates: Requirements 7.4, 7.7, 7.8**

### Property 18: Generator Protocol

*For any* generator function, calling it SHALL return a generator object, and iterating SHALL yield values in order until StopIteration.

**Validates: Requirements 8.1, 8.2, 8.3, 8.4**

### Property 19: Coroutine Protocol

*For any* async function, calling it SHALL return a coroutine object, and awaiting SHALL suspend until completion.

**Validates: Requirements 8.5, 8.6, 8.7, 8.8**

### Property 20: Reference Counting Correctness

*For any* object with no references, the GC SHALL deallocate it and call `__del__` if defined.

**Validates: Requirements 9.1, 9.4**

### Property 21: Cycle Collection

*For any* reference cycle with no external references, the GC SHALL eventually collect all objects in the cycle.

**Validates: Requirements 9.2**

### Property 22: Context Manager Cleanup

*For any* context manager, `__exit__` SHALL be called even if an exception is raised in the with block.

**Validates: Requirements 9.6**

### Property 23: Buffer Protocol Correctness

*For any* object implementing the buffer protocol, the buffer data SHALL be accessible without copying.

**Validates: Requirements 10.4**

## Error Handling

### Compilation Errors

```rust
pub enum CompileError {
    /// Syntax error in source
    SyntaxError {
        message: String,
        file: PathBuf,
        line: u32,
        column: u32,
        source_line: String,
    },
    /// Name resolution error
    NameError {
        name: String,
        file: PathBuf,
        line: u32,
    },
    /// Invalid bytecode generation
    CodeGenError {
        message: String,
        ast_node: String,
    },
}

impl CompileError {
    pub fn format(&self) -> String {
        match self {
            CompileError::SyntaxError { message, file, line, column, source_line } => {
                format!(
                    "  File \"{}\", line {}\n    {}\n    {}^\nSyntaxError: {}",
                    file.display(), line, source_line,
                    " ".repeat(*column as usize), message
                )
            }
            // ...
        }
    }
}
```


### JIT Errors

```rust
pub enum JitError {
    /// Unsupported bytecode instruction
    UnsupportedOpcode(Opcode),
    /// Cranelift compilation failed
    CraneliftError(String),
    /// Code generation limit exceeded
    CodeTooLarge { size: usize, limit: usize },
    /// Deoptimization required
    DeoptRequired { reason: String, bytecode_offset: u32 },
}

impl JitError {
    /// Check if this error should trigger fallback to interpreter
    pub fn should_fallback(&self) -> bool {
        matches!(self, 
            JitError::UnsupportedOpcode(_) | 
            JitError::CodeTooLarge { .. }
        )
    }
}
```

### Runtime Errors

```rust
pub enum RuntimeError {
    /// Python exception raised
    Exception(PyException),
    /// Internal runtime error (bug)
    InternalError(String),
    /// Out of memory
    MemoryError,
    /// Stack overflow
    StackOverflow,
    /// Recursion limit exceeded
    RecursionError { depth: usize, limit: usize },
}

impl RuntimeError {
    /// Convert to Python exception for user code
    pub fn to_exception(&self) -> PyException {
        match self {
            RuntimeError::Exception(e) => e.clone(),
            RuntimeError::InternalError(msg) => {
                PyException::new("SystemError", msg.clone())
            }
            RuntimeError::MemoryError => {
                PyException::new("MemoryError", "out of memory".into())
            }
            RuntimeError::StackOverflow => {
                PyException::new("RecursionError", "maximum recursion depth exceeded".into())
            }
            RuntimeError::RecursionError { depth, limit } => {
                PyException::new("RecursionError", 
                    format!("maximum recursion depth exceeded ({} > {})", depth, limit))
            }
        }
    }
}
```

### Import Errors

```rust
pub enum ImportError {
    /// Module not found
    ModuleNotFound { name: String, searched: Vec<PathBuf> },
    /// Circular import detected
    CircularImport { chain: Vec<String> },
    /// Failed to execute module
    ExecutionError { name: String, cause: Box<PyException> },
    /// Invalid module format
    InvalidModule { path: PathBuf, reason: String },
    /// C extension load failed
    ExtensionLoadError { path: PathBuf, reason: String },
}

impl ImportError {
    pub fn to_exception(&self) -> PyException {
        match self {
            ImportError::ModuleNotFound { name, searched } => {
                let msg = format!(
                    "No module named '{}'\nSearched in:\n{}",
                    name,
                    searched.iter().map(|p| format!("  - {}", p.display())).collect::<Vec<_>>().join("\n")
                );
                PyException::new("ModuleNotFoundError", msg)
            }
            ImportError::CircularImport { chain } => {
                PyException::new("ImportError", 
                    format!("circular import: {}", chain.join(" -> ")))
            }
            // ...
        }
    }
}
```

## Testing Strategy

### Unit Tests

Unit tests verify specific examples and edge cases:

- **Compiler tests**: Verify specific Python constructs compile correctly
- **JIT tests**: Verify specific bytecode sequences translate to correct IR
- **Stdlib tests**: Verify specific function behaviors match CPython
- **Import tests**: Verify specific import scenarios work correctly

### Property-Based Tests

Property-based tests verify universal properties across all inputs using `proptest`:

```rust
// Example: Parser round-trip property
proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]
    
    /// Feature: dx-py-production-ready, Property 2: Parser Round-Trip
    /// Validates: Requirements 1.2, 1.9
    #[test]
    fn prop_parser_roundtrip(ast in arb_valid_ast()) {
        let source = print_ast(&ast);
        let parsed = parse(&source).unwrap();
        prop_assert!(ast_equivalent(&ast, &parsed));
    }
}

// Example: JIT semantic preservation
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    
    /// Feature: dx-py-production-ready, Property 5: JIT Semantic Preservation
    /// Validates: Requirements 2.6, 2.7, 2.8
    #[test]
    fn prop_jit_semantic_preservation(
        func in arb_simple_function(),
        args in arb_function_args()
    ) {
        let bytecode = compile(&func).unwrap();
        
        // Execute via interpreter
        let interp_result = interpret(&bytecode, &args);
        
        // Force JIT compilation
        for _ in 0..100 {
            interpret(&bytecode, &args);
        }
        
        // Execute via JIT
        let jit_result = execute_jit(&bytecode, &args);
        
        prop_assert_eq!(interp_result, jit_result);
    }
}

// Example: MRO C3 linearization
proptest! {
    /// Feature: dx-py-production-ready, Property 15: MRO C3 Linearization
    /// Validates: Requirements 7.1, 7.9
    #[test]
    fn prop_mro_c3_linearization(hierarchy in arb_class_hierarchy()) {
        let mro = compute_mro(&hierarchy.leaf_class).unwrap();
        
        // Verify C3 properties:
        // 1. Class comes before its parents
        for (i, cls) in mro.iter().enumerate() {
            for parent in &cls.bases {
                let parent_idx = mro.iter().position(|c| Arc::ptr_eq(c, parent));
                prop_assert!(parent_idx.map(|j| i < j).unwrap_or(true));
            }
        }
        
        // 2. Order respects base class order
        for cls in &mro {
            let base_indices: Vec<_> = cls.bases.iter()
                .filter_map(|b| mro.iter().position(|c| Arc::ptr_eq(c, b)))
                .collect();
            prop_assert!(base_indices.windows(2).all(|w| w[0] < w[1]));
        }
    }
}
```

### Integration Tests

Integration tests verify end-to-end behavior:

```rust
#[test]
fn test_run_python_file() {
    let source = r#"
def fib(n):
    if n <= 1:
        return n
    return fib(n-1) + fib(n-2)

result = fib(10)
assert result == 55
"#;
    
    let result = run_python_source(source);
    assert!(result.is_ok());
}

#[test]
fn test_import_and_use_module() {
    // Create a temporary module
    let module_source = "def greet(name): return f'Hello, {name}!'";
    let temp_dir = tempdir().unwrap();
    std::fs::write(temp_dir.path().join("greeting.py"), module_source).unwrap();
    
    let main_source = r#"
import greeting
result = greeting.greet("World")
assert result == "Hello, World!"
"#;
    
    let result = run_python_source_with_path(main_source, &[temp_dir.path()]);
    assert!(result.is_ok());
}
```

### CPython Compatibility Tests

Run a subset of CPython's test suite to verify compatibility:

```rust
#[test]
#[ignore] // Run with --ignored for full compatibility testing
fn test_cpython_test_suite() {
    let test_files = [
        "test_int.py",
        "test_float.py",
        "test_str.py",
        "test_list.py",
        "test_dict.py",
        "test_set.py",
        "test_tuple.py",
        "test_bool.py",
        "test_none.py",
        "test_iter.py",
        "test_generators.py",
        "test_functools.py",
        "test_itertools.py",
        "test_collections.py",
        "test_json.py",
        "test_re.py",
        "test_os.py",
        "test_io.py",
        "test_pathlib.py",
    ];
    
    for test_file in &test_files {
        let result = run_cpython_test(test_file);
        assert!(result.is_ok(), "Failed: {}", test_file);
    }
}
```

### Property Test Configuration

- Minimum 100 iterations per property test
- Use `proptest` crate for Rust property testing
- Each test tagged with feature name and property number
- Generators constrained to valid input space
