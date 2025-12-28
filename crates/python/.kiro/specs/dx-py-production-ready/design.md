# Design Document: DX-Py Production Ready

## Overview

This design document describes the architecture and implementation approach for making DX-Py a production-ready Python ecosystem replacement. The design builds upon the existing codebase while completing missing functionality and ensuring full compatibility with the Python ecosystem.

## Architecture

DX-Py follows a modular architecture with five main components that can be used independently or together:

```
┌─────────────────────────────────────────────────────────────────────────┐
│                              DX-Py CLI                                   │
│  (dx-py init | add | install | run | test | build | publish)            │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌─────────────┐ │
│  │   Runtime    │  │   Package    │  │    Test      │  │   Project   │ │
│  │              │  │   Manager    │  │    Runner    │  │   Manager   │ │
│  │  - Parser    │  │  - Resolver  │  │  - Discovery │  │  - Venv     │ │
│  │  - VM        │  │  - Installer │  │  - Executor  │  │  - Python   │ │
│  │  - JIT       │  │  - Builder   │  │  - Fixtures  │  │  - Workspace│ │
│  │  - GC        │  │  - PyPI      │  │  - Coverage  │  │  - Tools    │ │
│  └──────────────┘  └──────────────┘  └──────────────┘  └─────────────┘ │
│                                                                          │
├─────────────────────────────────────────────────────────────────────────┤
│                        Compatibility Layer                               │
│  (pyproject.toml | lock files | markers | wheels | pip compat)          │
└─────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces


### Component 1: Runtime (dx-py-runtime)

The runtime is responsible for parsing and executing Python code.

#### 1.1 Parser Completion

**Current State:** Parser exists but has incomplete match statement support and truncated expression parsing.

**Design:**

```rust
// crates/runtime/dx-py-parser/src/parser.rs

/// Complete match statement parsing
impl Parser {
    fn parse_match(&mut self) -> ParseResult<Statement> {
        let location = self.location();
        self.expect(&TokenKind::Match)?;
        let subject = self.parse_expression()?;
        self.expect(&TokenKind::Colon)?;
        self.expect(&TokenKind::Newline)?;
        self.expect(&TokenKind::Indent)?;
        
        let mut cases = Vec::new();
        while self.check(&TokenKind::Case)? {
            cases.push(self.parse_match_case()?);
        }
        
        self.expect(&TokenKind::Dedent)?;
        Ok(Statement::Match { subject, cases, location })
    }
    
    fn parse_match_case(&mut self) -> ParseResult<MatchCase> {
        self.expect(&TokenKind::Case)?;
        let pattern = self.parse_pattern()?;
        let guard = if self.consume(&TokenKind::If)? {
            Some(self.parse_expression()?)
        } else {
            None
        };
        self.expect(&TokenKind::Colon)?;
        let body = self.parse_block()?;
        Ok(MatchCase { pattern, guard, body })
    }
    
    fn parse_pattern(&mut self) -> ParseResult<Pattern> {
        // Handle all pattern types: literal, capture, wildcard, class, sequence, mapping, or
        match self.peek()?.kind {
            TokenKind::Underscore => self.parse_wildcard_pattern(),
            TokenKind::Integer(_) | TokenKind::String(_) => self.parse_literal_pattern(),
            TokenKind::LeftBracket => self.parse_sequence_pattern(),
            TokenKind::LeftBrace => self.parse_mapping_pattern(),
            TokenKind::Identifier(_) => self.parse_capture_or_class_pattern(),
            _ => Err(ParseError::invalid_syntax(self.location(), "invalid pattern"))
        }
    }
}
```

**AST Extensions:**

```rust
// crates/runtime/dx-py-parser/src/ast.rs

#[derive(Debug, Clone)]
pub struct MatchCase {
    pub pattern: Pattern,
    pub guard: Option<Expression>,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub enum Pattern {
    Wildcard { location: Location },
    Capture { name: String, location: Location },
    Literal { value: Expression, location: Location },
    Sequence { patterns: Vec<Pattern>, location: Location },
    Mapping { keys: Vec<Expression>, patterns: Vec<Pattern>, location: Location },
    Class { cls: Expression, patterns: Vec<Pattern>, kw_patterns: Vec<(String, Pattern)>, location: Location },
    Or { patterns: Vec<Pattern>, location: Location },
    As { pattern: Box<Pattern>, name: String, location: Location },
}
```

#### 1.2 VM Completion

**Current State:** VM has stub for function calls returning "not yet implemented".

**Design:**

```rust
// crates/runtime/dx-py-interpreter/src/vm.rs

impl VirtualMachine {
    /// Execute a function call with full frame management
    pub fn call_function(
        &mut self,
        func: &PyFunction,
        args: &[PyValue],
        kwargs: Option<&HashMap<String, PyValue>>,
    ) -> InterpreterResult<PyValue> {
        // 1. Create new frame
        let frame = PyFrame::new(
            func.code.clone(),
            self.globals.clone(),
            func.closure.clone(),
        );
        
        // 2. Bind arguments to local variables
        self.bind_arguments(&frame, func, args, kwargs)?;
        
        // 3. Push frame onto call stack
        let prev_frame = self.current_frame.replace(Arc::new(frame));
        
        // 4. Execute bytecode
        let result = self.execute_frame()?;
        
        // 5. Pop frame and restore previous
        self.current_frame = prev_frame;
        
        Ok(result)
    }
    
    fn bind_arguments(
        &self,
        frame: &PyFrame,
        func: &PyFunction,
        args: &[PyValue],
        kwargs: Option<&HashMap<String, PyValue>>,
    ) -> InterpreterResult<()> {
        let params = &func.code.params;
        let mut arg_idx = 0;
        
        // Positional arguments
        for param in &params.args {
            if arg_idx < args.len() {
                frame.set_local(&param.name, args[arg_idx].clone());
                arg_idx += 1;
            } else if let Some(default) = params.defaults.get(&param.name) {
                frame.set_local(&param.name, default.clone());
            } else {
                return Err(InterpreterError::TypeError(
                    format!("missing required argument: {}", param.name)
                ));
            }
        }
        
        // *args
        if let Some(ref vararg) = params.vararg {
            let rest: Vec<PyValue> = args[arg_idx..].to_vec();
            frame.set_local(&vararg.name, PyValue::Tuple(Arc::new(rest)));
        }
        
        // **kwargs
        if let Some(ref kwarg) = params.kwarg {
            let kw_dict = kwargs.cloned().unwrap_or_default();
            frame.set_local(&kwarg.name, PyValue::Dict(Arc::new(PyDict::from(kw_dict))));
        }
        
        Ok(())
    }
    
    fn execute_frame(&mut self) -> InterpreterResult<PyValue> {
        let frame = self.current_frame.as_ref().unwrap();
        let code = &frame.code;
        
        loop {
            let opcode = code.bytecode[frame.ip()];
            frame.advance_ip();
            
            match opcode {
                Opcode::LoadConst(idx) => {
                    let value = code.constants[idx].clone();
                    frame.push(value);
                }
                Opcode::LoadName(idx) => {
                    let name = &code.names[idx];
                    let value = self.lookup_name(name)?;
                    frame.push(value);
                }
                Opcode::StoreName(idx) => {
                    let name = &code.names[idx];
                    let value = frame.pop()?;
                    frame.set_local(name, value);
                }
                Opcode::CallFunction(argc) => {
                    let args = frame.pop_n(argc)?;
                    let func = frame.pop()?;
                    let result = self.call_value(&func, &args)?;
                    frame.push(result);
                }
                Opcode::Return => {
                    return Ok(frame.pop().unwrap_or(PyValue::None));
                }
                // ... implement all 150+ opcodes
                _ => return Err(InterpreterError::UnimplementedOpcode(opcode)),
            }
        }
    }
}
```

#### 1.3 Generator and Async Support

```rust
// crates/runtime/dx-py-core/src/generator.rs

pub struct PyGenerator {
    frame: Arc<PyFrame>,
    state: GeneratorState,
}

pub enum GeneratorState {
    Created,
    Running,
    Suspended,
    Completed,
}

impl PyGenerator {
    pub fn send(&mut self, value: PyValue) -> InterpreterResult<GeneratorYield> {
        match self.state {
            GeneratorState::Completed => {
                Err(InterpreterError::StopIteration(PyValue::None))
            }
            GeneratorState::Running => {
                Err(InterpreterError::ValueError("generator already running".into()))
            }
            _ => {
                self.state = GeneratorState::Running;
                self.frame.push(value);
                
                match self.execute_until_yield() {
                    Ok(yielded) => {
                        self.state = GeneratorState::Suspended;
                        Ok(GeneratorYield::Yielded(yielded))
                    }
                    Err(InterpreterError::StopIteration(result)) => {
                        self.state = GeneratorState::Completed;
                        Ok(GeneratorYield::Returned(result))
                    }
                    Err(e) => {
                        self.state = GeneratorState::Completed;
                        Err(e)
                    }
                }
            }
        }
    }
}

// Coroutine for async/await
pub struct PyCoroutine {
    generator: PyGenerator,
    awaited: Option<Box<dyn Future<Output = PyValue>>>,
}
```

#### 1.4 C Extension Compatibility Layer

```rust
// crates/runtime/dx-py-ffi/src/cpython_compat.rs

/// C API compatibility layer
#[repr(C)]
pub struct PyObject {
    pub ob_refcnt: AtomicI64,
    pub ob_type: *mut PyTypeObject,
}

/// Implement core PyObject_* functions
#[no_mangle]
pub extern "C" fn PyObject_GetAttr(obj: *mut PyObject, name: *mut PyObject) -> *mut PyObject {
    // Convert to internal representation
    let obj_ref = unsafe { PyValue::from_raw(obj) };
    let name_ref = unsafe { PyValue::from_raw(name) };
    
    match obj_ref.getattr(&name_ref.as_str()) {
        Ok(result) => result.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn PyObject_SetAttr(obj: *mut PyObject, name: *mut PyObject, value: *mut PyObject) -> c_int {
    // Implementation
}

// Buffer protocol
#[no_mangle]
pub extern "C" fn PyObject_GetBuffer(obj: *mut PyObject, view: *mut Py_buffer, flags: c_int) -> c_int {
    // Zero-copy buffer access for NumPy compatibility
}
```


### Component 2: Package Manager (dx-py-package-manager)

#### 2.1 Full PubGrub Resolver

**Current State:** Simplified resolver without backtracking.

**Design:**

```rust
// crates/package-manager/dx-py-package-manager/src/resolver/pubgrub.rs

use pubgrub::{
    solver::{Dependencies, DependencyProvider},
    range::Range,
    version::Version,
};

/// Full PubGrub implementation with backtracking
pub struct PubGrubResolver<P: VersionProvider> {
    provider: P,
    root_package: String,
}

impl<P: VersionProvider> DependencyProvider for PubGrubResolver<P> {
    type P = String;  // Package name
    type V = PackedVersion;  // Version
    type VS = Range<PackedVersion>;  // Version set
    type M = String;  // Metadata
    
    fn choose_version(
        &self,
        package: &String,
        range: &Range<PackedVersion>,
    ) -> Result<Option<PackedVersion>, Self::Err> {
        let versions = self.provider.get_versions(package)?;
        
        // SIMD-accelerated version filtering
        let candidates: Vec<_> = versions
            .iter()
            .filter(|(v, _)| range.contains(v))
            .collect();
        
        // Prefer newest version
        Ok(candidates.first().map(|(v, _)| *v))
    }
    
    fn get_dependencies(
        &self,
        package: &String,
        version: &PackedVersion,
    ) -> Result<Dependencies<Self::P, Self::VS, Self::M>, Self::Err> {
        let deps = self.provider.get_dependencies(package, version)?;
        
        let mut dep_map = HashMap::new();
        for dep in deps {
            let range = self.constraint_to_range(&dep.constraint);
            dep_map.insert(dep.name, range);
        }
        
        Ok(Dependencies::Available(dep_map))
    }
}

impl<P: VersionProvider> PubGrubResolver<P> {
    pub fn resolve(&self, requirements: &[Dependency]) -> Result<Resolution> {
        // Convert requirements to PubGrub format
        let root_deps: HashMap<String, Range<PackedVersion>> = requirements
            .iter()
            .map(|d| (d.name.clone(), self.constraint_to_range(&d.constraint)))
            .collect();
        
        // Run PubGrub solver
        match pubgrub::solver::resolve(self, self.root_package.clone(), root_deps) {
            Ok(solution) => {
                let packages = solution
                    .into_iter()
                    .map(|(name, version)| ResolvedPackage::new(&name, version, &version.to_string()))
                    .collect();
                Ok(Resolution::new(packages, 0))
            }
            Err(pubgrub::error::PubGrubError::NoSolution(derivation)) => {
                // Generate human-readable conflict explanation
                let explanation = self.explain_conflict(&derivation);
                Err(Error::DependencyConflict(explanation))
            }
            Err(e) => Err(Error::Resolution(e.to_string())),
        }
    }
    
    fn explain_conflict(&self, derivation: &DerivationTree) -> String {
        // Generate clear conflict explanation
        let mut explanation = String::new();
        explanation.push_str("Dependency conflict detected:\n\n");
        
        for (package, incompatibility) in derivation.iter() {
            explanation.push_str(&format!(
                "  {} requires {}\n",
                package,
                incompatibility
            ));
        }
        
        explanation
    }
}
```

#### 2.2 Wheel Builder

```rust
// crates/package-manager/dx-py-package-manager/src/builder/mod.rs

pub struct WheelBuilder {
    python_path: PathBuf,
    build_env: BuildEnvironment,
}

impl WheelBuilder {
    /// Build a wheel from source distribution
    pub async fn build_from_sdist(&self, sdist_path: &Path) -> Result<PathBuf> {
        // 1. Extract sdist
        let build_dir = self.extract_sdist(sdist_path)?;
        
        // 2. Read pyproject.toml to determine build backend
        let pyproject = PyProjectToml::load(&build_dir.join("pyproject.toml"))?;
        let backend = self.get_build_backend(&pyproject)?;
        
        // 3. Install build dependencies
        let build_requires = pyproject.build_system
            .as_ref()
            .map(|bs| bs.requires.clone())
            .unwrap_or_default();
        self.install_build_deps(&build_requires).await?;
        
        // 4. Invoke build backend
        let wheel_path = match backend.as_str() {
            "setuptools.build_meta" => self.build_with_setuptools(&build_dir).await?,
            "flit_core.buildapi" => self.build_with_flit(&build_dir).await?,
            "hatchling.build" => self.build_with_hatch(&build_dir).await?,
            "poetry.core.masonry.api" => self.build_with_poetry(&build_dir).await?,
            "maturin" => self.build_with_maturin(&build_dir).await?,
            _ => self.build_with_pep517(&build_dir, &backend).await?,
        };
        
        Ok(wheel_path)
    }
    
    async fn build_with_pep517(&self, build_dir: &Path, backend: &str) -> Result<PathBuf> {
        // Generic PEP 517 build
        let script = format!(r#"
import sys
sys.path.insert(0, '.')
import {} as backend

# Get wheel directory
wheel_dir = backend.build_wheel('dist')
print(wheel_dir)
"#, backend.split('.').next().unwrap());
        
        let output = self.run_python_script(&script, build_dir).await?;
        Ok(build_dir.join("dist").join(output.trim()))
    }
    
    async fn build_with_setuptools(&self, build_dir: &Path) -> Result<PathBuf> {
        // Check for setup.py or setup.cfg
        if build_dir.join("setup.py").exists() {
            self.run_command(&["python", "setup.py", "bdist_wheel"], build_dir).await?;
        } else {
            self.run_command(&["python", "-m", "build", "--wheel"], build_dir).await?;
        }
        
        // Find generated wheel
        let dist_dir = build_dir.join("dist");
        let wheel = std::fs::read_dir(&dist_dir)?
            .filter_map(|e| e.ok())
            .find(|e| e.path().extension() == Some(OsStr::new("whl")))
            .ok_or_else(|| Error::Build("No wheel generated".into()))?;
        
        Ok(wheel.path())
    }
}
```

#### 2.3 Editable Installs

```rust
// crates/package-manager/dx-py-package-manager/src/installer/editable.rs

pub struct EditableInstaller {
    site_packages: PathBuf,
}

impl EditableInstaller {
    /// Install a package in editable mode
    pub fn install_editable(&self, project_path: &Path) -> Result<()> {
        let pyproject = PyProjectToml::load(&project_path.join("pyproject.toml"))?;
        let package_name = pyproject.name().ok_or(Error::MissingName)?;
        
        // Create .pth file for path injection
        let pth_path = self.site_packages.join(format!("{}.pth", package_name));
        std::fs::write(&pth_path, project_path.to_string_lossy().as_bytes())?;
        
        // Create .egg-link for compatibility
        let egg_link = self.site_packages.join(format!("{}.egg-link", package_name));
        std::fs::write(&egg_link, format!("{}\n.", project_path.display()))?;
        
        // Generate entry point scripts
        if let Some(scripts) = pyproject.project.as_ref().and_then(|p| p.scripts.as_ref()) {
            for (name, entry_point) in scripts {
                self.generate_script(name, entry_point, project_path)?;
            }
        }
        
        // Record installation for uninstall
        self.record_editable_install(package_name, project_path)?;
        
        Ok(())
    }
    
    fn generate_script(&self, name: &str, entry_point: &str, project_path: &Path) -> Result<()> {
        // Parse entry point: "module:function"
        let parts: Vec<&str> = entry_point.split(':').collect();
        let (module, func) = (parts[0], parts.get(1).unwrap_or(&"main"));
        
        let script_content = format!(r#"#!python
import sys
sys.path.insert(0, '{}')
from {} import {}
sys.exit({}())
"#, project_path.display(), module, func, func);
        
        let scripts_dir = self.site_packages.parent().unwrap().join("Scripts");
        std::fs::create_dir_all(&scripts_dir)?;
        
        #[cfg(windows)]
        let script_path = scripts_dir.join(format!("{}.exe", name));
        #[cfg(not(windows))]
        let script_path = scripts_dir.join(name);
        
        std::fs::write(&script_path, script_content)?;
        
        #[cfg(unix)]
        std::fs::set_permissions(&script_path, std::fs::Permissions::from_mode(0o755))?;
        
        Ok(())
    }
}
```

#### 2.4 Lock File Compatibility

```rust
// crates/package-manager/dx-py-compat/src/lockfiles/mod.rs

pub mod uv;
pub mod poetry;
pub mod pipfile;

pub trait LockFileFormat {
    fn parse(content: &str) -> Result<LockFile>;
    fn serialize(lock: &LockFile) -> Result<String>;
}

/// Universal lock file representation
pub struct LockFile {
    pub packages: Vec<LockedPackage>,
    pub metadata: LockMetadata,
}

pub struct LockedPackage {
    pub name: String,
    pub version: String,
    pub source: PackageSource,
    pub dependencies: Vec<String>,
    pub hashes: Vec<String>,
    pub markers: Option<String>,
}

// uv.lock parser
pub mod uv {
    use super::*;
    
    pub struct UvLockFormat;
    
    impl LockFileFormat for UvLockFormat {
        fn parse(content: &str) -> Result<LockFile> {
            let toml: toml::Value = toml::from_str(content)?;
            
            let packages = toml.get("package")
                .and_then(|p| p.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|p| parse_uv_package(p).ok())
                        .collect()
                })
                .unwrap_or_default();
            
            Ok(LockFile {
                packages,
                metadata: LockMetadata::from_toml(&toml),
            })
        }
        
        fn serialize(lock: &LockFile) -> Result<String> {
            // Generate uv.lock compatible format
            let mut output = String::new();
            output.push_str("version = 1\n\n");
            
            for pkg in &lock.packages {
                output.push_str("[[package]]\n");
                output.push_str(&format!("name = \"{}\"\n", pkg.name));
                output.push_str(&format!("version = \"{}\"\n", pkg.version));
                // ... serialize all fields
                output.push('\n');
            }
            
            Ok(output)
        }
    }
}

// poetry.lock parser
pub mod poetry {
    use super::*;
    
    pub struct PoetryLockFormat;
    
    impl LockFileFormat for PoetryLockFormat {
        fn parse(content: &str) -> Result<LockFile> {
            let toml: toml::Value = toml::from_str(content)?;
            
            let packages = toml.get("package")
                .and_then(|p| p.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|p| parse_poetry_package(p).ok())
                        .collect()
                })
                .unwrap_or_default();
            
            Ok(LockFile { packages, metadata: Default::default() })
        }
        
        fn serialize(lock: &LockFile) -> Result<String> {
            // Poetry uses TOML with specific structure
            todo!("Poetry lock serialization")
        }
    }
}
```


### Component 3: Test Runner (dx-py-test-runner)

#### 3.1 Real Test Execution

**Current State:** Test execution is simulated for benchmarking.

**Design:**

```rust
// crates/test-runner/dx-py-executor/src/real_executor.rs

pub struct RealTestExecutor {
    worker_pool: WorkerPool,
    fixture_cache: FixtureCache,
    result_collector: ResultCollector,
}

impl RealTestExecutor {
    /// Execute a test with real Python code
    pub async fn execute_test(&self, test: &TestItem) -> TestResult {
        // 1. Acquire a worker from the pool
        let worker = self.worker_pool.acquire().await;
        
        // 2. Set up fixtures
        let fixtures = self.setup_fixtures(test, &worker).await?;
        
        // 3. Send test execution request
        let request = TestExecutionRequest {
            test_id: test.id.clone(),
            module_path: test.module_path.clone(),
            function_name: test.function_name.clone(),
            fixtures: fixtures.clone(),
            timeout_ms: test.timeout.unwrap_or(30000),
        };
        
        let start = Instant::now();
        let result = worker.execute(request).await;
        let duration = start.elapsed();
        
        // 4. Tear down fixtures
        self.teardown_fixtures(&fixtures, &worker).await;
        
        // 5. Release worker
        self.worker_pool.release(worker);
        
        // 6. Convert to TestResult
        match result {
            Ok(output) => TestResult::Passed {
                test_id: test.id.clone(),
                duration,
                stdout: output.stdout,
                stderr: output.stderr,
            },
            Err(TestError::AssertionFailed { message, location }) => TestResult::Failed {
                test_id: test.id.clone(),
                duration,
                error: message,
                traceback: location,
            },
            Err(TestError::Timeout) => TestResult::Timeout {
                test_id: test.id.clone(),
                duration,
            },
            Err(TestError::Crashed(msg)) => TestResult::Error {
                test_id: test.id.clone(),
                duration,
                error: msg,
            },
        }
    }
}

/// Python worker daemon for test execution
pub struct PythonWorker {
    process: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    protocol: BinaryProtocol,
}

impl PythonWorker {
    pub fn spawn() -> Result<Self> {
        let mut process = Command::new("python")
            .args(["-c", WORKER_SCRIPT])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        
        Ok(Self {
            stdin: process.stdin.take().unwrap(),
            stdout: BufReader::new(process.stdout.take().unwrap()),
            process,
            protocol: BinaryProtocol::new(),
        })
    }
    
    pub async fn execute(&mut self, request: TestExecutionRequest) -> Result<TestOutput, TestError> {
        // Send request via binary protocol
        let msg = self.protocol.encode_request(&request);
        self.stdin.write_all(&msg).await?;
        self.stdin.flush().await?;
        
        // Read response
        let response = self.protocol.read_response(&mut self.stdout).await?;
        
        match response.status {
            ResponseStatus::Success => Ok(TestOutput {
                stdout: response.stdout,
                stderr: response.stderr,
            }),
            ResponseStatus::AssertionError => Err(TestError::AssertionFailed {
                message: response.error_message,
                location: response.traceback,
            }),
            ResponseStatus::Exception => Err(TestError::Crashed(response.error_message)),
        }
    }
}

const WORKER_SCRIPT: &str = r#"
import sys
import struct
import traceback
import importlib

def run_test(module_path, function_name, fixtures):
    """Execute a single test function."""
    try:
        # Import the test module
        spec = importlib.util.spec_from_file_location("test_module", module_path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        
        # Get the test function
        test_func = getattr(module, function_name)
        
        # Call with fixtures
        test_func(**fixtures)
        
        return {"status": "success", "stdout": "", "stderr": ""}
    except AssertionError as e:
        return {
            "status": "assertion_error",
            "error": str(e),
            "traceback": traceback.format_exc()
        }
    except Exception as e:
        return {
            "status": "exception",
            "error": str(e),
            "traceback": traceback.format_exc()
        }

# Main loop - read requests, execute tests, send responses
while True:
    # Read request header (32 bytes)
    header = sys.stdin.buffer.read(32)
    if not header:
        break
    
    # Parse and execute
    request = parse_request(header)
    result = run_test(request.module_path, request.function_name, request.fixtures)
    
    # Send response
    response = encode_response(result)
    sys.stdout.buffer.write(response)
    sys.stdout.buffer.flush()
"#;
```

#### 3.2 Fixture Support

```rust
// crates/test-runner/dx-py-fixture/src/lib.rs

pub struct FixtureManager {
    /// Registered fixtures by name
    fixtures: HashMap<String, FixtureDefinition>,
    /// Cached fixture values by scope
    cache: FixtureCache,
    /// Dependency graph for fixture resolution
    graph: FixtureDependencyGraph,
}

#[derive(Clone)]
pub struct FixtureDefinition {
    pub name: String,
    pub scope: FixtureScope,
    pub autouse: bool,
    pub params: Option<Vec<PyValue>>,
    pub dependencies: Vec<String>,
    pub is_generator: bool,  // yield-based fixture
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FixtureScope {
    Function,
    Class,
    Module,
    Session,
}

impl FixtureManager {
    /// Resolve fixtures for a test
    pub fn resolve_fixtures(&self, test: &TestItem) -> Result<Vec<ResolvedFixtu