# Implementation Plan: Production Readiness

## Overview

This implementation plan transforms dx-www from a prototype into a production-ready web framework. The plan is organized into phases: infrastructure setup, core implementation completion, testing infrastructure, and documentation. Each task builds incrementally on previous work.

## Tasks

- [x] 1. Set up workspace configuration and CI/CD infrastructure
  - [x] 1.1 Configure Cargo workspace with shared dependencies
    - Update root Cargo.toml with workspace members, shared package metadata, and workspace dependencies
    - Define version = "0.1.0", edition = "2024", license = "MIT OR Apache-2.0"
    - Add workspace.dependencies for serde, tokio, anyhow, thiserror, blake3, proptest
    - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_

  - [x] 1.2 Create CI workflow for formatting, linting, and testing
    - Create .github/workflows/ci.yml with fmt, clippy, test, and build jobs
    - Configure matrix builds for ubuntu-latest, macos-latest, windows-latest
    - Add cargo-llvm-cov for coverage reporting
    - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.6, 5.7_

  - [x] 1.3 Create release workflow for crates.io publishing
    - Create .github/workflows/release.yml triggered on version tags
    - Configure cargo publish with proper ordering for workspace dependencies
    - _Requirements: 5.5, 10.5_

- [x] 2. Checkpoint - Verify CI pipeline works
  - Ensure all tests pass, ask the user if questions arise.

- [x] 3. Implement core parser with OXC
  - [x] 3.1 Add OXC dependencies and parser module structure
    - Add oxc_allocator, oxc_parser, oxc_ast to core/Cargo.toml
    - Create parser trait and OxcParser implementation skeleton
    - _Requirements: 1.1_

  - [x] 3.2 Implement TSX/JSX parsing with OXC
    - Implement parse() method using OXC allocator and parser
    - Extract component names, props, children, and expressions from JSX
    - Preserve TypeScript type annotations
    - _Requirements: 1.1, 1.2, 1.3_

  - [x] 3.3 Implement import resolution
    - Parse import declarations and resolve relative/absolute paths
    - Build module dependency graph
    - _Requirements: 1.4_

  - [x] 3.4 Implement error reporting with source locations
    - Convert OXC diagnostics to DxError with file, line, column
    - Provide descriptive error messages
    - _Requirements: 1.5_

  - [x] 3.5 Write property test for parser round-trip
    - **Property 1: Parser Round-Trip Consistency**
    - Generate valid TSX source, parse, print, parse again, verify AST equivalence
    - **Validates: Requirements 1.1, 1.2, 1.3, 1.4, 1.6**

  - [x] 3.6 Write property test for parser error locations
    - **Property 2: Parser Error Location Accuracy**
    - Generate invalid TSX, verify error contains valid line/column within bounds
    - **Validates: Requirements 1.5**

- [x] 4. Implement tree shaking
  - [x] 4.1 Create usage graph data structure
    - Implement UsageGraph with symbols, edges, and entry_points
    - Add methods for adding symbols and references
    - _Requirements: 2.3_

  - [x] 4.2 Implement reachability analysis
    - Implement mark_reachable() using BFS/DFS from entry points
    - Track transitive closure of symbol references
    - _Requirements: 2.3_

  - [x] 4.3 Implement dead code elimination
    - Implement shake() to remove unreachable symbols from modules
    - Remove unused imports and exports
    - _Requirements: 2.1, 2.2_

  - [x] 4.4 Implement statistics reporting
    - Track symbols_removed, bytes_saved, modules_affected
    - Return TreeShakeStats from shake operation
    - _Requirements: 2.4_

  - [x] 4.5 Write property test for reachability preservation
    - **Property 3: Tree Shaking Reachability Preservation**
    - Generate module graphs, verify all reachable symbols preserved
    - **Validates: Requirements 2.1, 2.2, 2.3, 2.5**

  - [x] 4.6 Write property test for statistics accuracy
    - **Property 4: Tree Shaking Statistics Accuracy**
    - Verify reported stats match actual input/output difference
    - **Validates: Requirements 2.4**

- [x] 5. Checkpoint - Verify parser and tree shaking
  - Ensure all tests pass, ask the user if questions arise.

- [x] 6. Complete delta patching implementation
  - [x] 6.1 Review and verify existing delta implementation
    - Audit binary/src/delta.rs for correctness
    - Verify block-based hashing with BLAKE3
    - _Requirements: 3.1, 3.2_

  - [x] 6.2 Add corruption detection
    - Implement base hash verification on apply
    - Return DeltaError::HashMismatch on corruption
    - _Requirements: 3.3_

  - [x] 6.3 Write property test for delta round-trip
    - **Property 5: Delta Patch Round-Trip**
    - Generate random base/target pairs, verify apply(base, generate(base, target)) == target
    - **Validates: Requirements 3.2, 3.4**

  - [x] 6.4 Write property test for delta efficiency
    - **Property 6: Delta Patch Efficiency**
    - Generate similar byte sequences, verify patch smaller than target
    - **Validates: Requirements 3.1, 3.5**

  - [x] 6.5 Write property test for corruption detection
    - **Property 7: Delta Corruption Detection**
    - Generate valid patches, corrupt bytes, verify error returned
    - **Validates: Requirements 3.3**

- [x] 7. Complete reactor I/O implementation
  - [x] 7.1 Define IoDriver trait and common types
    - Create IoDriver trait with submit(), poll(), wake()
    - Define IoOp, IoHandle, IoCompletion types
    - _Requirements: 4.5, 4.6, 4.7_

  - [x] 7.2 Implement epoll driver for Linux
    - Implement EpollDriver using libc epoll_create, epoll_ctl, epoll_wait
    - Handle EPOLLIN, EPOLLOUT, EPOLLERR events
    - _Requirements: 4.2_

  - [x] 7.3 Implement kqueue driver for macOS/BSD
    - Implement KqueueDriver using libc kqueue, kevent
    - Handle EVFILT_READ, EVFILT_WRITE filters
    - _Requirements: 4.3_

  - [x] 7.4 Implement IOCP driver for Windows
    - Implement IocpDriver using windows-sys CreateIoCompletionPort, GetQueuedCompletionStatus
    - Handle overlapped I/O completions
    - _Requirements: 4.4_

  - [x] 7.5 Implement io_uring driver for Linux 5.1+
    - Implement IoUringDriver using io-uring crate
    - Feature-gate behind "io_uring" feature
    - _Requirements: 4.1_

  - [x] 7.6 Implement reactor ignite() with worker threads
    - Spawn worker threads based on CPU count
    - Distribute I/O operations across workers
    - _Requirements: 4.5_

  - [x] 7.7 Write property test for callback invocation
    - **Property 8: Reactor I/O Callback Invocation**
    - Submit operations, verify exactly one callback per completion
    - **Validates: Requirements 4.6, 4.7**

- [x] 8. Checkpoint - Verify delta and reactor
  - Ensure all tests pass, ask the user if questions arise.

- [x] 9. Complete client runtime
  - [x] 9.1 Create JavaScript host function implementations
    - Create client/js/dx-client-host.js with DxClientHost class
    - Implement template operations: host_clone_template, host_cache_template
    - _Requirements: 8.1_

  - [x] 9.2 Implement DOM manipulation host functions
    - Implement host_append, host_remove, host_set_text, host_set_attr, host_toggle_class
    - Maintain node ID to DOM element mapping
    - _Requirements: 8.2_

  - [x] 9.3 Implement event handling host functions
    - Implement host_listen to register DOM event listeners
    - Dispatch events to WASM handlers via handler ID
    - _Requirements: 8.3_

  - [x] 9.4 Implement HTIP stream parser in client
    - Parse HTIP header and validate magic/version
    - Process template definitions and instructions
    - _Requirements: 8.2_

  - [x] 9.5 Implement dirty bit tracking for incremental updates
    - Track which nodes depend on which state
    - Update only affected nodes on state change
    - _Requirements: 8.4_

  - [x] 9.6 Create JavaScript loader/bootstrap script
    - Create client/js/dx-loader.js for WASM initialization
    - Handle fetch, compile, instantiate with host imports
    - _Requirements: 8.5_

  - [x] 9.7 Write property test for HTIP rendering
    - **Property 9: Client HTIP Rendering Correctness**
    - Generate valid HTIP streams, verify DOM matches expected structure
    - **Validates: Requirements 8.2, 8.6**

  - [x] 9.8 Write property test for event dispatch
    - **Property 10: Client Event Dispatch**
    - Register handlers, fire events, verify handler called exactly once
    - **Validates: Requirements 8.3**

  - [x] 9.9 Write property test for incremental updates
    - **Property 11: Client Incremental Updates**
    - Change state, verify only dependent nodes updated
    - **Validates: Requirements 8.4**

- [x] 10. Checkpoint - Verify client runtime
  - Ensure all tests pass, ask the user if questions arise.

- [x] 11. Eliminate unsafe unwrap calls
  - [x] 11.1 Audit and fix unwraps in core crate
    - Replace .unwrap() with ? or .ok_or() in non-test code
    - Use .expect("reason") only for true invariants
    - _Requirements: 7.1, 7.2, 7.4, 7.5_

  - [x] 11.2 Audit and fix unwraps in binary crate
    - Replace .unwrap() with proper error handling
    - _Requirements: 7.1, 7.2, 7.4_

  - [x] 11.3 Audit and fix unwraps in server crate
    - Replace .unwrap() with ? or .expect() for invariants
    - Handle mutex lock failures with try_lock or error propagation
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_

  - [x] 11.4 Audit and fix unwraps in reactor crate
    - Replace .unwrap() with proper error handling
    - _Requirements: 7.1, 7.2, 7.4_

- [x] 12. Complete A11y AST analysis
  - [x] 12.1 Refactor A11y analyzer to use parsed AST
    - Replace string pattern matching with AST traversal
    - Accept ParsedModule as input instead of raw source
    - _Requirements: 11.1_

  - [x] 12.2 Implement missing alt attribute detection
    - Traverse JSX elements, find img without alt
    - Report file, line, column, suggested fix
    - _Requirements: 11.2, 11.6_

  - [x] 12.3 Implement missing label detection
    - Find form inputs without associated labels
    - Check for aria-label, aria-labelledby, or label element
    - _Requirements: 11.3, 11.6_

  - [x] 12.4 Implement invalid ARIA detection
    - Validate ARIA attributes against WAI-ARIA spec
    - Detect invalid roles, states, and properties
    - _Requirements: 11.4, 11.6_

  - [x] 12.5 Implement heading level skip detection
    - Track heading levels in document order
    - Report skips (e.g., h1 to h3)
    - _Requirements: 11.5, 11.6_

  - [x] 12.6 Write property test for A11y rule detection
    - **Property 12: A11y Rule Detection**
    - Generate JSX with known violations, verify all detected
    - **Validates: Requirements 11.2, 11.3, 11.4, 11.5**

  - [x] 12.7 Write property test for error report completeness
    - **Property 13: A11y Error Report Completeness**
    - Verify reports contain file, line, column, rule, fix
    - **Validates: Requirements 11.6**

- [x] 13. Checkpoint - Verify unwrap elimination and A11y
  - Ensure all tests pass, ask the user if questions arise.

- [x] 14. Add benchmark suite
  - [x] 14.1 Set up criterion benchmark infrastructure
    - Add criterion to workspace dev-dependencies
    - Create benches/ directory structure
    - _Requirements: 9.6_

  - [x] 14.2 Implement HTIP serialization benchmarks
    - Benchmark template serialization throughput (bytes/second)
    - _Requirements: 9.1_

  - [x] 14.3 Implement HTIP deserialization benchmarks
    - Benchmark template deserialization throughput (bytes/second)
    - _Requirements: 9.2_

  - [x] 14.4 Implement SSR inflation benchmarks
    - Benchmark server-side rendering (pages/second)
    - _Requirements: 9.3_

  - [x] 14.5 Implement parser benchmarks
    - Benchmark TSX parsing throughput (lines/second)
    - _Requirements: 9.4_

  - [x] 14.6 Implement delta patch benchmarks
    - Benchmark patch generation and application time
    - _Requirements: 9.5_

  - [x] 14.7 Create benchmark CI workflow
    - Create .github/workflows/bench.yml
    - Compare against baseline, detect regressions
    - _Requirements: 9.7_

- [x] 15. Implement proper versioning
  - [x] 15.1 Update all crate versions to 0.1.0
    - Ensure consistent versioning across workspace
    - _Requirements: 10.1_

  - [x] 15.2 Create CHANGELOG.md with proper format
    - Add sections: Added, Changed, Deprecated, Removed, Fixed, Security
    - Include release dates
    - _Requirements: 10.2, 10.3_

  - [x] 15.3 Document version bump process
    - Document when to bump MAJOR, MINOR, PATCH
    - _Requirements: 10.4, 10.5_

- [x] 16. Add integration tests
  - [x] 16.1 Create integration test infrastructure
    - Set up tests/integration/ directory
    - Create test fixtures for sample TSX applications
    - _Requirements: 12.5_

  - [x] 16.2 Implement Hello World integration test
    - Compile minimal TSX through full pipeline
    - Verify HTIP binary is valid
    - _Requirements: 12.1, 12.2_

  - [x] 16.3 Implement Counter App integration test
    - Test state management and event handling
    - Verify SSR output matches expected HTML
    - _Requirements: 12.1, 12.3_

  - [x] 16.4 Implement Form Validation integration test
    - Test form inputs with validation
    - _Requirements: 12.1, 12.3_

  - [x] 16.5 Implement Routing integration test
    - Test multi-page navigation
    - _Requirements: 12.1, 12.3_

  - [x] 16.6 Implement SSR Hydration integration test
    - Test server render to client hydration
    - Verify WASM client can render HTIP stream
    - _Requirements: 12.1, 12.4, 12.6_

- [x] 17. Checkpoint - Verify benchmarks and integration tests
  - Ensure all tests pass, ask the user if questions arise.

- [x] 18. Create documentation and examples
  - [x] 18.1 Create getting-started guide
    - Write installation instructions
    - Include basic usage examples
    - _Requirements: 13.1_

  - [x] 18.2 Generate API documentation
    - Add doc comments to all public types and functions
    - Ensure cargo doc builds without warnings
    - _Requirements: 13.2, 13.5_

  - [x] 18.3 Create example: Todo App
    - Demonstrate forms and state management
    - _Requirements: 13.3, 13.4_

  - [x] 18.4 Create example: Blog with Routing
    - Demonstrate routing and SSR
    - _Requirements: 13.3, 13.4_

  - [x] 18.5 Create example: Dashboard with Auth
    - Demonstrate authentication and guards
    - _Requirements: 13.3, 13.4_

  - [x] 18.6 Create CONTRIBUTING.md
    - Document development setup
    - Include testing and PR guidelines
    - _Requirements: 13.6_

- [x] 19. Security audit preparation
  - [x] 19.1 Document all unsafe code usage
    - Add safety comments to all unsafe blocks
    - Document invariants that must be upheld
    - _Requirements: 14.1, 14.4_

  - [x] 19.2 Add cargo audit to CI
    - Add cargo-audit check to CI workflow
    - _Requirements: 14.2_

  - [x] 19.3 Add forbid(unsafe_code) to safe crates
    - Add #![forbid(unsafe_code)] to crates that don't need unsafe
    - _Requirements: 14.3_

  - [x] 19.4 Create security documentation
    - Document threat model and security assumptions
    - _Requirements: 14.5_

- [x] 20. Final checkpoint - Production readiness verification
  - Ensure all tests pass, ask the user if questions arise.
  - Verify CI pipeline passes on all platforms
  - Verify all property tests pass with 100+ iterations

## Notes

- All tasks including property-based tests are required for comprehensive coverage
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties from the design document
- Unit tests validate specific examples and edge cases
