# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 0.1.x | ✅ |

## Reporting a Vulnerability

If you discover a security vulnerability, please report it responsibly:

1. **Do not** open a public issue
2. Email security concerns to the maintainers
3. Include detailed steps to reproduce
4. Allow reasonable time for a fix before disclosure

## Security Considerations

### Package Manager

- **Hash verification**: All packages verified with SHA256/BLAKE3
- **TLS only**: HTTPS required for all registry connections
- **No arbitrary code execution**: Lock files are data-only
- **Sandboxed builds**: Build scripts run in isolated environments

### Runtime

- **Memory safety**: Written in Rust with safe abstractions
- **No eval of untrusted code**: User code runs in controlled environment
- **Resource limits**: Configurable memory and CPU limits

### Test Runner

- **Isolated execution**: Tests run in separate processes
- **No network by default**: Network access must be explicitly enabled
- **Temporary directories**: Test artifacts cleaned up automatically

## Best Practices

### For Users

1. Pin dependencies to specific versions
2. Use lock files in production
3. Verify package hashes
4. Keep DX-Py updated

### For Contributors

1. No unsafe code without justification
2. All inputs validated
3. No secrets in code or logs
4. Dependencies audited regularly

## Audit Status

- **cargo-audit**: Clean
- **cargo-deny**: Configured
- **RUSTSEC**: No known vulnerabilities

## Contact

For security concerns, contact the maintainers directly.
