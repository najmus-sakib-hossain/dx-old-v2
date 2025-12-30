# Implementation Plan: dx-security

## Overview

This plan implements the dx-security crate following a bottom-up approach: core data structures first, then scanning engines, then integration layers. Property-based tests are placed close to implementations to catch errors early.

## Tasks

- [-] 1. Set up project structure and core types
  - [-] 1.1 Create crate structure with modules: score, index, scanner, mapper, rules, diff, graph, signer, stream, pool
    - Define module hierarchy in lib.rs
    - Create placeholder files for each module
    - _Requirements: All_
  - [ ] 1.2 Define core error types and result aliases
    - Implement SecurityError enum with thiserror
    - Define Result<T> = Result<T, SecurityError>
    - _Requirements: Error Handling_
  - [ ] 1.3 Define core data structures (ScanFindings, SecurityScore, Vulnerability, etc.)
    - Implement #[repr(C)] structs for binary compatibility
    - Add serde derives for JSON fallback
    - _Requirements: 1.1, 2.1, 8.2_

- [ ] 2. Implement Security Score Calculator
  - [ ] 2.1 Implement calculate_score function
    - Apply penalty formula: -25 critical, -10 high, -50 secrets
    - Apply bonuses: +5 inoculation, +5 xor_verified
    - Clamp result to [0, 100]
    - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7_
  - [ ] 2.2 Write property test for score calculation invariants
    - **Property 1: Score Calculation Invariants**
    - **Validates: Requirements 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7**
  - [ ] 2.3 Implement Ed25519 signing for SecurityScore
    - Use ed25519-dalek for signing
    - Include timestamp and git_hash in signed payload
    - _Requirements: 8.1, 8.2_
  - [ ] 2.4 Write property test for cryptographic signing round-trip
    - **Property 8: Cryptographic Signing Round-Trip**
    - **Validates: Requirements 8.1, 8.2, 8.3, 8.4**

- [ ] 3. Checkpoint - Core scoring complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 4. Implement Binary Vulnerability Index
  - [ ] 4.1 Implement perfect hashing for package lookups
    - Use xxhash for fast hashing
    - Implement minimal perfect hash function
    - _Requirements: 2.2, 2.3_
  - [ ] 4.2 Implement memory-mapped database loading
    - Use memmap2 for zero-copy access
    - Define binary header format (DXV magic, version, entry_count)
    - _Requirements: 2.1, 2.5_
  - [ ] 4.3 Implement O(1) vulnerability lookup
    - Direct offset calculation from hash
    - Return Option<&Vulnerability>
    - _Requirements: 2.2_

- [ ] 5. Implement SIMD Secret Scanner
  - [ ] 5.1 Implement scalar fallback scanner
    - Pattern matching for API keys, tokens, passwords
    - Return SecretFinding with file_path, byte_offset, line_number
    - _Requirements: 3.3, 3.4_
  - [ ] 5.2 Implement AVX2 SIMD scanner
    - Process 32 bytes per iteration
    - Use _mm256 intrinsics for parallel comparison
    - _Requirements: 3.1_
  - [ ] 5.3 Implement runtime SIMD detection and fallback
    - Detect AVX-512, AVX2, NEON at runtime
    - Select optimal implementation
    - _Requirements: 3.2_
  - [ ] 5.4 Write property test for secret detection accuracy
    - **Property 2: Secret Detection Accuracy**
    - **Validates: Requirements 3.3, 3.4**
  - [ ] 5.5 Write property test for no false positives
    - **Property 3: Secret Scanner No False Positives**
    - **Validates: Requirements 3.5**
  - [ ] 5.6 Write property test for SIMD fallback consistency
    - **Property 4: SIMD Fallback Consistency**
    - **Validates: Requirements 3.2**

- [ ] 6. Checkpoint - Scanner engines complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 7. Implement Memory Mapper
  - [ ] 7.1 Implement single file memory mapping
    - Use memmap2::Mmap for zero-copy access
    - Handle file access errors gracefully
    - _Requirements: 4.1_
  - [ ] 7.2 Implement directory recursive mapping
    - Walk directory tree
    - Map files in parallel using rayon
    - _Requirements: 4.1, 4.2_

- [ ] 8. Implement Differential Scanner
  - [ ] 8.1 Implement Blake3 file hashing
    - Compute hash for mapped file content
    - Store in HashMap<PathBuf, [u8; 32]>
    - _Requirements: 6.1_
  - [ ] 8.2 Implement XOR change detection
    - Compare new hash with cached hash using XOR
    - Return cached result if unchanged
    - _Requirements: 6.2, 6.3_
  - [ ] 8.3 Write property test for cache correctness
    - **Property 5: Differential Scanning Cache Correctness**
    - **Validates: Requirements 6.2**

- [ ] 9. Implement Binary Dependency Graph
  - [ ] 9.1 Implement Cargo.lock parser
    - Parse TOML format into DepNode array
    - Build parent-child relationships
    - _Requirements: 7.1_
  - [ ] 9.2 Implement package-lock.json parser
    - Parse JSON format into DepNode array
    - Handle nested dependencies
    - _Requirements: 7.1_
  - [ ] 9.3 Implement vulnerability propagation
    - Bitwise OR to propagate vulnerable flag to children
    - Traverse graph in topological order
    - _Requirements: 7.3_
  - [ ] 9.4 Write property test for dependency graph round-trip
    - **Property 6: Dependency Graph Round-Trip**
    - **Validates: Requirements 7.1**
  - [ ] 9.5 Write property test for vulnerability propagation
    - **Property 7: Vulnerability Propagation Correctness**
    - **Validates: Requirements 7.3**

- [ ] 10. Checkpoint - Data layer complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 11. Implement Binary Rule Fusion Engine
  - [ ] 11.1 Define rule bytecode format
    - OpCode enum: Match, Jump, Accept, Reject
    - CompiledRule struct with opcode, mask, offset
    - _Requirements: 5.4_
  - [ ] 11.2 Implement YAML rule compiler
    - Parse YAML rule definitions
    - Compile to binary state machine
    - _Requirements: 5.1_
  - [ ] 11.3 Implement rule VM executor
    - Execute compiled rules against byte stream
    - Return RuleMatch results
    - _Requirements: 5.2_
  - [ ] 11.4 Write property test for rule compilation round-trip
    - **Property 10: Rule Compilation Round-Trip**
    - **Validates: Requirements 5.1**

- [ ] 12. Implement Thread Pool
  - [ ] 12.1 Implement lock-free ring buffer
    - Fixed-size circular buffer for jobs
    - Atomic head/tail pointers
    - _Requirements: 12.2_
  - [ ] 12.2 Implement thread-per-core worker pool
    - Detect physical core count
    - Pin threads to cores
    - _Requirements: 12.1, 12.4_
  - [ ] 12.3 Implement job submission and completion
    - Submit ScanJob, receive JobHandle
    - Wait for completion with join()
    - _Requirements: 12.3_

- [ ] 13. Implement Streaming Protocol (HBSP)
  - [ ] 13.1 Define HBSP packet format
    - 8-byte header: magic, version, type, length
    - Compressed payload using lz4
    - _Requirements: 9.1_
  - [ ] 13.2 Implement finding emitter
    - Emit findings as they are discovered
    - Support terminal, file, network outputs
    - _Requirements: 9.3, 9.4_

- [ ] 14. Checkpoint - Core engine complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 15. Implement CLI Integration
  - [ ] 15.1 Implement SecurityCommand struct
    - Parse CLI arguments: path, fail-under, sign, output, format
    - _Requirements: 11.1, 11.2_
  - [ ] 15.2 Implement scan orchestration
    - Coordinate mapper, scanners, index, graph
    - Aggregate findings and calculate score
    - _Requirements: 10.1_
  - [ ] 15.3 Implement threshold checking and exit codes
    - Exit 0 if score >= threshold
    - Exit 1 if score < threshold
    - Exit 2 on runtime error
    - _Requirements: 11.3_
  - [ ] 15.4 Write property test for CLI threshold exit code
    - **Property 9: CLI Threshold Exit Code**
    - **Validates: Requirements 11.1, 11.3**

- [ ] 16. Implement dx-serializer Integration
  - [ ] 16.1 Implement .dxs binary report format
    - Use dx-serializer for zero-copy serialization
    - Define BinaryReport and BinaryFinding structs
    - _Requirements: 10.2_
  - [ ] 16.2 Implement report export/import
    - Export signed reports to .dxs files
    - Import and verify .dxs files
    - _Requirements: 8.1, 10.2_

- [ ] 17. Implement dx-markdown Integration
  - [ ] 17.1 Implement markdown report generator
    - Use dx-markdown for formatting
    - Generate score summary, findings table, remediation
    - _Requirements: 10.3_

- [ ] 18. Checkpoint - CLI integration complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 19. Implement VS Code Extension Integration
  - [ ] 19.1 Create extension API module
    - Define ExtensionApi trait
    - Implement get_score, get_file_findings, subscribe
    - _Requirements: 10.4, 10.5_
  - [ ] 19.2 Add extension TypeScript bindings
    - Create TypeScript types for API
    - Implement status bar provider
    - _Requirements: 10.4_
  - [ ] 19.3 Implement inline secret highlighting
    - Provide decoration ranges for detected secrets
    - Support quick-fix code actions
    - _Requirements: 10.5, 10.6_

- [ ] 20. Update workspace configuration
  - [ ] 20.1 Add dx-security to workspace Cargo.toml
    - Add to members list
    - Add workspace dependency entry
    - _Requirements: 10.1_
  - [ ] 20.2 Add dx-security dependency to dx-cli
    - Import and wire up security subcommand
    - _Requirements: 10.1_

- [ ] 21. Final checkpoint - All tests pass
  - Ensure all tests pass, ask the user if questions arise.
  - Verify dx-cli integration works
  - Verify extension builds successfully

## Notes

- All tasks including property tests are required for comprehensive coverage
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
