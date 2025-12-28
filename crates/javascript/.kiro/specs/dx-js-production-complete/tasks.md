# Implementation Plan: DX-JS Production Complete

## Overview

This implementation plan addresses all 42 identified weaknesses in dx-js to achieve production readiness. The plan is organized into 7 phases spanning 18 weeks, with each task building incrementally on previous work.

## Tasks

### Phase 1: Runtime Foundation (Weeks 1-4)

- [x] 1. Implement Proper Value Representation
  - [x] 1.1 Create NaN-boxed Value type with all JS types
    - Implement Value struct with NaN-boxing for f64, i32, bool, null, undefined, pointers
    - Add type checking methods (is_number, is_string, is_object, etc.)
    - Add conversion methods (to_string, to_number, to_boolean)
    - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5, 4.6_
  - [x] 1.2 Write property test for type coercion
    - **Property 8: Type Coercion Consistency**
    - **Validates: Requirements 4.1, 4.2, 4.3, 4.4, 4.5, 4.6**
  - [x] 1.3 Implement GcRef smart pointer for heap objects
    - Create GcRef<T> with proper lifetime tracking
    - Implement Deref and Drop traits
    - Add write barrier support
    - _Requirements: 2.1, 2.2_

- [x] 2. Implement Garbage Collector
  - [x] 2.1 Create GcHeap with generational collection
    - Implement young generation (nursery) arena
    - Implement old generation arena
    - Add allocation methods for all object types
    - _Requirements: 2.1, 2.2, 2.4, 2.5, 2.6_
  - [x] 2.2 Write property test for GC safety
    - **Property 2: Garbage Collection Safety**
    - **Validates: Requirements 2.1, 2.2, 2.6**
  - [x] 2.3 Implement mark-and-sweep collection
    - Add root set tracking
    - Implement mark phase with tricolor marking
    - Implement sweep phase
    - _Requirements: 2.1, 2.2_
  - [x] 2.4 Remove all Box::leak usage from runtime
    - Audit simple_exec_ultra.rs for memory leaks
    - Replace leaked strings with GC-managed strings
    - _Requirements: 2.3_

- [x] 3. Implement Correct Expression Evaluation
  - [x] 3.1 Create expression evaluator with Pratt parsing
    - Implement precedence climbing algorithm
    - Handle all binary operators with correct precedence
    - Handle all unary operators
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6_
  - [x] 3.2 Write property test for expression evaluation
    - **Property 1: Expression Evaluation Correctness**
    - **Validates: Requirements 3.1, 3.2, 3.3, 3.4, 3.5, 3.6**
  - [x] 3.3 Implement short-circuit evaluation for && and ||
    - Add early return for falsy left operand in &&
    - Add early return for truthy left operand in ||
    - _Requirements: 3.4_
  - [x] 3.4 Implement nullish coalescing (??) operator
    - Return left if not null/undefined, else right
    - _Requirements: 3.4_

- [x] 4. Implement Control Flow
  - [x] 4.1 Implement if/else statements
    - Parse and execute if statements
    - Handle else and else-if chains
    - _Requirements: 1.5_
  - [x] 4.2 Implement for/while/do-while loops
    - Parse and execute all loop types
    - Handle break and continue
    - _Requirements: 1.5_
  - [x] 4.3 Implement switch statements
    - Parse and execute switch with case/default
    - Handle fall-through behavior
    - _Requirements: 1.5_
  - [x] 4.4 Write property test for control flow
    - **Property: Control flow executes correct branches**
    - **Validates: Requirements 1.5**

- [x] 5. Checkpoint - Phase 1 Complete
  - All 322 tests pass across all test files
  - GC memory management verified
  - Expression evaluation verified

### Phase 2: Runtime Completion (Weeks 5-8)

- [x] 6. Implement Functions and Closures
  - [x] 6.1 Implement function declarations and expressions
    - Parse function syntax (via OXC parser)
    - Create Function objects with CreateFunction instruction
    - Handle parameters and return values
    - _Requirements: 1.4_
  - [x] 6.2 Implement closures with captured variables
    - Track captured variables during parsing (find_captured_variables)
    - Create closure environment on function creation
    - Access captured variables during execution (GetCaptured/SetCaptured)
    - _Requirements: 1.4_
  - [x] 6.3 Implement arrow functions
    - Parse arrow function syntax
    - Handle lexical this binding (is_arrow flag)
    - _Requirements: 1.4_
  - [x] 6.4 Write property test for function behavior
    - **Property: Functions return correct values for all inputs**
    - **Validates: Requirements 1.4**
    - Created runtime/tests/function_property_tests.rs with 24 tests

- [x] 7. Implement Classes and Inheritance
  - [x] 7.1 Implement class declarations
    - Parse class syntax with constructor and methods (via OXC parser)
    - Create class prototype chain (CreateClass, GetPrototype instructions)
    - _Requirements: 1.8_
  - [x] 7.2 Implement class inheritance with extends
    - Handle super() calls in constructor (CallSuper instruction)
    - Set up prototype chain for inheritance (SetPrototype instruction)
    - _Requirements: 1.8_
  - [x] 7.3 Implement static methods and properties
    - Parse static keyword
    - Attach to class object instead of prototype (DefineMethod with is_static)
    - _Requirements: 1.8_
  - [x] 7.4 Implement getters and setters
    - Parse get/set syntax
    - Create property descriptors (DefineGetter, DefineSetter instructions)
    - _Requirements: 1.8_
  - [x] 7.5 Write property tests for class behavior
    - Created runtime/tests/class_property_tests.rs with 19 tests

- [x] 8. Implement Event Loop
  - [x] 8.1 Create EventLoop with microtask and macrotask queues
    - Implement VecDeque for both queues
    - Add timer heap for setTimeout/setInterval
    - _Requirements: 5.1, 5.2, 5.7_
  - [x] 8.2 Write property test for event loop ordering
    - **Property 3: Event Loop Ordering**
    - **Validates: Requirements 5.7**
    - Created runtime/tests/event_loop_property_tests.rs with 13 tests
  - [x] 8.3 Implement setTimeout and setInterval
    - Add timer scheduling
    - Handle timer cancellation with clearTimeout/clearInterval
    - _Requirements: 5.1, 5.2_
  - [x] 8.4 Implement queueMicrotask
    - Add to microtask queue
    - Process before next macrotask
    - _Requirements: 5.7_

- [x] 9. Implement Promises and Async/Await
  - [x] 9.1 Implement Promise constructor and methods
    - Create Promise with executor function
    - Implement then, catch, finally
    - Implement Promise.resolve, Promise.reject, Promise.all, Promise.race
    - _Requirements: 5.3, 5.4_
  - [x] 9.2 Implement async functions
    - Parse async function syntax
    - Return Promise from async function
    - _Requirements: 5.4_
  - [x] 9.3 Implement await expression
    - Pause execution at await
    - Resume when promise resolves
    - Handle rejection with try/catch
    - _Requirements: 5.4_
  - [x] 9.4 Write property test for async behavior
    - **Property: Async operations complete in correct order**
    - **Validates: Requirements 5.3, 5.4, 5.7**

- [x] 10. Checkpoint - Phase 2 Complete
  - Ensure all tests pass, ask the user if questions arise.
  - Verify async code executes correctly
  - Verify classes work with inheritance

### Phase 3: Module System (Weeks 9-10)

- [x] 11. Implement ES Module Loading
  - [x] 11.1 Create ModuleLoader with resolution
    - Implement specifier resolution (relative, absolute, bare)
    - Handle package.json exports field
    - _Requirements: 1.7_
  - [x] 11.2 Write property test for module resolution
    - **Property 4: Module Resolution Determinism**
    - **Validates: Requirements 1.7**
  - [x] 11.3 Implement module parsing and linking
    - Parse import/export declarations
    - Build module graph
    - Link modules in correct order
    - _Requirements: 1.7_
  - [x] 11.4 Implement dynamic import()
    - Parse import() expression
    - Return Promise that resolves to module namespace
    - _Requirements: 29.1, 29.2_

- [x] 12. Implement CommonJS Compatibility
  - [x] 12.1 Implement require() function
    - Resolve module path
    - Execute module and cache exports
    - _Requirements: 18.1_
  - [x] 12.2 Implement module.exports and exports
    - Create module object with exports property
    - Handle exports reassignment
    - _Requirements: 18.1_
  - [x] 12.3 Handle ESM/CJS interop
    - Import CJS from ESM
    - Require ESM from CJS (with limitations)
    - _Requirements: 18.1_

- [x] 13. Implement Node.js Core Module Stubs
  - [x] 13.1 Implement fs module (basic operations)
    - readFile, writeFile, readdir, stat, mkdir, rm
    - Both sync and async versions
    - _Requirements: 18.1_
  - [x] 13.2 Implement path module
    - join, resolve, dirname, basename, extname, parse
    - _Requirements: 18.2_
  - [x] 13.3 Implement process object
    - env, argv, cwd, exit, platform, arch
    - _Requirements: 18.1_
  - [x] 13.4 Implement other core modules
    - http (basic server/client)
    - crypto (basic hashing)
    - events (EventEmitter)
    - child_process (spawn, exec)
    - _Requirements: 18.3, 18.4, 18.5, 18.6_

- [x] 14. Checkpoint - Phase 3 Complete
  - Ensure all tests pass, ask the user if questions arise.
  - Verify modules load and execute correctly
  - Verify Node.js APIs work for basic use cases

### Phase 4: Bundler Improvements (Weeks 11-12)

- [x] 15. Implement Tree Shaking
  - [x] 15.1 Create TreeShaker with export analysis
    - Build module graph with import/export relationships
    - Track which exports are used
    - _Requirements: 6.3_
  - [x] 15.2 Write property test for tree shaking
    - **Property 5: Tree Shaking Correctness**
    - **Validates: Requirements 6.3**
  - [x] 15.3 Implement dead code elimination
    - Remove unused exports from output
    - Handle side-effect modules
    - _Requirements: 6.3_

- [x] 16. Implement Source Map Generation
  - [x] 16.1 Create SourceMapGenerator
    - Implement VLQ encoding
    - Track source positions through transforms
    - _Requirements: 7.1, 7.4_
  - [x] 16.2 Write property test for source map round-trip
    - **Property 6: Source Map Round-Trip**
    - **Validates: Requirements 7.1, 7.2**
  - [x] 16.3 Fix bundler pipeline to generate source maps
    - Replace `source_map: None` with actual generation
    - Merge source maps from multiple modules
    - _Requirements: 7.1, 7.2, 7.3_

- [x] 17. Implement Code Splitting
  - [x] 17.1 Detect dynamic imports for split points
    - Parse import() expressions
    - Mark as chunk boundaries
    - _Requirements: 6.5, 29.1_
  - [x] 17.2 Generate separate chunks
    - Create chunk for each dynamic import
    - Handle shared dependencies
    - _Requirements: 6.5_
  - [x] 17.3 Generate chunk loading runtime
    - Emit runtime code to load chunks
    - Handle chunk caching
    - _Requirements: 6.5, 29.2_

- [x] 18. Implement CSS Bundling
  - [x] 18.1 Parse CSS imports in JavaScript
    - Detect import './style.css'
    - Extract CSS content
    - _Requirements: 6.6, 30.1_
  - [x] 18.2 Bundle CSS into output
    - Concatenate CSS files
    - Handle CSS modules (scoped class names)
    - _Requirements: 6.6, 30.3_
  - [x] 18.3 Handle asset imports
    - Copy images/fonts to output directory
    - Rewrite URLs in CSS
    - _Requirements: 30.2, 30.4_

- [x] 19. Checkpoint - Phase 4 Complete
  - All 40 dx-bundle-core tests pass
  - Tree shaking, code splitting, CSS bundling implemented
  - Source map generation verified

### Phase 5: Package Manager Improvements (Weeks 13-14)

- [x] 20. Implement Lifecycle Scripts
  - [x] 20.1 Create ScriptExecutor
    - Execute shell commands in package directory
    - Set up npm_* environment variables
    - _Requirements: 8.1, 8.2, 8.5_
  - [x] 20.2 Write property test for script execution
    - **Property: Lifecycle scripts run in correct order**
    - **Validates: Requirements 8.1, 8.2, 8.5**
  - [x] 20.3 Integrate scripts into install pipeline
    - Run preinstall before extraction
    - Run install/postinstall after extraction
    - Run prepare for git dependencies
    - _Requirements: 8.1, 8.2, 8.3, 8.4_

- [x] 21. Implement Private Registry Support
  - [x] 21.1 Parse .npmrc configuration
    - Read registry URLs
    - Read auth tokens
    - Handle scoped registries
    - _Requirements: 9.1, 9.2, 9.3_
  - [x] 21.2 Add authentication to registry requests
    - Add Authorization header with token
    - Support npm token and basic auth
    - _Requirements: 9.2, 9.4_

- [x] 22. Implement Workspace Support
  - [x] 22.1 Discover workspace packages
    - Parse workspaces field in package.json
    - Glob pattern matching for workspace paths
    - _Requirements: 10.1_
  - [x] 22.2 Link workspace packages
    - Create symlinks for local packages
    - Handle workspace: protocol in dependencies
    - _Requirements: 10.2, 10.3_
  - [x] 22.3 Implement --filter flag for scripts
    - Filter packages by name pattern
    - Run scripts in filtered packages
    - _Requirements: 10.4_
  - [x] 22.4 Write property test for workspace handling
    - **Property: Workspace dependencies resolve to local packages**
    - **Validates: Requirements 10.1, 10.2, 10.3**

- [x] 23. Implement Additional Package Manager Features
  - [x] 23.1 Implement dx run <script>
    - Execute script from package.json
    - Support pre/post hooks
    - _Requirements: 19.1, 19.5_
  - [x] 23.2 Implement bin linking
    - Link package bin entries to node_modules/.bin
    - Make binaries executable
    - _Requirements: 19.2_
  - [x] 23.3 Implement dx exec and dx dlx
    - Run commands with node_modules/.bin in PATH
    - Download and run packages without installing
    - _Requirements: 19.3, 19.4_
  - [x] 23.4 Implement global installation
    - Install to global directory
    - Link binaries to system PATH
    - _Requirements: 20.1, 20.2, 20.3, 20.4_
  - [x] 23.5 Implement peer dependency handling
    - Auto-install peer dependencies
    - Warn on conflicts
    - _Requirements: 26.1, 26.2, 26.3, 26.4_
  - [x] 23.6 Implement multiple package add
    - Parse multiple package names from command line
    - Resolve all together
    - _Requirements: 27.1, 27.2_

- [x] 24. Implement Lockfile Integrity
  - [x] 24.1 Add SHA-512 integrity hashes to lockfile
    - Calculate hash during download
    - Store in lockfile
    - _Requirements: 23.3_
  - [x] 24.2 Write property test for lockfile reproducibility
    - **Property 7: Lockfile Reproducibility**
    - **Validates: Requirements 23.1, 23.3**
  - [x] 24.3 Verify integrity on install
    - Check hash before using cached package
    - Fail with clear error on mismatch
    - _Requirements: 23.1, 23.2_

- [x] 25. Checkpoint - Phase 5 Complete
  - Ensure all tests pass, ask the user if questions arise.
  - Verify lifecycle scripts run for real packages
  - Verify workspaces work with monorepo projects

### Phase 6: Test Runner Improvements (Weeks 15-16)

- [x] 26. Implement Mocking and Spying
  - [x] 26.1 Implement jest.fn() mock functions
    - Track calls with arguments
    - Support mockReturnValue, mockImplementation
    - _Requirements: 11.3, 11.5_
  - [x] 26.2 Write property test for mock behavior
    - **Property 9: Test Isolation**
    - **Validates: Requirements 11.1, 11.2, 11.3**
  - [x] 26.3 Implement jest.spyOn()
    - Wrap existing function
    - Track calls while preserving behavior
    - _Requirements: 11.2_
  - [x] 26.4 Implement jest.mock() for modules
    - Replace module exports with mocks
    - Support factory function
    - _Requirements: 11.1_
  - [x] 26.5 Implement timer mocks
    - jest.useFakeTimers()
    - jest.advanceTimersByTime()
    - jest.runAllTimers()
    - _Requirements: 11.4_

- [x] 27. Implement Code Coverage
  - [x] 27.1 Implement code instrumentation
    - Insert counters at statement boundaries
    - Track branch coverage
    - _Requirements: 12.1_
  - [x] 27.2 Write property test for coverage accuracy
    - **Property 10: Coverage Accuracy**
    - **Validates: Requirements 12.2, 12.3, 12.4**
  - [x] 27.3 Generate coverage reports
    - Calculate line, branch, function percentages
    - Generate HTML, JSON, LCOV formats
    - _Requirements: 12.2, 12.3, 12.4, 12.6_
  - [x] 27.4 Implement coverage thresholds
    - Parse --coverage-threshold option
    - Fail if below threshold
    - _Requirements: 12.5_

- [x] 28. Implement Snapshot Testing
  - [x] 28.1 Implement toMatchSnapshot()
    - Serialize value to snapshot format
    - Compare with stored snapshot
    - _Requirements: 13.1_
  - [x] 28.2 Write property test for snapshot determinism
    - **Property 11: Snapshot Determinism**
    - **Validates: Requirements 13.1, 13.2**
  - [x] 28.3 Implement snapshot storage
    - Store in __snapshots__ directory
    - Name files based on test file
    - _Requirements: 13.5_
  - [x] 28.4 Implement snapshot updating
    - --updateSnapshot flag
    - Interactive update mode
    - _Requirements: 13.4_
  - [x] 28.5 Implement snapshot diff display
    - Show diff on mismatch
    - Colorized output
    - _Requirements: 13.3_

- [x] 29. Checkpoint - Phase 6 Complete
  - Ensure all tests pass, ask the user if questions arise.
  - Verify mocking works for real test suites
  - Verify coverage reports are accurate

### Phase 7: Polish and Documentation (Weeks 17-18)

- [x] 30. Remove Unsafe Code Patterns
  - [x] 30.1 Replace all static mut with proper synchronization
    - Use Mutex, RwLock, or atomic types
    - Remove RUNTIME_HEAP static mut
    - _Requirements: 15.1, 32.1_
  - [x] 30.2 Replace all .unwrap() with proper error handling
    - Return Result types
    - Provide meaningful error messages
    - _Requirements: 16.4, 32.2_
  - [x] 30.3 Replace all panic!() with recoverable errors
    - Return Err instead of panicking
    - Note: All panic!() calls are in test code, which is acceptable
    - _Requirements: 32.3_
  - [x] 30.4 Audit and document all unsafe blocks
    - Add safety comments
    - Minimize unsafe scope
    - _Requirements: 32.4_

- [x] 31. Unify Runtime Architecture
  - [x] 31.1 Remove simple_exec.rs and simple_exec_ultra.rs
    - Delete legacy interpreter files
    - _Requirements: 33.1_
  - [x] 31.2 Use JIT compiler as primary execution path
    - Route all execution through Cranelift JIT
    - _Requirements: 33.2_
  - [x] 31.3 Enable all #[ignore] tests
    - Fix underlying issues (fixed Math builtin detection in lower_call_expression)
    - Remove ignore attributes
    - _Requirements: 42.4_

- [x] 32. Implement Remaining Features
  - [x] 32.1 Implement REPL mode
    - Start REPL when no file argument
    - Maintain state between evaluations
    - _Requirements: 36.1, 36.2, 36.3, 36.4_
  - [x] 32.2 Implement debugger support
    - --inspect flag to start debug server
    - Chrome DevTools Protocol support
    - _Requirements: 35.1, 35.2, 35.3, 35.4_
  - [x] 32.3 Implement .env file loading
    - Load .env, .env.local, .env.production
    - Populate process.env
    - _Requirements: 40.1, 40.2, 40.3, 40.4_
  - [x] 32.4 Implement JSON and WASM imports
    - Parse JSON imports
    - Instantiate WASM modules
    - _Requirements: 41.1, 41.2, 41.3, 41.4_

- [x] 33. Update Documentation
  - [x] 33.1 Remove false performance claims
    - Audit all "10x faster" claims
    - Replace with verified benchmarks
    - _Requirements: 21.1_
  - [x] 33.2 Remove false compatibility claims
    - Audit all "100% compatible" claims
    - Document actual compatibility level
    - _Requirements: 21.2_
  - [x] 33.3 Document implemented vs planned features
    - Create feature matrix
    - Mark experimental features
    - _Requirements: 21.3_
  - [x] 33.4 Add reproducible benchmarks
    - Create benchmark suite
    - Document how to run
    - _Requirements: 21.4, 37.1, 37.2, 37.3_

- [x] 34. Cross-Platform Testing
  - [x] 34.1 Set up CI for Windows, macOS, Linux
    - GitHub Actions matrix
    - _Requirements: 38.1_
  - [x] 34.2 Write property test for path handling
    - **Property 12: Cross-Platform Path Handling**
    - **Validates: Requirements 38.2, 38.3**
  - [x] 34.3 Fix platform-specific issues
    - Path separators
    - Line endings
    - _Requirements: 38.2, 38.3, 38.4_

- [x] 35. Final Checkpoint
  - Ensure all tests pass on all platforms
  - Verify >90% code coverage
  - Run full benchmark suite
  - _Requirements: 42.1, 42.2, 42.3, 42.4, 42.5_

## Notes

- All tasks including property-based tests are required for comprehensive coverage
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases

## Estimated Timeline

| Phase | Duration | Focus |
|-------|----------|-------|
| Phase 1 | Weeks 1-4 | Runtime Foundation |
| Phase 2 | Weeks 5-8 | Runtime Completion |
| Phase 3 | Weeks 9-10 | Module System |
| Phase 4 | Weeks 11-12 | Bundler Improvements |
| Phase 5 | Weeks 13-14 | Package Manager |
| Phase 6 | Weeks 15-16 | Test Runner |
| Phase 7 | Weeks 17-18 | Polish & Docs |

Total: 18 weeks for full production readiness
