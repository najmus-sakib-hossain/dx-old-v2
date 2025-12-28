# Design Document: DX-Py Production Ready

## Overview

This design document describes the architecture and implementation approach for making DX-Py a production-ready Python ecosystem replacement. The design builds upon the existing codebase while completing missing functionality and ensuring full compatibility with the Python ecosystem.

DX-Py consists of five major components:
1. **Runtime** - High-performance Python interpreter with JIT compilation
2. **Package Manager** - Ultra-fast package manager competing with uv/pip
3. **Test Runner** - Parallel test execution engine competing with pytest
4. **Project Manager** - Workspace, venv, and Python version management
5. **Compatibility Layer** - Full compatibility with existing Python ecosystem

## Architecture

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
│  │  - GC        │  │  - Registry  │  │  - Coverage  │  │  - Tools    │ │
│  └──────────────┘  └──────────────┘  └──────────────┘  └─────────────┘ │
│                                                                          │
├─────────────────────────────────────────────────────────────────────────┤
│                        Compatibility Layer                               │
│  (pyproject.toml | lock files | markers | wheels | pip compat)          │
└─────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Component 1: Runtime (dx-py-runtime)

#### 1.1 Parser Completion

**Current State:** Parser has incomplete match statement support.

**Design:**

```rust
// crates/runtime/dx-py-parser/src/parser.rs

impl Parser {
    /// Complete match statement parsing
    fn parse_match(&mut self) -> ParseResult<Statement> {
        self.expect(&TokenKind::Match)?;
        let subject = self.parse_expression()?;
        self.expect(&TokenKind::Colon)?;
        self.expect_newline_indent()?;
        
        let mut cases = Vec::new();
        while self.check(&TokenKind::Case)? {
            cases.push(self.parse_match_case()?);
        }
        self.expect(&TokenKind::Dedent)?;
        
        Ok(Statement::Match { subject, cases, location: self.location() })
    }
    
    fn parse_pattern(&mut self) -> ParseResult<Pattern> {
        match self.peek()?.kind {
            TokenKind::Underscore => self.parse_wildcard_pattern(),
            TokenKind::Integer(_) | TokenKind::String(_) => self.parse_literal_pattern(),
            TokenKind::LeftBracket => self.parse_sequence_pattern(),
            TokenKind::LeftBrace => self.parse_mapping_pattern(),
            TokenKind::Identifier(_) => self.parse_capture_or_class_pattern(),
            _ => Err(ParseError::invalid_syntax("invalid pattern"))
        }
    }
}
```

**AST Extensions:**

```rust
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

**Current State:** VM returns "not yet implemented" for function calls.

**Design:**

```rust
// crates/runtime/dx-py-interpreter/src/vm.rs

impl VirtualMachine {
    pub fn call_function(
        &mut self,
        func: &PyFunction,
        args: &[PyValue],
        kwargs: Option<&HashMap<String, PyValue>>,
    ) -> InterpreterResult<PyValue> {
        // Create new frame
        let frame = PyFrame::new(func.code.clone(), self.globals.clone(), func.closure.clone());
        
        // Bind arguments
        self.bind_arguments(&frame, func, args, kwargs)?;
        
        // Push frame and execute
        let prev_frame = self.current_frame.replace(Arc::new(frame));
        let result = self.execute_frame()?;
        self.current_frame = prev_frame;
        
        Ok(result)
    }
    
    fn execute_frame(&mut self) -> InterpreterResult<PyValue> {
        let frame = self.current_frame.as_ref().unwrap();
        loop {
            let opcode = frame.code.bytecode[frame.ip()];
            frame.advance_ip();
            
            match opcode {
                Opcode::LoadConst(idx) => frame.push(frame.code.constants[idx].clone()),
                Opcode::CallFunction(argc) => {
                    let args = frame.pop_n(argc)?;
                    let func = frame.pop()?;
                    let result = self.call_value(&func, &args)?;
                    frame.push(result);
                }
                Opcode::Return => return Ok(frame.pop().unwrap_or(PyValue::None)),
                // ... all 150+ opcodes
            }
        }
    }
}
```

#### 1.3 Generator and Async Support

```rust
pub struct PyGenerator {
    frame: Arc<PyFrame>,
    state: GeneratorState,
}

impl PyGenerator {
    pub fn send(&mut self, value: PyValue) -> InterpreterResult<GeneratorYield> {
        match self.state {
            GeneratorState::Completed => Err(InterpreterError::StopIteration(PyValue::None)),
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
                    Err(e) => Err(e),
                }
            }
        }
    }
}
```

#### 1.4 C Extension Compatibility

```rust
// crates/runtime/dx-py-ffi/src/cpython_compat.rs

#[repr(C)]
pub struct PyObject {
    pub ob_refcnt: AtomicI64,
    pub ob_type: *mut PyTypeObject,
}

#[no_mangle]
pub extern "C" fn PyObject_GetAttr(obj: *mut PyObject, name: *mut PyObject) -> *mut PyObject {
    let obj_ref = unsafe { PyValue::from_raw(obj) };
    let name_ref = unsafe { PyValue::from_raw(name) };
    match obj_ref.getattr(&name_ref.as_str()) {
        Ok(result) => result.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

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

use pubgrub::{solver::DependencyProvider, range::Range};

pub struct PubGrubResolver<P: VersionProvider> {
    provider: P,
}

impl<P: VersionProvider> DependencyProvider for PubGrubResolver<P> {
    type P = String;
    type V = PackedVersion;
    type VS = Range<PackedVersion>;
    
    fn choose_version(&self, package: &String, range: &Range<PackedVersion>) -> Result<Option<PackedVersion>> {
        let versions = self.provider.get_versions(package)?;
        Ok(versions.iter().filter(|v| range.contains(v)).next().cloned())
    }
    
    fn get_dependencies(&self, package: &String, version: &PackedVersion) -> Result<Dependencies> {
        let deps = self.provider.get_dependencies(package, version)?;
        Ok(Dependencies::Available(deps.into_iter().map(|d| (d.name, d.range)).collect()))
    }
}

impl<P: VersionProvider> PubGrubResolver<P> {
    pub fn resolve(&self, requirements: &[Dependency]) -> Result<Resolution> {
        match pubgrub::solver::resolve(self, "root".into(), requirements.to_map()) {
            Ok(solution) => Ok(Resolution::new(solution)),
            Err(pubgrub::error::PubGrubError::NoSolution(derivation)) => {
                Err(Error::DependencyConflict(self.explain_conflict(&derivation)))
            }
            Err(e) => Err(Error::Resolution(e.to_string())),
        }
    }
    
    fn explain_conflict(&self, derivation: &DerivationTree) -> String {
        let mut explanation = String::from("Dependency conflict:\n");
        for (pkg, incompat) in derivation.iter() {
            explanation.push_str(&format!("  {} requires {}\n", pkg, incompat));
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
    pub async fn build_from_sdist(&self, sdist_path: &Path) -> Result<PathBuf> {
        let build_dir = self.extract_sdist(sdist_path)?;
        let pyproject = PyProjectToml::load(&build_dir.join("pyproject.toml"))?;
        let backend = self.get_build_backend(&pyproject)?;
        
        // Install build dependencies
        let build_requires = pyproject.build_system.as_ref()
            .map(|bs| bs.requires.clone()).unwrap_or_default();
        self.install_build_deps(&build_requires).await?;
        
        // Invoke appropriate backend
        match backend.as_str() {
            "setuptools.build_meta" => self.build_with_setuptools(&build_dir).await,
            "flit_core.buildapi" => self.build_with_flit(&build_dir).await,
            "hatchling.build" => self.build_with_hatch(&build_dir).await,
            "poetry.core.masonry.api" => self.build_with_poetry(&build_dir).await,
            _ => self.build_with_pep517(&build_dir, &backend).await,
        }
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
    pub fn install_editable(&self, project_path: &Path) -> Result<()> {
        let pyproject = PyProjectToml::load(&project_path.join("pyproject.toml"))?;
        let package_name = pyproject.name().ok_or(Error::MissingName)?;
        
        // Create .pth file
        let pth_path = self.site_packages.join(format!("{}.pth", package_name));
        std::fs::write(&pth_path, project_path.to_string_lossy().as_bytes())?;
        
        // Generate entry point scripts
        if let Some(scripts) = pyproject.project.as_ref().and_then(|p| p.scripts.as_ref()) {
            for (name, entry_point) in scripts {
                self.generate_script(name, entry_point, project_path)?;
            }
        }
        
        Ok(())
    }
}
```

#### 2.4 Lock File Compatibility

```rust
// crates/package-manager/dx-py-compat/src/lockfiles/mod.rs

pub trait LockFileFormat {
    fn parse(content: &str) -> Result<LockFile>;
    fn serialize(lock: &LockFile) -> Result<String>;
}

pub struct LockFile {
    pub packages: Vec<LockedPackage>,
    pub metadata: LockMetadata,
}

// uv.lock parser
pub struct UvLockFormat;
impl LockFileFormat for UvLockFormat {
    fn parse(content: &str) -> Result<LockFile> {
        let toml: toml::Value = toml::from_str(content)?;
        let packages = toml.get("package").and_then(|p| p.as_array())
            .map(|arr| arr.iter().filter_map(|p| parse_uv_package(p).ok()).collect())
            .unwrap_or_default();
        Ok(LockFile { packages, metadata: LockMetadata::from_toml(&toml) })
    }
    
    fn serialize(lock: &LockFile) -> Result<String> {
        let mut output = String::from("version = 1\n\n");
        for pkg in &lock.packages {
            output.push_str(&format!("[[package]]\nname = \"{}\"\nversion = \"{}\"\n\n", pkg.name, pkg.version));
        }
        Ok(output)
    }
}

// poetry.lock parser
pub struct PoetryLockFormat;
impl LockFileFormat for PoetryLockFormat {
    fn parse(content: &str) -> Result<LockFile> {
        let toml: toml::Value = toml::from_str(content)?;
        let packages = toml.get("package").and_then(|p| p.as_array())
            .map(|arr| arr.iter().filter_map(|p| parse_poetry_package(p).ok()).collect())
            .unwrap_or_default();
        Ok(LockFile { packages, metadata: Default::default() })
    }
    
    fn serialize(lock: &LockFile) -> Result<String> { todo!() }
}
```



### Component 3: Test Runner (dx-py-test-runner)

#### 3.1 Real Test Execution

**Current State:** Test execution is simulated.

**Design:**

```rust
// crates/test-runner/dx-py-executor/src/real_executor.rs

pub struct RealTestExecutor {
    worker_pool: WorkerPool,
    fixture_cache: FixtureCache,
}

impl RealTestExecutor {
    pub async fn execute_test(&self, test: &TestItem) -> TestResult {
        let worker = self.worker_pool.acquire().await;
        let fixtures = self.setup_fixtures(test, &worker).await?;
        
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
        
        self.teardown_fixtures(&fixtures, &worker).await;
        self.worker_pool.release(worker);
        
        match result {
            Ok(output) => TestResult::Passed { test_id: test.id.clone(), duration, stdout: output.stdout },
            Err(TestError::AssertionFailed { message, location }) => 
                TestResult::Failed { test_id: test.id.clone(), duration, error: message, traceback: location },
            Err(TestError::Timeout) => TestResult::Timeout { test_id: test.id.clone(), duration },
            Err(TestError::Crashed(msg)) => TestResult::Error { test_id: test.id.clone(), duration, error: msg },
        }
    }
}

pub struct PythonWorker {
    process: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl PythonWorker {
    pub fn spawn() -> Result<Self> {
        let mut process = Command::new("python")
            .args(["-c", WORKER_SCRIPT])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        Ok(Self {
            stdin: process.stdin.take().unwrap(),
            stdout: BufReader::new(process.stdout.take().unwrap()),
            process,
        })
    }
}
```

#### 3.2 Fixture Support

```rust
// crates/test-runner/dx-py-fixture/src/lib.rs

pub struct FixtureManager {
    fixtures: HashMap<String, FixtureDefinition>,
    cache: FixtureCache,
}

#[derive(Clone)]
pub struct FixtureDefinition {
    pub name: String,
    pub scope: FixtureScope,
    pub autouse: bool,
    pub dependencies: Vec<String>,
    pub is_generator: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum FixtureScope { Function, Class, Module, Session }

impl FixtureManager {
    pub fn resolve_fixtures(&self, test: &TestItem) -> Result<Vec<ResolvedFixture>> {
        let mut resolved = Vec::new();
        let mut to_resolve: VecDeque<String> = test.fixture_names.iter().cloned().collect();
        let mut seen = HashSet::new();
        
        while let Some(name) = to_resolve.pop_front() {
            if seen.contains(&name) { continue; }
            seen.insert(name.clone());
            
            let fixture = self.fixtures.get(&name).ok_or(Error::FixtureNotFound(name.clone()))?;
            for dep in &fixture.dependencies {
                if !seen.contains(dep) { to_resolve.push_back(dep.clone()); }
            }
            resolved.push(ResolvedFixture { definition: fixture.clone(), cached_value: self.cache.get(&name, fixture.scope) });
        }
        
        self.topological_sort(&mut resolved)?;
        Ok(resolved)
    }
    
    pub async fn teardown_fixtures(&mut self, fixtures: &[ResolvedFixture], worker: &PythonWorker) -> Result<()> {
        for fixture in fixtures.iter().rev() {
            if fixture.definition.is_generator {
                worker.teardown_fixture(&fixture.definition).await?;
            }
        }
        Ok(())
    }
}
```

#### 3.3 Parametrization

```rust
// crates/test-runner/dx-py-discovery/src/parametrize.rs

pub struct ParametrizeExpander;

impl ParametrizeExpander {
    pub fn expand(&self, test: &TestItem) -> Vec<TestItem> {
        if test.parametrize.is_empty() { return vec![test.clone()]; }
        
        let mut expanded = vec![test.clone()];
        for param_set in &test.parametrize {
            let mut new_expanded = Vec::new();
            for base_test in &expanded {
                for (idx, params) in param_set.values.iter().enumerate() {
                    let mut new_test = base_test.clone();
                    let param_id = param_set.ids.get(idx).cloned().unwrap_or_else(|| format!("{}", idx));
                    new_test.id = format!("{}[{}]", new_test.id, param_id);
                    for (name, value) in param_set.argnames.iter().zip(params.iter()) {
                        new_test.param_values.insert(name.clone(), value.clone());
                    }
                    if param_set.marks.get(idx).map(|m| m.contains(&"xfail")).unwrap_or(false) {
                        new_test.expected_failure = true;
                    }
                    new_expanded.push(new_test);
                }
            }
            expanded = new_expanded;
        }
        expanded
    }
}
```

#### 3.4 Coverage Integration

```rust
// crates/test-runner/dx-py-coverage/src/lib.rs

pub struct CoverageCollector {
    coverage_data: Arc<Mutex<CoverageData>>,
    source_paths: Vec<PathBuf>,
}

impl CoverageCollector {
    pub fn start(&self, worker: &PythonWorker) -> Result<()> {
        worker.execute_python(&format!(
            "import coverage; _cov = coverage.Coverage(source=[{}]); _cov.start()",
            self.format_sources()
        ))?;
        Ok(())
    }
    
    pub fn stop(&self, worker: &PythonWorker) -> Result<CoverageData> {
        let json = worker.execute_python("_cov.stop(); import json; print(json.dumps(_cov.get_data().to_dict()))")?;
        Ok(serde_json::from_str(&json)?)
    }
    
    pub fn generate_report(&self, format: ReportFormat) -> Result<String> {
        let data = self.coverage_data.lock().unwrap();
        match format {
            ReportFormat::Terminal => self.terminal_report(&data),
            ReportFormat::Html => self.html_report(&data),
            ReportFormat::Xml => self.xml_report(&data),
            ReportFormat::Json => self.json_report(&data),
        }
    }
}
```



### Component 4: Project Manager (dx-py-project-manager)

#### 4.1 Virtual Environment Management

```rust
// crates/project-manager/src/venv.rs

pub struct VenvManager {
    base_path: PathBuf,
    python_manager: PythonVersionManager,
}

impl VenvManager {
    pub fn create(&self, name: &str, python_version: Option<&str>) -> Result<VenvInfo> {
        let venv_path = self.base_path.join(name);
        let python = match python_version {
            Some(v) => self.python_manager.get_python(v)?,
            None => self.python_manager.get_default_python()?,
        };
        
        Command::new(&python).args(["-m", "venv", venv_path.to_str().unwrap()]).status()?;
        self.generate_activation_scripts(&venv_path)?;
        
        Ok(VenvInfo { path: venv_path, python_version: self.get_python_version(&python)?, created_at: SystemTime::now() })
    }
    
    fn generate_activation_scripts(&self, venv_path: &Path) -> Result<()> {
        let scripts_dir = if cfg!(windows) { venv_path.join("Scripts") } else { venv_path.join("bin") };
        
        // Bash
        std::fs::write(scripts_dir.join("activate"), format!(
            "VIRTUAL_ENV=\"{}\"\nexport VIRTUAL_ENV\nPATH=\"$VIRTUAL_ENV/bin:$PATH\"\nexport PATH",
            venv_path.display()
        ))?;
        
        // PowerShell
        std::fs::write(scripts_dir.join("Activate.ps1"), format!(
            "$env:VIRTUAL_ENV = \"{}\"\n$env:PATH = \"$env:VIRTUAL_ENV\\Scripts;$env:PATH\"",
            venv_path.display()
        ))?;
        
        // Fish
        std::fs::write(scripts_dir.join("activate.fish"), format!(
            "set -gx VIRTUAL_ENV \"{}\"\nset -gx PATH \"$VIRTUAL_ENV/bin\" $PATH",
            venv_path.display()
        ))?;
        
        Ok(())
    }
}
```

#### 4.2 Python Version Management

```rust
// crates/project-manager/src/python.rs

pub struct PythonVersionManager {
    install_dir: PathBuf,
    versions: HashMap<String, PythonInstallation>,
}

impl PythonVersionManager {
    pub async fn install(&mut self, version: &str) -> Result<PythonInstallation> {
        let platform = Platform::detect();
        let url = self.get_download_url(version, &platform)?;
        
        let archive_path = self.download(&url).await?;
        let install_path = self.install_dir.join(version);
        self.extract(&archive_path, &install_path)?;
        
        let python_path = self.find_python_executable(&install_path)?;
        let actual_version = self.get_python_version(&python_path)?;
        
        let installation = PythonInstallation { version: actual_version.clone(), path: install_path, python_executable: python_path };
        self.versions.insert(version.to_string(), installation.clone());
        
        Ok(installation)
    }
    
    fn get_download_url(&self, version: &str, platform: &Platform) -> Result<String> {
        let base = "https://github.com/indygreg/python-build-standalone/releases/download";
        let (os, arch, ext) = match (platform.os, platform.arch) {
            (Os::Windows, Arch::X86_64) => ("windows", "x86_64", "tar.zst"),
            (Os::MacOs, Arch::X86_64) => ("apple-darwin", "x86_64", "tar.zst"),
            (Os::MacOs, Arch::Aarch64) => ("apple-darwin", "aarch64", "tar.zst"),
            (Os::Linux, Arch::X86_64) => ("unknown-linux-gnu", "x86_64", "tar.zst"),
            (Os::Linux, Arch::Aarch64) => ("unknown-linux-gnu", "aarch64", "tar.zst"),
            _ => return Err(Error::UnsupportedPlatform),
        };
        Ok(format!("{base}/20240107/cpython-{version}+20240107-{arch}-{os}-install_only.{ext}"))
    }
    
    pub fn list(&self) -> Vec<&PythonInstallation> { self.versions.values().collect() }
    
    pub fn pin(&self, version: &str, project_path: &Path) -> Result<()> {
        std::fs::write(project_path.join(".python-version"), version)?;
        Ok(())
    }
}
```

#### 4.3 Workspace Management

```rust
// crates/project-manager/src/workspace.rs

pub struct WorkspaceManager {
    root: PathBuf,
    config: WorkspaceConfig,
    members: Vec<WorkspaceMember>,
}

impl WorkspaceManager {
    pub fn load(root: &Path) -> Result<Self> {
        let pyproject = PyProjectToml::load(&root.join("pyproject.toml"))?;
        let config = pyproject.tool.and_then(|t| t.dx_py).and_then(|d| d.workspace).ok_or(Error::NotAWorkspace)?;
        let members = Self::discover_members(root, &config)?;
        Ok(Self { root: root.to_path_buf(), config, members })
    }
    
    fn discover_members(root: &Path, config: &WorkspaceConfig) -> Result<Vec<WorkspaceMember>> {
        let mut members = Vec::new();
        for pattern in &config.members {
            let paths = glob::glob(&root.join(pattern).to_string_lossy())?;
            for path in paths.filter_map(|p| p.ok()) {
                if config.exclude.iter().any(|e| path.to_string_lossy().contains(e)) { continue; }
                if path.join("pyproject.toml").exists() {
                    let pyproject = PyProjectToml::load(&path.join("pyproject.toml"))?;
                    members.push(WorkspaceMember {
                        name: pyproject.name().unwrap_or("unknown").to_string(),
                        path,
                        dependencies: Self::extract_dependencies(&pyproject),
                    });
                }
            }
        }
        Ok(members)
    }
    
    pub fn build_order(&self) -> Result<Vec<&WorkspaceMember>> {
        let mut graph = petgraph::Graph::<&str, ()>::new();
        let mut node_map = HashMap::new();
        
        for member in &self.members {
            let node = graph.add_node(member.name.as_str());
            node_map.insert(&member.name, node);
        }
        
        for member in &self.members {
            let member_node = node_map[&member.name];
            for dep in &member.dependencies {
                if let Some(&dep_node) = node_map.get(dep) {
                    graph.add_edge(dep_node, member_node, ());
                }
            }
        }
        
        let sorted = petgraph::algo::toposort(&graph, None).map_err(|_| Error::CyclicDependency)?;
        Ok(sorted.iter().map(|&node| {
            let name = graph[node];
            self.members.iter().find(|m| m.name == name).unwrap()
        }).collect())
    }
    
    pub async fn run_all(&self, command: &[&str]) -> Result<Vec<CommandResult>> {
        let order = self.build_order()?;
        let mut results = Vec::new();
        for member in order {
            let result = Command::new(command[0]).args(&command[1..]).current_dir(&member.path).output().await?;
            results.push(CommandResult { member: member.name.clone(), success: result.status.success(), stdout: String::from_utf8_lossy(&result.stdout).to_string() });
            if !result.status.success() { break; }
        }
        Ok(results)
    }
}
```

#### 4.4 Tool Management

```rust
// crates/project-manager/src/tool.rs

pub struct ToolManager {
    tools_dir: PathBuf,
    installed_tools: HashMap<String, InstalledTool>,
}

impl ToolManager {
    pub async fn install(&mut self, tool_name: &str) -> Result<InstalledTool> {
        let tool_venv = self.tools_dir.join(tool_name);
        let venv_manager = VenvManager::new(&tool_venv);
        venv_manager.create(tool_name, None)?;
        
        let pip = tool_venv.join(if cfg!(windows) { "Scripts/pip.exe" } else { "bin/pip" });
        Command::new(&pip).args(["install", "--quiet", tool_name]).status().await?;
        
        let entry_points = self.discover_entry_points(&tool_venv, tool_name)?;
        for entry_point in &entry_points {
            self.create_shim(entry_point, &tool_venv)?;
        }
        
        let tool = InstalledTool { name: tool_name.to_string(), venv_path: tool_venv, entry_points, installed_at: SystemTime::now() };
        self.installed_tools.insert(tool_name.to_string(), tool.clone());
        Ok(tool)
    }
    
    pub async fn run_ephemeral(&self, tool_name: &str, args: &[&str]) -> Result<ExitStatus> {
        let temp_dir = tempfile::tempdir()?;
        let venv_path = temp_dir.path().join("venv");
        
        Command::new("python").args(["-m", "venv", venv_path.to_str().unwrap()]).status().await?;
        let pip = venv_path.join(if cfg!(windows) { "Scripts/pip" } else { "bin/pip" });
        Command::new(&pip).args(["install", "--quiet", tool_name]).status().await?;
        
        let tool_bin = venv_path.join(if cfg!(windows) { "Scripts" } else { "bin" }).join(tool_name);
        Command::new(&tool_bin).args(args).status().await
    }
    
    fn create_shim(&self, entry_point: &str, tool_venv: &Path) -> Result<()> {
        let global_bin = dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("dx-py").join("bin");
        std::fs::create_dir_all(&global_bin)?;
        
        let tool_bin = tool_venv.join(if cfg!(windows) { "Scripts" } else { "bin" }).join(entry_point);
        let shim_path = global_bin.join(entry_point);
        
        #[cfg(unix)]
        std::os::unix::fs::symlink(&tool_bin, &shim_path)?;
        
        #[cfg(windows)]
        std::fs::write(&shim_path, format!("@\"{}\" %*", tool_bin.display()))?;
        
        Ok(())
    }
}
```



### Component 5: Compatibility Layer (dx-py-compat)

#### 5.1 Full pyproject.toml Support

```rust
// crates/package-manager/dx-py-compat/src/pyproject.rs

pub struct PyProjectToml {
    pub project: Option<ProjectSection>,
    pub build_system: Option<BuildSystem>,
    pub tool: Option<ToolSection>,
}

impl PyProjectToml {
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let toml: toml::Value = toml::from_str(&content)?;
        
        Ok(Self {
            project: toml.get("project").map(|p| ProjectSection::from_toml(p)).transpose()?,
            build_system: toml.get("build-system").map(|b| BuildSystem::from_toml(b)).transpose()?,
            tool: toml.get("tool").map(|t| ToolSection::from_toml(t)).transpose()?,
        })
    }
}

pub struct ToolSection {
    pub poetry: Option<PoetryConfig>,
    pub setuptools: Option<SetuptoolsConfig>,
    pub hatch: Option<HatchConfig>,
    pub pdm: Option<PdmConfig>,
    pub uv: Option<UvConfig>,
    pub dx_py: Option<DxPyConfig>,
}

impl ToolSection {
    fn from_toml(value: &toml::Value) -> Result<Self> {
        Ok(Self {
            poetry: value.get("poetry").map(|v| PoetryConfig::from_toml(v)).transpose()?,
            setuptools: value.get("setuptools").map(|v| SetuptoolsConfig::from_toml(v)).transpose()?,
            hatch: value.get("hatch").map(|v| HatchConfig::from_toml(v)).transpose()?,
            pdm: value.get("pdm").map(|v| PdmConfig::from_toml(v)).transpose()?,
            uv: value.get("uv").map(|v| UvConfig::from_toml(v)).transpose()?,
            dx_py: value.get("dx-py").map(|v| DxPyConfig::from_toml(v)).transpose()?,
        })
    }
}
```

#### 5.2 Environment Marker Evaluation

```rust
// crates/package-manager/dx-py-compat/src/markers.rs

pub struct MarkerEvaluator {
    environment: MarkerEnvironment,
}

pub struct MarkerEnvironment {
    pub os_name: String,
    pub sys_platform: String,
    pub platform_machine: String,
    pub platform_release: String,
    pub platform_system: String,
    pub platform_version: String,
    pub python_version: String,
    pub python_full_version: String,
    pub implementation_name: String,
    pub implementation_version: String,
}

impl MarkerEvaluator {
    pub fn new() -> Self {
        Self { environment: MarkerEnvironment::detect() }
    }
    
    pub fn evaluate(&self, marker: &str, extras: &[String]) -> Result<bool> {
        let ast = self.parse_marker(marker)?;
        self.eval_node(&ast, extras)
    }
    
    fn eval_node(&self, node: &MarkerNode, extras: &[String]) -> Result<bool> {
        match node {
            MarkerNode::Compare { left, op, right } => {
                let left_val = self.get_value(left, extras)?;
                let right_val = self.get_value(right, extras)?;
                Ok(self.compare(&left_val, op, &right_val))
            }
            MarkerNode::And(left, right) => Ok(self.eval_node(left, extras)? && self.eval_node(right, extras)?),
            MarkerNode::Or(left, right) => Ok(self.eval_node(left, extras)? || self.eval_node(right, extras)?),
            MarkerNode::Not(inner) => Ok(!self.eval_node(inner, extras)?),
        }
    }
    
    fn get_value(&self, var: &MarkerVar, extras: &[String]) -> Result<String> {
        match var {
            MarkerVar::OsName => Ok(self.environment.os_name.clone()),