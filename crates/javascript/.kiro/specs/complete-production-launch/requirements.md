# Requirements Document: DX JavaScript Tooling Complete Production Launch

## Introduction

This specification addresses ALL remaining incomplete implementations, stubs, placeholders, and TODOs across the entire DX JavaScript tooling suite to achieve true production readiness for launch. The codebase has solid architecture but contains critical gaps that must be filled before competing with Bun, npm, pnpm, and yarn.

This spec covers complete implementation of:
1. **Runtime**: Replace all placeholder codegen with real implementations
2. **Package Manager**: Complete installation pipeline with real extraction
3. **Bundler**: Production-ready bundling with all features working
4. **Test Runner**: Complete test execution with all features
5. **Compatibility Layer**: Working Node.js/Bun API implementations
6. **Project Manager**: Complete task execution

## Glossary

- **Runtime**: The dx-js-runtime crate that executes JavaScript/TypeScript code
- **Codegen**: Code generation module that compiles MIR to native code via Cranelift
- **Package_Manager**: The dx-pkg workspace that manages npm-compatible packages
- **Bundler**: The dx-bundle workspace that bundles JavaScript modules
- **Test_Runner**: The dx-test workspace for running JavaScript tests
- **Compatibility_Layer**: The dx-compat crates providing Node.js/Bun API compatibility
- **Project_Manager**: The project-manager crate for task orchestration
- **MIR**: Mid-level Intermediate Representation used in the compiler
- **JIT**: Just-In-Time compilation for native code generation
- **DXP**: DX Package format (binary package format)
- **DXRP**: DX Registry Protocol (binary registry protocol)
- **DXL**: DX Lock format (binary lockfile format)

---

## Requirements

### Requirement 1: Complete Runtime Codegen - Object Creation

**User Story:** As a developer, I want JavaScript objects, arrays, and functions to be properly created at runtime, so that my code works correctly.

#### Acceptance Criteria

1. WHEN CreateFunction instruction is executed THEN the Codegen SHALL allocate a proper closure object with captured variables (not return function ID as placeholder)
2. WHEN CreateArray instruction is executed THEN the Codegen SHALL allocate a proper array with all elements initialized (not return element count)
3. WHEN CreateObject instruction is executed THEN the Codegen SHALL allocate a proper object with all properties set (not return property count)
4. WHEN GetThis instruction is executed THEN the Codegen SHALL return the correct `this` binding from the call frame (not NaN)
5. WHEN TypeOf instruction is executed THEN the Codegen SHALL return the correct type string based on runtime type checking (not hardcoded 1.0)
6. WHEN CreateGenerator instruction is executed THEN the Codegen SHALL create a proper generator state machine (not return function ID)
7. WHEN CreatePromise instruction is executed THEN the Codegen SHALL create a proper Promise object with state tracking (not return 1.0)
8. WHEN CreateAsyncFunction instruction is executed THEN the Codegen SHALL create a proper async function wrapper (not return function ID)

---

### Requirement 2: Complete Runtime Codegen - Property Access

**User Story:** As a developer, I want property access and modification to work correctly, so that I can use objects and arrays.

#### Acceptance Criteria

1. WHEN GetProperty instruction is executed THEN the Codegen SHALL retrieve the actual property value from the object (not return NaN)
2. WHEN SetProperty instruction is executed THEN the Codegen SHALL set the property value on the object (not no-op)
3. WHEN GetPropertyDynamic instruction is executed THEN the Codegen SHALL resolve the property name at runtime and retrieve the value
4. WHEN SetPropertyDynamic instruction is executed THEN the Codegen SHALL resolve the property name at runtime and set the value
5. WHEN GetPropertyComputed instruction is executed THEN the Codegen SHALL evaluate the computed key and retrieve the value
6. WHEN SetPropertyComputed instruction is executed THEN the Codegen SHALL evaluate the computed key and set the value
7. WHEN GetCaptured instruction is executed THEN the Codegen SHALL retrieve the captured variable from the closure environment
8. WHEN SetCaptured instruction is executed THEN the Codegen SHALL update the captured variable in the closure environment

---

### Requirement 3: Complete Runtime Codegen - Exception Handling

**User Story:** As a developer, I want try-catch-finally to work correctly, so that I can handle errors.

#### Acceptance Criteria

1. WHEN Throw instruction is executed THEN the Codegen SHALL unwind to the nearest exception handler (not just trap)
2. WHEN SetupExceptionHandler instruction is executed THEN the Codegen SHALL register the catch/finally blocks for unwinding
3. WHEN ClearExceptionHandler instruction is executed THEN the Codegen SHALL remove the exception handler from the stack
4. WHEN GetException instruction is executed THEN the Codegen SHALL return the caught exception value (not NaN)
5. WHEN an exception is thrown THEN the Runtime SHALL execute finally blocks before propagating
6. WHEN no exception handler exists THEN the Runtime SHALL terminate with an uncaught exception error

---

### Requirement 4: Complete Runtime Builtins - Console Timing

**User Story:** As a developer, I want console.time/timeEnd to work, so that I can measure performance.

#### Acceptance Criteria

1. WHEN console.time(label) is called THEN the Runtime SHALL store the current timestamp with the given label
2. WHEN console.timeEnd(label) is called THEN the Runtime SHALL calculate and log the elapsed time since console.time(label)
3. WHEN console.timeLog(label) is called THEN the Runtime SHALL log the current elapsed time without stopping the timer
4. WHEN console.time is called with an existing label THEN the Runtime SHALL warn and restart the timer
5. WHEN console.timeEnd is called with a non-existent label THEN the Runtime SHALL warn that the timer does not exist

---

### Requirement 5: Complete Runtime - Static Class Blocks

**User Story:** As a developer, I want static class blocks to work, so that I can use modern JavaScript class features.

#### Acceptance Criteria

1. WHEN a class contains static blocks THEN the Compiler SHALL execute them during class initialization
2. WHEN multiple static blocks exist THEN the Compiler SHALL execute them in source order
3. WHEN a static block references `this` THEN the Compiler SHALL bind it to the class constructor
4. WHEN a static block throws THEN the Runtime SHALL propagate the exception and prevent class creation

---

### Requirement 6: Complete Runtime - Free Variable Analysis

**User Story:** As a developer, I want closures to capture variables correctly, so that my functions work as expected.

#### Acceptance Criteria

1. WHEN a closure is created THEN the Compiler SHALL perform proper free variable analysis (not capture all variables)
2. WHEN a variable is referenced in a nested function THEN the Compiler SHALL identify it as a free variable
3. WHEN a variable is only used locally THEN the Compiler SHALL NOT capture it in the closure
4. WHEN a captured variable is modified THEN the Runtime SHALL update the shared reference

---

### Requirement 7: Complete Runtime - Module Compilation

**User Story:** As a developer, I want modules to be properly compiled, so that imports and exports work.

#### Acceptance Criteria

1. WHEN a module is loaded THEN the Compiler SHALL perform actual compilation (not create placeholder Module)
2. WHEN parsing imports THEN the Compiler SHALL use proper AST-based parsing (not string search with find())
3. WHEN resolving imports THEN the Resolver SHALL follow Node.js resolution algorithm
4. WHEN a module has circular dependencies THEN the Compiler SHALL handle them correctly

---

### Requirement 8: Complete Package Manager - Installation Pipeline

**User Story:** As a developer, I want `dx install` to actually install packages, so that I can use dependencies.

#### Acceptance Criteria

1. WHEN install is called THEN the Package_Manager SHALL resolve dependencies using the LocalResolver (not return empty vec)
2. WHEN packages are fetched THEN the Package_Manager SHALL download actual tarballs from npm registry
3. WHEN packages are extracted THEN the Package_Manager SHALL decompress and extract tar.gz files (not create stubs)
4. WHEN extraction completes THEN the Package_Manager SHALL preserve file permissions and symlinks
5. WHEN hardlinks are supported THEN the Package_Manager SHALL use them for instant extraction from cache
6. IF extraction fails THEN the Package_Manager SHALL provide a descriptive error message

---

### Requirement 9: Complete Package Manager - DXP Format

**User Story:** As a developer, I want the binary package format to work, so that installations are fast.

#### Acceptance Criteria

1. WHEN DxpBuilder.build() is called THEN the Package_Manager SHALL create a valid DXP package (not panic with todo!())
2. WHEN a DXP package is read THEN the Package_Manager SHALL extract all files correctly
3. WHEN dependencies are stored THEN the Package_Manager SHALL parse them from the package (not return empty vec)
4. WHEN package names are stored THEN the Package_Manager SHALL store actual names (not hash placeholders)

---

### Requirement 10: Complete Package Manager - Registry Protocol

**User Story:** As a developer, I want the registry to work correctly, so that I can download packages.

#### Acceptance Criteria

1. WHEN delta updates are available THEN the Registry SHALL apply them (not skip with TODO comment)
2. WHEN fetching metadata THEN the Registry SHALL parse all fields including dependencies
3. WHEN the registry index is updated THEN the Registry SHALL implement full binary serialization
4. THE Registry SHALL support both npm registry (HTTP+JSON) and DX binary registry (DXRP) protocols

---

### Requirement 11: Complete Package Manager - Speculative Fetching

**User Story:** As a developer, I want predictive fetching to speed up installations.

#### Acceptance Criteria

1. WHEN a package is requested THEN the Fetcher SHALL pre-fetch predicted dependencies (not just log "Would pre-fetch")
2. WHEN Markov predictions are available THEN the Fetcher SHALL use them to prioritize downloads
3. WHEN pre-fetching THEN the Fetcher SHALL run in background without blocking main installation

---

### Requirement 12: Complete Bundler - Source Maps

**User Story:** As a developer, I want source maps to work, so that I can debug bundled code.

#### Acceptance Criteria

1. WHEN a module is compiled THEN the Bundler SHALL generate source maps (not return None)
2. WHEN source maps are generated THEN the Bundler SHALL include correct line/column mappings
3. WHEN bundling multiple modules THEN the Bundler SHALL merge source maps correctly

---

### Requirement 13: Complete Test Runner - Missing Features

**User Story:** As a developer, I want all test runner features to work, so that I can test my code effectively.

#### Acceptance Criteria

1. WHEN watch mode is enabled THEN the Test_Runner SHALL re-run tests on file changes
2. WHEN coverage is requested THEN the Test_Runner SHALL generate coverage reports
3. WHEN snapshot testing is used THEN the Test_Runner SHALL compare against stored snapshots
4. WHEN mocks are needed THEN the Test_Runner SHALL provide mock/spy utilities

---

### Requirement 14: Complete Compatibility Layer - Node.js APIs

**User Story:** As a developer, I want Node.js APIs to work, so that I can run existing Node.js code.

#### Acceptance Criteria

1. WHEN hex encoding is needed THEN the Compatibility_Layer SHALL provide proper hex encode/decode (not placeholder)
2. WHEN base64 encoding is needed THEN the Compatibility_Layer SHALL provide proper base64 encode/decode
3. WHEN crypto APIs are used THEN the Compatibility_Layer SHALL provide working implementations
4. WHEN fs APIs are used THEN the Compatibility_Layer SHALL provide working file system operations

---

### Requirement 15: Complete Project Manager - Task Execution

**User Story:** As a developer, I want the project manager to execute tasks, so that I can automate workflows.

#### Acceptance Criteria

1. WHEN a task is executed THEN the Project_Manager SHALL actually run the command (not return placeholder output)
2. WHEN a task fails THEN the Project_Manager SHALL capture and report the error
3. WHEN tasks have dependencies THEN the Project_Manager SHALL execute them in correct order

---

### Requirement 16: Complete Error Handling

**User Story:** As a developer, I want proper error messages, so that I can debug issues.

#### Acceptance Criteria

1. WHEN Object methods receive non-objects THEN the Runtime SHALL throw TypeError (not return empty array)
2. WHEN JSON.parse receives invalid JSON THEN the Runtime SHALL throw SyntaxError with line/column information
3. WHEN package installation fails THEN the Package_Manager SHALL explain why (not say "Coming soon")
4. ALL error messages SHALL include actionable information for fixing the issue

---

### Requirement 17: Complete Variable Initialization

**User Story:** As a developer, I want all variable initializers to work, so that my declarations are correct.

#### Acceptance Criteria

1. WHEN variable declarations have complex initializers THEN the Compiler SHALL handle all init types (not skip with TODO)
2. WHEN destructuring is used THEN the Compiler SHALL properly extract values
3. WHEN default values are provided THEN the Compiler SHALL use them when source is undefined

---

### Requirement 18: Remove All Stub Implementations

**User Story:** As a maintainer, I want no stub code in production, so that the codebase is reliable.

#### Acceptance Criteria

1. THE codebase SHALL NOT contain any `todo!()` macros in production code paths
2. THE codebase SHALL NOT contain any `unimplemented!()` macros in production code paths
3. THE codebase SHALL NOT contain any placeholder return values (NaN, 0.0, 1.0, empty vec) for real operations
4. THE codebase SHALL NOT contain any "Coming soon" messages in user-facing output
5. ALL TODO comments SHALL be resolved or converted to tracked issues

---

### Requirement 19: Complete Benchmark Verification

**User Story:** As a user, I want verified benchmarks, so that I can trust the performance claims.

#### Acceptance Criteria

1. THE benchmarks SHALL run against actual implementations (not placeholder code)
2. THE benchmark results SHALL be reproducible by anyone
3. THE performance claims in documentation SHALL match actual benchmark results
4. IF a benchmark cannot be verified THEN the claim SHALL be removed from documentation

---

### Requirement 20: Complete Cross-Component Integration

**User Story:** As a developer, I want all components to work together, so that I have a complete toolchain.

#### Acceptance Criteria

1. WHEN dx-js runs a script THEN it SHALL use the complete runtime with all features
2. WHEN dx-pkg installs packages THEN they SHALL be usable by dx-js and dx-bundle
3. WHEN dx-bundle bundles code THEN it SHALL use the same parser and resolver as dx-js
4. WHEN dx-test runs tests THEN it SHALL use the same runtime as dx-js

