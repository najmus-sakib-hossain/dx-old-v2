# Requirements Document

## Introduction

dx-security is a binary-level security scanner designed for the DX ecosystem. It provides O(1) vulnerability detection through memory-mapped binary analysis, SIMD-accelerated secret scanning, and cryptographic attestation. The crate integrates with dx-serializer for binary formats, dx-markdown for report generation, and will be exposed through both the dx-cli and VS Code extension.

## Glossary

- **BVI (Binary_Vulnerability_Index)**: Memory-mapped binary database for O(1) CVE lookups using perfect hashing
- **SIMD_Scanner**: Secret scanner using AVX-512/NEON instructions for parallel byte processing
- **BRFE (Binary_Rule_Fusion_Engine)**: Compiled binary state machine for rule execution
- **BDG (Binary_Dependency_Graph)**: Flat binary array representation of dependency trees
- **CTSP (Compile_Time_Security_Policy)**: Procedural macros for compile-time security checks
- **Security_Score**: Cryptographically signed score (0-100) representing codebase security posture
- **DXS_Artifact**: Ed25519-signed binary security report file
- **HBSP (Hyper_Binary_Security_Protocol)**: Streaming protocol for real-time findings

## Requirements

### Requirement 1: Security Scoring System

**User Story:** As a developer, I want a deterministic security score (0-100), so that I can objectively measure my codebase's security posture.

#### Acceptance Criteria

1. THE Security_Score_Calculator SHALL compute a score from 0 to 100 based on scan findings
2. WHEN a critical CVE is detected, THE Security_Score_Calculator SHALL deduct 25 points per finding
3. WHEN a high-severity CVE is detected, THE Security_Score_Calculator SHALL deduct 10 points per finding
4. WHEN a leaked secret is detected, THE Security_Score_Calculator SHALL deduct 50 points per finding
5. WHEN binary inoculation is active, THE Security_Score_Calculator SHALL add 5 bonus points
6. WHEN supply chain XOR verification passes, THE Security_Score_Calculator SHALL add 5 bonus points
7. THE Security_Score_Calculator SHALL clamp the final score between 0 and 100

### Requirement 2: Binary Vulnerability Index

**User Story:** As a security engineer, I want O(1) CVE lookups, so that vulnerability scanning completes in milliseconds instead of seconds.

#### Acceptance Criteria

1. THE BVI SHALL store vulnerability data in a memory-mapped binary format
2. WHEN a package hash is provided, THE BVI SHALL return vulnerability information in O(1) time
3. THE BVI SHALL use perfect minimal hashing for direct offset calculation
4. THE BVI SHALL store severity scores as u8 values instead of parsed strings
5. THE BVI SHALL support database sizes under 60MB (vs 200MB JSON equivalents)

### Requirement 3: SIMD Secret Scanner

**User Story:** As a developer, I want fast secret detection, so that leaked API keys and credentials are caught before commit.

#### Acceptance Criteria

1. THE SIMD_Scanner SHALL process 64 bytes per CPU cycle using AVX-512 instructions
2. WHEN AVX-512 is unavailable, THE SIMD_Scanner SHALL fall back to AVX2 or NEON
3. THE SIMD_Scanner SHALL detect common secret patterns (API keys, tokens, passwords)
4. THE SIMD_Scanner SHALL report the file path and byte offset of detected secrets
5. WHEN scanning completes, THE SIMD_Scanner SHALL return zero false positives for known safe patterns

### Requirement 4: Memory-Mapped Codebase Scanning

**User Story:** As a developer working on large repositories, I want memory-efficient scanning, so that my system doesn't run out of RAM.

#### Acceptance Criteria

1. THE Memory_Mapper SHALL map repository files into virtual memory without user-space copying
2. WHEN scanning 10,000 files, THE Memory_Mapper SHALL complete in under 2 seconds
3. THE Memory_Mapper SHALL use OS kernel paging for efficient memory management
4. THE Memory_Mapper SHALL support incremental scanning of changed files only

### Requirement 5: Binary Rule Fusion Engine

**User Story:** As a security team lead, I want custom security rules, so that I can enforce organization-specific policies.

#### Acceptance Criteria

1. THE BRFE SHALL compile rules into binary state machine format (.dxr files)
2. THE BRFE SHALL execute rules as VM instruction streams
3. WHEN loading rules, THE BRFE SHALL complete in under 10ms (vs 100ms+ for YAML parsing)
4. THE BRFE SHALL support rule format: [OpCode: u8][Mask: u64][Offset: u16]

### Requirement 6: XOR Differential Scanning

**User Story:** As a CI/CD engineer, I want incremental scanning, so that unchanged files are not re-scanned.

#### Acceptance Criteria

1. THE Differential_Scanner SHALL compute Blake3 hashes for all scanned files
2. WHEN a file hash matches the cached hash, THE Differential_Scanner SHALL skip full scanning
3. THE Differential_Scanner SHALL use XOR comparison for O(1) change detection
4. THE Differential_Scanner SHALL maintain a Merkle-tree cache structure

### Requirement 7: Binary Dependency Graph

**User Story:** As a developer, I want fast dependency vulnerability analysis, so that transitive vulnerabilities are detected quickly.

#### Acceptance Criteria

1. THE BDG SHALL convert lockfiles (package-lock.json, Cargo.lock) into flat binary arrays
2. THE BDG SHALL represent nodes as: struct Node { id: u32, version: u32, parent: u32, flags: u8 }
3. WHEN analyzing vulnerability propagation, THE BDG SHALL use bitwise OR operations
4. THE BDG SHALL analyze 100k+ dependencies in under 10ms

### Requirement 8: Cryptographic Report Attestation

**User Story:** As a security auditor, I want tamper-proof reports, so that scan results cannot be forged.

#### Acceptance Criteria

1. THE Report_Signer SHALL produce .dxs artifacts signed with Ed25519
2. THE Report_Signer SHALL include: score, timestamp, git_hash, and signature in each artifact
3. WHEN verifying a report, THE Report_Verifier SHALL validate the Ed25519 signature
4. IF signature verification fails, THEN THE Report_Verifier SHALL reject the report

### Requirement 9: Binary Streaming Protocol

**User Story:** As a developer, I want real-time scan feedback, so that I see findings as they are discovered.

#### Acceptance Criteria

1. THE HBSP SHALL stream findings with 8-byte headers plus compressed payloads
2. THE HBSP SHALL reduce report sizes by 90% compared to JSON/SARIF
3. WHEN a finding is detected, THE HBSP SHALL emit it within 1ms
4. THE HBSP SHALL support streaming to terminal, dashboard, and file outputs

### Requirement 10: DX Ecosystem Integration

**User Story:** As a DX user, I want security scanning integrated with existing tools, so that I have a unified workflow.

#### Acceptance Criteria

1. THE dx_security_cli SHALL integrate with dx-cli as a subcommand (dx security scan)
2. THE dx_security_cli SHALL use dx-serializer for binary report serialization
3. THE dx_security_cli SHALL use dx-markdown for human-readable report generation
4. THE VS_Code_Extension SHALL display security scores in the editor status bar
5. THE VS_Code_Extension SHALL highlight detected secrets inline
6. THE VS_Code_Extension SHALL provide quick-fix actions for common vulnerabilities

### Requirement 11: CI/CD Integration

**User Story:** As a DevOps engineer, I want CI/CD gates, so that insecure code cannot be deployed.

#### Acceptance Criteria

1. THE dx_security_cli SHALL support --fail-under <score> flag for CI gates
2. THE dx_security_cli SHALL support --sign flag for cryptographic attestation
3. WHEN score is below threshold, THE dx_security_cli SHALL exit with non-zero status
4. THE dx_security_cli SHALL output machine-readable results for CI parsing

### Requirement 12: Thread-Per-Core Architecture

**User Story:** As a user with multi-core systems, I want linear scaling, so that scanning utilizes all available CPU cores.

#### Acceptance Criteria

1. THE Thread_Pool SHALL pin one worker thread per physical CPU core
2. THE Thread_Pool SHALL use lock-free ring buffers for job distribution
3. THE Thread_Pool SHALL scale linearly up to 128 cores
4. THE Thread_Pool SHALL avoid lock contention through independent worker queues
