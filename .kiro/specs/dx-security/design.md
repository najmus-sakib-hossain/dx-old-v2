# Design Document: dx-security

## Overview

dx-security is a binary-level security scanner that provides O(1) vulnerability detection through memory-mapped analysis, SIMD-accelerated secret scanning, and cryptographic attestation. The architecture follows the "Zero Parse" philosophy—treating codebases as byte streams rather than parsed text, enabling 50,000x faster CVE lookups and linear multi-core scaling.

The crate integrates deeply with the DX ecosystem:
- **dx-serializer**: Binary report serialization (.dxs format)
- **dx-markdown**: Human-readable report generation
- **dx-cli**: Exposed as `dx security scan` subcommand
- **VS Code Extension**: Real-time security feedback in editor

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────┐
│                           dx-security                                    │
├─────────────────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐    │
│  │   Scanner   │  │    Index    │  │   Scorer    │  │   Report    │    │
│  │   Engine    │  │   (BVI)     │  │   Engine    │  │   Signer    │    │
│  └──────┬──────┘  └──────┬──────┘  └──────┬──────┘  └──────┬──────┘    │
│         │                │                │                │            │
│  ┌──────┴──────┐  ┌──────┴──────┐  ┌──────┴──────┐  ┌──────┴──────┐    │
│  │ SIMD Secret │  │   Perfect   │  │   Score     │  │  Ed25519    │    │
│  │  Patterns   │  │   Hashing   │  │ Calculator  │  │  Signing    │    │
│  └─────────────┘  └─────────────┘  └─────────────┘  └─────────────┘    │
├─────────────────────────────────────────────────────────────────────────┤
│                        Thread Pool (Lock-Free)                          │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐          │
│  │Worker 0 │ │Worker 1 │ │Worker 2 │ │Worker N │ │  ...    │          │
│  │(Core 0) │ │(Core 1) │ │(Core 2) │ │(Core N) │ │         │          │
│  └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘ └─────────┘          │
│       └──────────┬┴──────────┬┴──────────┬┘                            │
│            ┌─────┴─────┐                                                │
│            │Ring Buffer│ (Lock-Free Job Queue)                         │
│            └───────────┘                                                │
├─────────────────────────────────────────────────────────────────────────┤
│                         Memory Mapper                                    │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │  mmap() → Page Cache → L3 Cache → CPU (Zero User-Space Copy)    │   │
│  └─────────────────────────────────────────────────────────────────┘   │
├─────────────────────────────────────────────────────────────────────────┤
│                      Integration Layer                                   │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐    │
│  │dx-serializer│  │ dx-markdown │  │   dx-cli    │  │  VS Code    │    │
│  │  (.dxs)     │  │  (reports)  │  │ (subcommand)│  │ (extension) │    │
│  └─────────────┘  └─────────────┘  └─────────────┘  └─────────────┘    │
└─────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Core Components

#### 1. SecurityScoreCalculator

Computes the deterministic security score (0-100) based on scan findings.

```rust
/// Security scan findings used for score calculation
pub struct ScanFindings {
    pub critical_cves: u32,
    pub high_cves: u32,
    pub medium_cves: u32,
    pub low_cves: u32,
    pub secrets_leaked: u32,
    pub binary_inoculation_active: bool,
    pub supply_chain_xor_verified: bool,
}

/// Cryptographically signed security score
pub struct SecurityScore {
    pub score: u8,
    pub timestamp: u64,
    pub git_hash: [u8; 20],
    pub signature: [u8; 64],
}

pub trait ScoreCalculator {
    /// Calculate score from findings (0-100)
    fn calculate(&self, findings: &ScanFindings) -> u8;
    
    /// Sign the score with Ed25519
    fn sign(&self, score: u8, git_hash: [u8; 20], key: &SigningKey) -> SecurityScore;
    
    /// Verify a signed score
    fn verify(&self, score: &SecurityScore, key: &VerifyingKey) -> bool;
}
```

#### 2. BinaryVulnerabilityIndex

Memory-mapped binary database for O(1) CVE lookups.

```rust
/// Vulnerability entry in the binary index
#[repr(C)]
pub struct Vulnerability {
    pub cve_id: [u8; 16],      // CVE-YYYY-NNNNN format
    pub severity: u8,           // 0=None, 1=Low, 2=Medium, 3=High, 4=Critical
    pub package_hash: u64,      // Perfect hash of package name
    pub version_range: (u32, u32), // Affected version range
}

pub trait VulnerabilityIndex {
    /// O(1) lookup by package hash
    fn lookup(&self, package_hash: u64) -> Option<&Vulnerability>;
    
    /// Load memory-mapped database
    fn load(path: &Path) -> Result<Self, IndexError>;
    
    /// Get database statistics
    fn stats(&self) -> IndexStats;
}
```

#### 3. SimdSecretScanner

SIMD-accelerated secret pattern detection.

```rust
/// Secret finding with location information
pub struct SecretFinding {
    pub pattern_type: SecretType,
    pub file_path: PathBuf,
    pub byte_offset: usize,
    pub line_number: u32,
    pub confidence: f32,
}

pub enum SecretType {
    AwsAccessKey,
    AwsSecretKey,
    GitHubToken,
    GenericApiKey,
    PrivateKey,
    Password,
}

pub trait SecretScanner {
    /// Scan bytes for secrets using SIMD
    fn scan(&self, data: &[u8]) -> Vec<SecretFinding>;
    
    /// Check if AVX-512 is available
    fn has_avx512(&self) -> bool;
    
    /// Get current SIMD mode
    fn simd_mode(&self) -> SimdMode;
}

pub enum SimdMode {
    Avx512,
    Avx2,
    Neon,
    Scalar,
}
```

#### 4. MemoryMapper

Zero-copy file mapping for efficient scanning.

```rust
pub trait MemoryMapper {
    /// Map a file into memory
    fn map_file(&self, path: &Path) -> Result<MappedFile, MapError>;
    
    /// Map entire directory recursively
    fn map_directory(&self, path: &Path) -> Result<MappedDirectory, MapError>;
    
    /// Get mapping statistics
    fn stats(&self) -> MapStats;
}

pub struct MappedFile {
    pub path: PathBuf,
    pub data: Mmap,
    pub size: usize,
}
```

#### 5. BinaryRuleFusionEngine

Compiled rule execution engine.

```rust
/// Compiled rule in binary format
#[repr(C)]
pub struct CompiledRule {
    pub opcode: u8,
    pub mask: u64,
    pub offset: u16,
}

pub trait RuleEngine {
    /// Load compiled rules from .dxr file
    fn load_rules(&mut self, path: &Path) -> Result<(), RuleError>;
    
    /// Execute rules against data
    fn execute(&self, data: &[u8]) -> Vec<RuleMatch>;
    
    /// Compile YAML rules to binary format
    fn compile(yaml_rules: &str) -> Result<Vec<CompiledRule>, CompileError>;
}
```

#### 6. DifferentialScanner

XOR-based incremental scanning with Blake3 hashing.

```rust
pub trait DifferentialScanner {
    /// Check if file has changed since last scan
    fn has_changed(&self, path: &Path, data: &[u8]) -> bool;
    
    /// Update cache with new hash
    fn update_cache(&mut self, path: &Path, hash: [u8; 32]);
    
    /// Get cached result if unchanged
    fn get_cached(&self, path: &Path) -> Option<&ScanResult>;
    
    /// Clear the cache
    fn clear_cache(&mut self);
}
```

#### 7. BinaryDependencyGraph

Flat binary representation of dependency trees.

```rust
/// Node in the binary dependency graph
#[repr(C)]
pub struct DepNode {
    pub id: u32,
    pub version: u32,
    pub parent: u32,
    pub flags: u8,  // bit 0: vulnerable, bit 1: dev-dep, etc.
}

pub trait DependencyGraph {
    /// Parse lockfile into binary graph
    fn from_lockfile(&mut self, path: &Path) -> Result<(), ParseError>;
    
    /// Propagate vulnerability flags using bitwise OR
    fn propagate_vulnerabilities(&mut self, index: &impl VulnerabilityIndex);
    
    /// Get all vulnerable nodes
    fn vulnerable_nodes(&self) -> Vec<&DepNode>;
    
    /// Get node count
    fn node_count(&self) -> usize;
}
```

#### 8. ReportSigner

Ed25519 cryptographic attestation.

```rust
pub trait ReportSigner {
    /// Sign a security report
    fn sign(&self, report: &BinaryReport, key: &SigningKey) -> SignedReport;
    
    /// Verify report signature
    fn verify(&self, report: &SignedReport, key: &VerifyingKey) -> bool;
    
    /// Export to .dxs format
    fn export_dxs(&self, report: &SignedReport, path: &Path) -> Result<(), ExportError>;
}

pub struct SignedReport {
    pub report: BinaryReport,
    pub signature: [u8; 64],
    pub signer_public_key: [u8; 32],
}
```

#### 9. StreamingProtocol (HBSP)

Real-time finding emission.

```rust
/// HBSP packet header
#[repr(C)]
pub struct HbspHeader {
    pub magic: [u8; 2],      // "DX"
    pub version: u8,
    pub finding_type: u8,
    pub payload_len: u32,
}

pub trait StreamingProtocol {
    /// Emit a finding immediately
    fn emit(&mut self, finding: Finding) -> Result<(), StreamError>;
    
    /// Flush buffered findings
    fn flush(&mut self) -> Result<(), StreamError>;
    
    /// Set output target
    fn set_output(&mut self, output: StreamOutput);
}

pub enum StreamOutput {
    Terminal,
    File(PathBuf),
    Network(SocketAddr),
}
```

#### 10. ThreadPool

Lock-free thread-per-core architecture.

```rust
pub trait ThreadPool {
    /// Create pool with one thread per physical core
    fn new() -> Self;
    
    /// Submit a scan job
    fn submit(&self, job: ScanJob) -> JobHandle;
    
    /// Wait for all jobs to complete
    fn join(&self);
    
    /// Get worker count
    fn worker_count(&self) -> usize;
}

pub struct ScanJob {
    pub file: MappedFile,
    pub scanners: ScannerSet,
}
```

### Integration Interfaces

#### dx-cli Integration

```rust
/// CLI subcommand interface
pub struct SecurityCommand {
    pub path: PathBuf,
    pub fail_under: Option<u8>,
    pub sign: bool,
    pub output: Option<PathBuf>,
    pub format: OutputFormat,
}

pub enum OutputFormat {
    Binary,     // .dxs
    Json,
    Markdown,
    Terminal,
}
```

#### VS Code Extension Integration

```rust
/// Extension API for real-time feedback
pub trait ExtensionApi {
    /// Get current security score
    fn get_score(&self) -> u8;
    
    /// Get findings for a specific file
    fn get_file_findings(&self, path: &Path) -> Vec<Finding>;
    
    /// Subscribe to finding updates
    fn subscribe(&self, callback: Box<dyn Fn(Finding)>);
}
```

## Data Models

### Binary Report Format (.dxs)

```rust
#[repr(C)]
pub struct BinaryReport {
    pub magic: [u8; 4],           // "DXS\0"
    pub version: u8,
    pub score: u8,
    pub timestamp: u64,
    pub git_hash: [u8; 20],
    pub findings_count: u32,
    pub findings_offset: u32,     // Offset to findings array
    pub signature: [u8; 64],
}

#[repr(C)]
pub struct BinaryFinding {
    pub finding_type: u8,
    pub severity: u8,
    pub file_hash: u64,
    pub line_number: u32,
    pub column: u16,
    pub message_len: u16,
    // Followed by message bytes
}
```

### Vulnerability Database Format (.dxv)

```rust
#[repr(C)]
pub struct VulnDbHeader {
    pub magic: [u8; 4],           // "DXV\0"
    pub version: u8,
    pub entry_count: u32,
    pub hash_seed: u64,           // For perfect hashing
}
```

### Compiled Rules Format (.dxr)

```rust
#[repr(C)]
pub struct RuleDbHeader {
    pub magic: [u8; 4],           // "DXR\0"
    pub version: u8,
    pub rule_count: u32,
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Score Calculation Invariants

*For any* ScanFindings input, the calculated security score SHALL:
- Always be in the range [0, 100]
- Equal: clamp(100 - (critical_cves × 25) - (high_cves × 10) - (secrets × 50) + (inoculation_bonus) + (xor_bonus), 0, 100)
- Where inoculation_bonus = 5 if binary_inoculation_active, else 0
- Where xor_bonus = 5 if supply_chain_xor_verified, else 0

**Validates: Requirements 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7**

### Property 2: Secret Detection Accuracy

*For any* byte array containing a known secret pattern at offset N, the SIMD_Scanner SHALL detect the secret and report an offset within the pattern's byte range.

**Validates: Requirements 3.3, 3.4**

### Property 3: Secret Scanner No False Positives

*For any* byte array generated from a safe alphabet (alphanumeric without secret-like patterns), the SIMD_Scanner SHALL return an empty findings list.

**Validates: Requirements 3.5**

### Property 4: SIMD Fallback Consistency

*For any* byte array, scanning with AVX-512, AVX2, NEON, or Scalar mode SHALL produce identical findings (same secrets detected at same offsets).

**Validates: Requirements 3.2**

### Property 5: Differential Scanning Cache Correctness

*For any* file content, if the content is scanned twice without modification, the second call to has_changed() SHALL return false.

**Validates: Requirements 6.2**

### Property 6: Dependency Graph Round-Trip

*For any* valid lockfile (Cargo.lock or package-lock.json), parsing into BinaryDependencyGraph and extracting all dependencies SHALL preserve all package names, versions, and parent relationships.

**Validates: Requirements 7.1**

### Property 7: Vulnerability Propagation Correctness

*For any* BinaryDependencyGraph where a parent node is marked vulnerable, after propagate_vulnerabilities(), all transitive children SHALL have their vulnerable flag set.

**Validates: Requirements 7.3**

### Property 8: Cryptographic Signing Round-Trip

*For any* BinaryReport and valid Ed25519 keypair:
- sign(report, private_key) → signed_report
- verify(signed_report, public_key) SHALL return true
- verify(tampered_signed_report, public_key) SHALL return false

**Validates: Requirements 8.1, 8.2, 8.3, 8.4**

### Property 9: CLI Threshold Exit Code

*For any* security score S and threshold T:
- If S < T, the CLI SHALL exit with non-zero status
- If S >= T, the CLI SHALL exit with zero status

**Validates: Requirements 11.1, 11.3**

### Property 10: Rule Compilation Round-Trip

*For any* valid YAML rule definition, compiling to .dxr format and executing against test data SHALL produce the same matches as interpreting the original YAML rules.

**Validates: Requirements 5.1**



## Error Handling

### Error Types

```rust
#[derive(Debug, thiserror::Error)]
pub enum SecurityError {
    #[error("Failed to load vulnerability index: {0}")]
    IndexLoadError(String),
    
    #[error("Failed to map file: {path}")]
    MapError { path: PathBuf, source: std::io::Error },
    
    #[error("Invalid signature")]
    SignatureError,
    
    #[error("Rule compilation failed: {0}")]
    RuleCompileError(String),
    
    #[error("Lockfile parse error: {0}")]
    LockfileParseError(String),
    
    #[error("Score below threshold: {score} < {threshold}")]
    ThresholdError { score: u8, threshold: u8 },
}
```

### Error Handling Strategy

1. **Graceful Degradation**: If SIMD instructions unavailable, fall back to scalar implementation
2. **Partial Results**: If some files fail to map, continue scanning others and report failures
3. **Clear Exit Codes**: 
   - 0: Success, score above threshold
   - 1: Security violations found, score below threshold
   - 2: Runtime error (file access, etc.)

## Testing Strategy

### Unit Tests

Unit tests verify specific examples and edge cases:

- Score calculation with known inputs
- Secret pattern detection for each SecretType
- Lockfile parsing for sample Cargo.lock and package-lock.json
- Ed25519 signing/verification with test keys
- Rule compilation for sample YAML rules

### Property-Based Tests

Property-based tests verify universal properties across generated inputs using the `proptest` crate.

**Configuration**:
- Minimum 100 iterations per property test
- Each test tagged with: **Feature: dx-security, Property N: [property_text]**

**Test Coverage**:

| Property | Generator Strategy |
|----------|-------------------|
| Score Calculation | Random ScanFindings with u32 counts |
| Secret Detection | Byte arrays with embedded known patterns |
| No False Positives | Alphanumeric strings without secret patterns |
| SIMD Consistency | Random byte arrays, compare across modes |
| Cache Correctness | Random file contents, double-scan |
| Dependency Round-Trip | Generated lockfile structures |
| Vulnerability Propagation | Random dependency trees with marked nodes |
| Signing Round-Trip | Random reports, generated keypairs |
| CLI Threshold | Random scores and thresholds |
| Rule Round-Trip | Generated rule definitions |

### Integration Tests

- Full scan of sample repository
- CLI invocation with various flags
- dx-serializer integration for .dxs export
- dx-markdown integration for report generation

## DX Ecosystem Integration Details

### dx-serializer Integration

The .dxs binary format uses dx-serializer for:
- Zero-copy deserialization of reports
- Efficient binary encoding of findings
- Cross-platform compatibility

### dx-markdown Integration

Human-readable reports generated via dx-markdown:
- Security score summary
- Findings table with severity, location, description
- Remediation suggestions
- CI/CD badge generation

### dx-cli Integration

Exposed as subcommand:
```bash
dx security scan [PATH] [OPTIONS]

Options:
  --fail-under <SCORE>   Fail if score below threshold
  --sign                 Sign report with Ed25519
  --output <PATH>        Output file path
  --format <FORMAT>      Output format: binary|json|markdown|terminal
  --config <PATH>        Custom rules configuration
```

### VS Code Extension Integration

Extension features:
- Status bar showing current security score
- Inline decorations for detected secrets
- Problems panel integration for findings
- Quick-fix code actions for common issues
- Real-time scanning on file save
