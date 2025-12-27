# Requirements Document: DX JavaScript Tooling Quality Fixes

## Introduction

This specification addresses 24 critical weaknesses identified in the DX JavaScript tooling codebase. The codebase consists of a runtime, bundler, package manager, test runner, compatibility layer, and project manager - all written in Rust. The current state shows significant gaps between documented claims and actual implementation, including stub functions, invalid configurations, crash-prone code, and missing core features.

## Glossary

- **Runtime**: The dx-js-runtime crate that executes JavaScript/TypeScript code
- **Bundler**: The dx-bundle workspace that bundles JavaScript modules
- **Package_Manager**: The dx-pkg workspace that manages npm-compatible packages
- **Test_Runner**: The dx-test workspace that runs JavaScript tests
- **Compatibility_Layer**: The dx-compat crates providing Node.js/Bun API compatibility
- **Stub_Function**: A function that returns a placeholder value without real implementation
- **Property_Test**: A test that verifies properties hold across many generated inputs
- **MIR**: Mid-level Intermediate Representation used in the compiler
- **NaN_Boxing**: A technique to encode multiple value types in 64-bit floats

## Requirements

### Requirement 1: Implement Core JavaScript Object Methods

**User Story:** As a developer, I want Object methods to work correctly, so that I can use standard JavaScript patterns in my code.

#### Acceptance Criteria

1. WHEN `Object.keys()` is called with an object THEN the Runtime SHALL return an array containing all enumerable property names
2. WHEN `Object.values()` is called with an object THEN the Runtime SHALL return an array containing all enumerable property values
3. WHEN `Object.entries()` is called with an object THEN the Runtime SHALL return an array of [key, value] pairs
4. WHEN `Object.assign()` is called with target and sources THEN the Runtime SHALL copy all enumerable properties from sources to target
5. WHEN `Object.freeze()` is called with an object THEN the Runtime SHALL prevent modifications to that object
6. IF any Object method receives a non-object argument THEN the Runtime SHALL throw a TypeError with descriptive message

---

### Requirement 2: Implement Core JavaScript Array Methods

**User Story:** As a developer, I want Array constructor methods to work correctly, so that I can create arrays using standard patterns.

#### Acceptance Criteria

1. WHEN `Array.from()` is called with an iterable THEN the Runtime SHALL return a new array with elements from the iterable
2. WHEN `Array.of()` is called with arguments THEN the Runtime SHALL return a new array containing those arguments
3. WHEN `Array.isArray()` is called THEN the Runtime SHALL return true for arrays and false otherwise
4. WHEN array literal syntax `[a, b, c]` is used THEN the Runtime SHALL allocate and return a proper array object
5. IF `Array.from()` receives a non-iterable THEN the Runtime SHALL throw a TypeError

---

### Requirement 3: Implement JSON Parsing and Serialization

**User Story:** As a developer, I want JSON.parse and JSON.stringify to work correctly, so that I can handle JSON data.

#### Acceptance Criteria

1. WHEN `JSON.parse()` is called with valid JSON string THEN the Runtime SHALL return the corresponding JavaScript value
2. WHEN `JSON.stringify()` is called with a value THEN the Runtime SHALL return a valid JSON string representation
3. IF `JSON.parse()` receives invalid JSON THEN the Runtime SHALL throw a SyntaxError with line and column information
4. WHEN `JSON.stringify()` encounters circular references THEN the Runtime SHALL throw a TypeError
5. FOR ALL valid JavaScript objects, `JSON.parse(JSON.stringify(obj))` SHALL produce an equivalent object (round-trip property)

---

### Requirement 4: Implement Function Objects and Closures

**User Story:** As a developer, I want arrow functions and function expressions to work correctly, so that I can use callbacks and closures.

#### Acceptance Criteria

1. WHEN an arrow function `() => expr` is defined THEN the Runtime SHALL create a callable function object
2. WHEN a function expression `function() {}` is defined THEN the Runtime SHALL create a callable function object
3. WHEN a closure captures variables from outer scope THEN the Runtime SHALL preserve those bindings
4. WHEN `this` is referenced in an arrow function THEN the Runtime SHALL use the lexically enclosing `this` value
5. WHEN a function is called with arguments THEN the Runtime SHALL pass those arguments correctly
6. IF a non-function is called THEN the Runtime SHALL throw a TypeError

---

### Requirement 5: Implement Object and Array Allocation

**User Story:** As a developer, I want object and array literals to create proper objects, so that I can use standard data structures.

#### Acceptance Criteria

1. WHEN object literal syntax `{a: 1, b: 2}` is used THEN the Runtime SHALL allocate and return a proper object
2. WHEN `new Constructor()` is called THEN the Runtime SHALL allocate an object and call the constructor
3. WHEN member access `obj.prop` is used THEN the Runtime SHALL return the property value or undefined
4. WHEN member assignment `obj.prop = value` is used THEN the Runtime SHALL set the property
5. WHEN computed access `obj[expr]` is used THEN the Runtime SHALL evaluate expr and access that property

---

### Requirement 6: Implement Control Flow Statements

**User Story:** As a developer, I want all control flow statements to work correctly, so that I can write complex logic.

#### Acceptance Criteria

1. WHEN a `for...in` loop is executed THEN the Runtime SHALL iterate over enumerable property names
2. WHEN a `for...of` loop is executed THEN the Runtime SHALL iterate over iterable values
3. WHEN a `switch` statement is executed THEN the Runtime SHALL match cases and execute corresponding blocks
4. WHEN a `try...catch` block encounters an exception THEN the Runtime SHALL execute the catch block
5. WHEN a `finally` block exists THEN the Runtime SHALL always execute it after try/catch
6. WHEN `throw` is executed THEN the Runtime SHALL propagate the exception to the nearest catch

---

### Requirement 7: Implement Promise Methods

**User Story:** As a developer, I want Promise combinators to work correctly, so that I can handle async operations.

#### Acceptance Criteria

1. WHEN `Promise.all()` is called with an array of promises THEN the Runtime SHALL resolve when all resolve or reject when any rejects
2. WHEN `Promise.race()` is called THEN the Runtime SHALL resolve/reject with the first settled promise
3. WHEN `Promise.any()` is called THEN the Runtime SHALL resolve with the first fulfilled promise
4. WHEN `Promise.allSettled()` is called THEN the Runtime SHALL resolve with all settlement results
5. WHEN timer callbacks are scheduled THEN the Runtime SHALL execute them at the appropriate time

---

### Requirement 8: Implement Immortal Cache Loading

**User Story:** As a developer, I want the immortal cache to actually load cached code, so that I get fast cold starts.

#### Acceptance Criteria

1. WHEN a source file has been compiled before THEN the Runtime SHALL load the cached compiled code
2. WHEN the source file has changed THEN the Runtime SHALL recompile and update the cache
3. WHEN the cache is corrupted THEN the Runtime SHALL recompile and rebuild the cache
4. THE cache hit rate SHALL be measurable and logged when verbose mode is enabled
5. FOR ALL cached modules, loading from cache SHALL produce identical execution results as fresh compilation

---

### Requirement 9: Implement Compiler Optimizations

**User Story:** As a developer, I want compiler optimizations to actually optimize code, so that I get better performance.

#### Acceptance Criteria

1. WHEN dead code elimination runs THEN the Compiler SHALL remove unreachable code paths
2. WHEN constant folding runs THEN the Compiler SHALL evaluate constant expressions at compile time
3. WHEN loop optimization runs THEN the Compiler SHALL apply loop-invariant code motion
4. WHEN escape analysis runs THEN the Compiler SHALL identify non-escaping allocations
5. THE optimization passes SHALL preserve program semantics (optimized code produces same results)

---

### Requirement 10: Fix Rust Edition Configuration

**User Story:** As a maintainer, I want valid Rust edition configurations, so that the code compiles on standard Rust toolchains.

#### Acceptance Criteria

1. THE bundler workspace SHALL use `edition = "2021"` in Cargo.toml
2. THE package-manager workspace SHALL use `edition = "2021"` in Cargo.toml
3. THE test-runner workspace SHALL use `edition = "2021"` in Cargo.toml
4. ALL workspace members SHALL use consistent Rust edition
5. WHEN `cargo build` is run THEN the build SHALL succeed without edition errors

---

### Requirement 11: Remove Unsafe Unwrap Calls

**User Story:** As a maintainer, I want proper error handling instead of panics, so that the tools don't crash on unexpected input.

#### Acceptance Criteria

1. THE Runtime SHALL NOT use `.unwrap()` in production code paths
2. THE Package_Manager SHALL NOT use `.expect()` in production code paths
3. WHEN an operation can fail THEN the code SHALL use `Result` or `Option` with proper error propagation
4. IF an unrecoverable error occurs THEN the code SHALL log the error and exit gracefully
5. THE test code MAY use `.unwrap()` only in test assertions

---

### Requirement 12: Fix Known Property Test Failures

**User Story:** As a maintainer, I want all property tests to pass, so that I have confidence in correctness.

#### Acceptance Criteria

1. THE property test `prop_xor_patch_efficient_for_similar` SHALL pass for all generated inputs
2. THE property test `prop_affected_transitive` SHALL pass for chain_length = 3
3. ALL property tests in proptest-regressions SHALL be fixed or the regression file cleared
4. WHEN property tests run THEN zero failures SHALL occur
5. THE property test iteration count SHALL be at least 100 for all properties

---

### Requirement 13: Unify Value Representations

**User Story:** As a maintainer, I want a single Value type shared across components, so that data can flow between them.

#### Acceptance Criteria

1. THE Runtime, Test_Runner, and Bundler SHALL share a common Value type definition
2. THE shared Value type SHALL support: undefined, null, boolean, number, string, object, array, function
3. WHEN values are passed between components THEN no conversion SHALL be needed
4. THE Value type SHALL use NaN-boxing for efficient representation
5. THE Value type SHALL be defined in a shared crate that all components depend on

---

### Requirement 14: Implement Proper JSON Parsing for Module Resolution

**User Story:** As a developer, I want package.json parsing to be robust, so that module resolution works correctly.

#### Acceptance Criteria

1. WHEN parsing package.json THEN the Runtime SHALL use a proper JSON parser (serde_json)
2. WHEN the "main" field is present THEN the Runtime SHALL resolve to that file
3. WHEN the "exports" field is present THEN the Runtime SHALL follow Node.js export resolution
4. IF package.json is malformed THEN the Runtime SHALL return a descriptive error
5. WHEN "type": "module" is present THEN the Runtime SHALL treat .js files as ESM

---

### Requirement 15: Implement Zero-Copy File Reading

**User Story:** As a developer, I want zero-copy file reading to actually use memory mapping, so that I get better performance.

#### Acceptance Criteria

1. WHEN reading source files THEN the Runtime SHALL use memory-mapped I/O
2. THE memory-mapped data SHALL be used directly without copying to String
3. WHEN the file is small (<4KB) THEN regular read MAY be used as optimization
4. IF memory mapping fails THEN the Runtime SHALL fall back to regular read
5. THE zero-copy implementation SHALL be measurably faster for large files (>1MB)

---

### Requirement 16: Increase Property Test Iterations

**User Story:** As a maintainer, I want property tests to run sufficient iterations, so that edge cases are caught.

#### Acceptance Criteria

1. ALL property tests SHALL run at least 100 iterations
2. CRITICAL property tests (round-trip, serialization) SHALL run at least 500 iterations
3. THE proptest configuration SHALL be centralized in a shared test utilities module
4. WHEN running in CI THEN iteration count MAY be increased to 1000
5. THE iteration count SHALL be configurable via environment variable

---

### Requirement 17: Add Error Condition Tests

**User Story:** As a maintainer, I want tests for error conditions, so that error handling is verified.

#### Acceptance Criteria

1. EACH public API function SHALL have tests for invalid input
2. EACH parser SHALL have tests for malformed input
3. EACH network operation SHALL have tests for connection failures
4. EACH file operation SHALL have tests for missing/inaccessible files
5. THE error messages SHALL be tested for clarity and actionability

---

### Requirement 18: Add Reproducible Benchmarks

**User Story:** As a maintainer, I want reproducible benchmarks, so that performance claims can be verified.

#### Acceptance Criteria

1. THE repository SHALL contain benchmark scripts that can be run by anyone
2. THE benchmarks SHALL compare against npm, yarn, pnpm, and Bun
3. THE benchmark results SHALL be reproducible within 10% variance
4. THE benchmark methodology SHALL be documented
5. WHEN benchmarks are run THEN results SHALL be output in a standard format (JSON/CSV)

---

### Requirement 19: Normalize Dependency Versions

**User Story:** As a maintainer, I want consistent dependency versions, so that builds are reproducible.

#### Acceptance Criteria

1. THE thiserror dependency SHALL use the same version across all workspaces
2. THE bincode dependency SHALL use a stable release (not release candidate)
3. THE tokio dependency SHALL use the same version across all workspaces
4. ALL workspace dependencies SHALL be defined in workspace Cargo.toml
5. WHEN dependencies are updated THEN all workspaces SHALL be updated together

---

### Requirement 20: Replace Magic Numbers with Constants

**User Story:** As a maintainer, I want named constants instead of magic numbers, so that code is readable.

#### Acceptance Criteria

1. ALL hash slice indices SHALL use named constants (e.g., `HASH_PREFIX_LEN = 8`)
2. ALL buffer sizes SHALL use named constants
3. ALL protocol magic numbers SHALL use named constants
4. ALL timeout values SHALL use named constants
5. THE constants SHALL be documented with their purpose

---

### Requirement 21: Implement Workspace Regeneration

**User Story:** As a developer, I want workspace regeneration to work, so that manifest changes are detected.

#### Acceptance Criteria

1. WHEN package.json files change THEN the Project_Manager SHALL regenerate the workspace manifest
2. THE regeneration SHALL detect added/removed packages
3. THE regeneration SHALL update dependency graphs
4. IF regeneration fails THEN a descriptive error SHALL be returned
5. THE regeneration SHALL be incremental (only process changed files)

---

### Requirement 22: Implement Conditional Branching in Loops

**User Story:** As a developer, I want loop conditions to be evaluated, so that loops terminate correctly.

#### Acceptance Criteria

1. WHEN a `for` loop has a test condition THEN the Compiler SHALL generate conditional branch
2. WHEN a `while` loop condition is false THEN the loop body SHALL NOT execute
3. WHEN a `do...while` loop condition is false THEN the loop SHALL exit after one iteration
4. THE loop condition SHALL be re-evaluated on each iteration
5. FOR ALL loops, the generated code SHALL match JavaScript semantics

---

### Requirement 23: Implement Try-Catch-Finally

**User Story:** As a developer, I want exception handling to work correctly, so that I can handle errors.

#### Acceptance Criteria

1. WHEN an exception is thrown in try block THEN the catch block SHALL execute
2. WHEN catch block has a parameter THEN it SHALL receive the thrown value
3. WHEN finally block exists THEN it SHALL execute regardless of exception
4. WHEN exception is not caught THEN it SHALL propagate to caller
5. WHEN `throw` is executed THEN execution SHALL transfer to nearest catch

---

### Requirement 24: Complete Package Manager Implementation

**User Story:** As a developer, I want the package manager to be fully functional, so that I can manage dependencies.

#### Acceptance Criteria

1. THE Package_Manager SHALL implement parallel fetching (Task 7)
2. THE Package_Manager SHALL implement SIMD verification (Task 8)
3. THE Package_Manager SHALL implement dependency resolution (Task 9)
4. THE Package_Manager SHALL implement npm compatibility (Task 11)
5. THE Package_Manager SHALL implement instant linking (Task 13)
6. THE Package_Manager SHALL implement CLI commands (Task 17)
7. THE version parser SHALL support `||` (OR) syntax for version ranges
