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
            MarkerVar::SysPlatform => Ok(self.environment.sys_platform.clone()),
            MarkerVar::PlatformMachine => Ok(self.environment.platform_machine.clone()),
            MarkerVar::PythonVersion => Ok(self.environment.python_version.clone()),
            MarkerVar::ImplementationName => Ok(self.environment.implementation_name.clone()),
            MarkerVar::Extra => Ok(extras.join(",")),
            MarkerVar::Literal(s) => Ok(s.clone()),
        }
    }
}

impl MarkerEnvironment {
    pub fn detect() -> Self {
        Self {
            os_name: if cfg!(windows) { "nt" } else { "posix" }.to_string(),
            sys_platform: std::env::consts::OS.to_string(),
            platform_machine: std::env::consts::ARCH.to_string(),
            platform_release: "".to_string(),
            platform_system: if cfg!(windows) { "Windows" } else if cfg!(target_os = "macos") { "Darwin" } else { "Linux" }.to_string(),
            platform_version: "".to_string(),
            python_version: "3.12".to_string(),
            python_full_version: "3.12.0".to_string(),
            implementation_name: "dx-py".to_string(),
            implementation_version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}
```

#### 5.3 pip Command Compatibility

```rust
// crates/package-manager/dx-py-cli/src/commands/pip.rs

pub async fn handle_pip_command(args: &[String]) -> Result<()> {
    if args.is_empty() { return print_pip_help(); }
    
    match args[0].as_str() {
        "install" => pip_install(&args[1..]).await,
        "uninstall" => pip_uninstall(&args[1..]).await,
        "freeze" => pip_freeze().await,
        "list" => pip_list(&args[1..]).await,
        "show" => pip_show(&args[1..]).await,
        "download" => pip_download(&args[1..]).await,
        "wheel" => pip_wheel(&args[1..]).await,
        "check" => pip_check().await,
        _ => Err(Error::UnknownCommand(args[0].clone())),
    }
}

async fn pip_install(args: &[String]) -> Result<()> {
    let mut packages = Vec::new();
    let mut editable = false;
    let mut requirements_file = None;
    
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-e" | "--editable" => { editable = true; i += 1; packages.push(args[i].clone()); }
            "-r" | "--requirement" => { i += 1; requirements_file = Some(args[i].clone()); }
            arg if !arg.starts_with('-') => packages.push(arg.to_string()),
            _ => {}
        }
        i += 1;
    }
    
    if let Some(req_file) = requirements_file {
        let content = std::fs::read_to_string(&req_file)?;
        for line in content.lines() {
            let line = line.trim();
            if !line.is_empty() && !line.starts_with('#') {
                packages.push(line.to_string());
            }
        }
    }
    
    let installer = PackageInstaller::new()?;
    for package in packages {
        if editable {
            installer.install_editable(&PathBuf::from(&package)).await?;
        } else {
            installer.install(&package).await?;
        }
    }
    
    Ok(())
}

async fn pip_freeze() -> Result<()> {
    let installed = get_installed_packages()?;
    for pkg in installed {
        println!("{}=={}", pkg.name, pkg.version);
    }
    Ok(())
}
```

#### 5.4 Configuration File Support

```rust
// crates/package-manager/dx-py-compat/src/config.rs

pub struct ConfigLoader {
    pip_conf: Option<PipConfig>,
    pypirc: Option<PyPiRc>,
    setup_cfg: Option<SetupCfg>,
}

impl ConfigLoader {
    pub fn load() -> Result<Self> {
        Ok(Self {
            pip_conf: Self::load_pip_conf()?,
            pypirc: Self::load_pypirc()?,
            setup_cfg: Self::load_setup_cfg()?,
        })
    }
    
    fn load_pip_conf() -> Result<Option<PipConfig>> {
        let paths = [
            dirs::config_dir().map(|d| d.join("pip/pip.conf")),
            Some(PathBuf::from("/etc/pip.conf")),
            std::env::var("PIP_CONFIG_FILE").ok().map(PathBuf::from),
        ];
        
        for path in paths.into_iter().flatten() {
            if path.exists() {
                let content = std::fs::read_to_string(&path)?;
                return Ok(Some(PipConfig::parse(&content)?));
            }
        }
        Ok(None)
    }
    
    fn load_pypirc() -> Result<Option<PyPiRc>> {
        let path = dirs::home_dir().map(|d| d.join(".pypirc"));
        if let Some(path) = path {
            if path.exists() {
                let content = std::fs::read_to_string(&path)?;
                return Ok(Some(PyPiRc::parse(&content)?));
            }
        }
        Ok(None)
    }
    
    pub fn get_index_url(&self) -> String {
        self.pip_conf.as_ref()
            .and_then(|c| c.index_url.clone())
            .unwrap_or_else(|| "https://pypi.org/simple/".to_string())
    }
    
    pub fn get_extra_index_urls(&self) -> Vec<String> {
        self.pip_conf.as_ref()
            .map(|c| c.extra_index_urls.clone())
            .unwrap_or_default()
    }
}
```



## Data Models

### Core Data Structures

```rust
// Package representation
pub struct Package {
    pub name: String,
    pub version: Version,
    pub dependencies: Vec<Dependency>,
    pub extras: HashMap<String, Vec<Dependency>>,
    pub requires_python: Option<VersionConstraint>,
}

// Dependency with markers
pub struct Dependency {
    pub name: String,
    pub constraint: VersionConstraint,
    pub extras: Vec<String>,
    pub markers: Option<String>,
}

// Version following PEP 440
pub struct Version {
    pub epoch: u32,
    pub release: Vec<u32>,
    pub pre: Option<(PreReleaseKind, u32)>,
    pub post: Option<u32>,
    pub dev: Option<u32>,
    pub local: Option<String>,
}

// Test item
pub struct TestItem {
    pub id: String,
    pub module_path: PathBuf,
    pub function_name: String,
    pub class_name: Option<String>,
    pub fixture_names: Vec<String>,
    pub parametrize: Vec<ParametrizeSet>,
    pub markers: Vec<String>,
    pub timeout: Option<u64>,
}

// Workspace member
pub struct WorkspaceMember {
    pub name: String,
    pub path: PathBuf,
    pub dependencies: Vec<String>,
    pub version: Option<String>,
}

// Python installation
pub struct PythonInstallation {
    pub version: String,
    pub path: PathBuf,
    pub python_executable: PathBuf,
}

// Lock file entry
pub struct LockedPackage {
    pub name: String,
    pub version: String,
    pub source: PackageSource,
    pub dependencies: Vec<String>,
    pub hashes: Vec<String>,
    pub markers: Option<String>,
}
```



## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Parser Round-Trip Consistency

*For any* valid Python 3.12+ AST, pretty-printing then parsing SHALL produce a semantically equivalent AST.

**Validates: Requirements 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.9**

This is the fundamental parser correctness property. If we can generate arbitrary valid ASTs, print them to source code, and parse them back to get equivalent ASTs, then the parser correctly handles all syntax constructs.

### Property 2: VM Execution Equivalence

*For any* Python program that terminates, executing it in DX-Py SHALL produce the same result as executing it in CPython 3.12.

**Validates: Requirements 2.1, 2.2, 2.3, 2.4, 2.5, 2.6, 2.7, 2.8, 2.9, 2.10, 2.11**

This property ensures behavioral compatibility with CPython. We generate random programs, run them in both interpreters, and compare outputs.

### Property 3: Object Model Consistency

*For any* class definition with dunder methods, descriptors, or metaclasses, attribute access and method calls SHALL behave identically to CPython.

**Validates: Requirements 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7, 3.8, 3.9**

### Property 4: Dependency Resolution Determinism

*For any* set of package requirements, running resolution multiple times SHALL produce identical solutions.

**Validates: Requirements 2.1.8**

### Property 5: Dependency Resolution Correctness

*For any* dependency graph with a valid solution, the resolver SHALL find a solution where all version constraints are satisfied.

**Validates: Requirements 2.1.1, 2.1.3, 2.1.4, 2.1.5, 2.1.6, 2.1.7**

### Property 6: Lock File Round-Trip

*For any* valid lock file (uv.lock, poetry.lock, Pipfile.lock), parsing then serializing SHALL preserve all package versions and hashes.

**Validates: Requirements 2.4.1, 2.4.2, 2.4.3, 2.4.7, 7.2.1, 7.2.2, 7.2.3, 7.2.8**

### Property 7: Editable Install Visibility

*For any* editable install, changes to Python source files SHALL be immediately visible to subsequent imports without reinstallation.

**Validates: Requirements 2.3.1, 2.3.2, 2.3.5**

### Property 8: Test Execution Correctness

*For any* test function, the Test_Runner SHALL execute the actual Python code and report the correct pass/fail status.

**Validates: Requirements 3.1.1, 3.1.2, 3.1.3, 3.1.4, 3.1.7**

### Property 9: Fixture Resolution Order

*For any* test with fixture dependencies, fixtures SHALL be set up in dependency order and torn down in reverse order.

**Validates: Requirements 3.2.1, 3.2.2, 3.2.3, 3.2.4, 3.2.7**

### Property 10: Parametrization Expansion

*For any* parametrized test with N parameter sets, the Test_Runner SHALL generate exactly N test variants with correct parameter values.

**Validates: Requirements 3.3.1, 3.3.2, 3.3.3, 3.3.5**

### Property 11: Environment Marker Evaluation

*For any* PEP 508 marker expression, evaluation SHALL produce the same boolean result as pip's marker evaluation.

**Validates: Requirements 7.3.1, 7.3.2, 7.3.3, 7.3.4, 7.3.5, 7.3.6, 7.3.8**

### Property 12: Wheel Tag Matching

*For any* set of available wheels, the Package_Manager SHALL select the wheel with the best compatibility score for the current platform.

**Validates: Requirements 7.4.1, 7.4.2, 7.4.3**

### Property 13: Workspace Build Order

*For any* workspace with inter-member dependencies, build_order() SHALL return a valid topological sort.

**Validates: Requirements 6.3.4, 6.3.5**

### Property 14: Version Constraint Intersection

*For any* two version constraints, their intersection SHALL contain exactly the versions that satisfy both constraints.

**Validates: Requirements 2.1.5**

### Property 15: Hash Verification

*For any* downloaded package, if the computed hash does not match the expected hash, installation SHALL fail.

**Validates: Requirements 8.4.1, 8.4.2**

### Property 16: pyproject.toml Round-Trip

*For any* valid pyproject.toml, parsing then serializing SHALL preserve all project metadata.

**Validates: Requirements 7.1.1, 7.1.7, 7.1.8**

### Property 17: CLI Command Equivalence

*For any* pip command supported by DX-Py, the behavior SHALL match pip's behavior for the same arguments.

**Validates: Requirements 7.5.1, 7.5.2, 7.5.3, 7.5.4, 7.5.5, 7.5.9**

### Property 18: Venv Activation Script Correctness

*For any* created virtual environment, the activation scripts SHALL correctly set VIRTUAL_ENV and modify PATH.

**Validates: Requirements 6.1.2, 6.1.3, 6.1.7**



## Error Handling

### Parser Errors

```rust
pub enum ParseError {
    InvalidSyntax { message: String, location: Location, suggestion: Option<String> },
    UnexpectedToken { expected: TokenKind, found: TokenKind, location: Location },
    IndentationError { message: String, location: Location },
    UnterminatedString { location: Location },
    InvalidEscape { sequence: String, location: Location },
}

impl ParseError {
    pub fn display(&self) -> String {
        match self {
            ParseError::InvalidSyntax { message, location, suggestion } => {
                let mut output = format!("SyntaxError: {} at line {}, column {}\n", message, location.line, location.column);
                output.push_str(&self.show_source_context(location));
                if let Some(sug) = suggestion {
                    output.push_str(&format!("\nDid you mean: {}?", sug));
                }
                output
            }
            // ... other variants
        }
    }
}
```

### Resolution Errors

```rust
pub enum ResolutionError {
    NoSolution { conflict_tree: ConflictTree },
    PackageNotFound { name: String, suggestions: Vec<String> },
    VersionNotFound { name: String, constraint: String, available: Vec<String> },
    CyclicDependency { cycle: Vec<String> },
    MarkerEvaluationError { marker: String, error: String },
}

impl ResolutionError {
    pub fn display(&self) -> String {
        match self {
            ResolutionError::NoSolution { conflict_tree } => {
                let mut output = String::from("Could not find a version that satisfies all requirements:\n\n");
                for (pkg, reason) in conflict_tree.explain() {
                    output.push_str(&format!("  {} requires {}\n", pkg, reason));
                }
                output.push_str("\nTry:\n");
                output.push_str("  - Relaxing version constraints\n");
                output.push_str("  - Checking for package updates\n");
                output
            }
            ResolutionError::PackageNotFound { name, suggestions } => {
                let mut output = format!("Package '{}' not found on PyPI.\n", name);
                if !suggestions.is_empty() {
                    output.push_str("Did you mean:\n");
                    for sug in suggestions.iter().take(5) {
                        output.push_str(&format!("  - {}\n", sug));
                    }
                }
                output
            }
            // ... other variants
        }
    }
}
```

### Test Errors

```rust
pub enum TestError {
    AssertionFailed { message: String, location: String, left: String, right: String },
    FixtureError { fixture_name: String, error: String },
    Timeout { test_id: String, timeout_ms: u64 },
    WorkerCrashed { test_id: String, signal: Option<i32> },
    ImportError { module: String, error: String },
}

impl TestError {
    pub fn display(&self) -> String {
        match self {
            TestError::AssertionFailed { message, location, left, right } => {
                format!(
                    "AssertionError: {}\n  at {}\n\n  Left:  {}\n  Right: {}\n",
                    message, location, left, right
                )
            }
            TestError::FixtureError { fixture_name, error } => {
                format!("Fixture '{}' failed:\n  {}\n", fixture_name, error)
            }
            // ... other variants
        }
    }
}
```

## Testing Strategy

### Unit Tests

Unit tests verify specific examples and edge cases:

- Parser: Test specific syntax constructs (match statements, f-strings, comprehensions)
- VM: Test individual opcodes and their edge cases
- Resolver: Test specific conflict scenarios
- Test Runner: Test fixture scoping, parametrization edge cases

### Property-Based Tests

Property-based tests verify universal properties using the `proptest` crate:

```rust
// Example: Parser round-trip property
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    
    /// Feature: dx-py-production-ready, Property 1: Parser Round-Trip Consistency
    /// Validates: Requirements 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.9
    #[test]
    fn parser_round_trip(ast in arb_python_ast()) {
        let source = pretty_print(&ast);
        let parsed = parse(&source).unwrap();
        prop_assert_eq!(normalize(&ast), normalize(&parsed));
    }
}

// Example: Resolution determinism
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    
    /// Feature: dx-py-production-ready, Property 4: Dependency Resolution Determinism
    /// Validates: Requirements 2.1.8
    #[test]
    fn resolution_determinism(deps in arb_dependency_graph()) {
        let result1 = resolve(&deps);
        let result2 = resolve(&deps);
        prop_assert_eq!(result1, result2);
    }
}

// Example: Lock file round-trip
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    
    /// Feature: dx-py-production-ready, Property 6: Lock File Round-Trip
    /// Validates: Requirements 2.4.1, 2.4.2, 2.4.3, 2.4.7
    #[test]
    fn lock_file_round_trip(lock in arb_lock_file()) {
        let serialized = UvLockFormat::serialize(&lock).unwrap();
        let parsed = UvLockFormat::parse(&serialized).unwrap();
        prop_assert_eq!(lock.packages, parsed.packages);
    }
}

// Example: Marker evaluation
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    
    /// Feature: dx-py-production-ready, Property 11: Environment Marker Evaluation
    /// Validates: Requirements 7.3.1, 7.3.2, 7.3.3, 7.3.4, 7.3.5, 7.3.6, 7.3.8
    #[test]
    fn marker_evaluation_matches_pip(marker in arb_marker_expression()) {
        let dx_py_result = MarkerEvaluator::new().evaluate(&marker, &[]);
        let pip_result = run_pip_marker_eval(&marker);
        prop_assert_eq!(dx_py_result, pip_result);
    }
}
```

### Integration Tests

Integration tests verify end-to-end functionality:

- Install top-100 PyPI packages and verify imports
- Run pytest test suites with fixtures and plugins
- Build and publish packages to test PyPI
- Execute Python benchmark suite

### Test Configuration

- Property tests: Minimum 100 iterations per property
- Integration tests: Run against real PyPI (with caching)
- CI: Run on Windows, macOS, Linux (x64 and ARM)
- Coverage target: 90%+ for core modules

