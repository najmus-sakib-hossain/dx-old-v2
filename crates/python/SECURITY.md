# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

If you discover a security vulnerability in DX-Py, please report it responsibly:

1. **Do not** open a public GitHub issue for security vulnerabilities
2. Email security concerns to the maintainers directly
3. Include a detailed description of the vulnerability
4. Provide steps to reproduce if possible

We will acknowledge receipt within 48 hours and provide a detailed response within 7 days.

## Security Considerations

### Package Installation

- All packages are verified using SHA256 checksums before installation
- BLAKE3 hashes are used for content-addressed storage integrity
- TLS is required for all PyPI communications

### Code Execution

- The runtime sandboxes Python code execution
- File system access is restricted to the project directory by default
- Network access follows Python's standard library behavior

### Dependencies

- Dependencies are regularly audited using `cargo audit`
- All direct dependencies are pinned in Cargo.lock
- Security updates are prioritized and released promptly

## Best Practices

When using DX-Py:

1. Always verify package sources before installation
2. Use lock files (`dx-py.lock`) to ensure reproducible builds
3. Review dependencies before adding them to your project
4. Keep DX-Py updated to the latest version
