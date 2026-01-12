# Environment Variable Reference

This document lists all configuration options for dx-www applications.

## Core Configuration

| Variable | Description | Default | Required |
|----------|-------------|---------|----------|
| `DX_ENV` | Environment mode (`development`, `production`) | `development` | No |
| `DX_BIND_ADDRESS` | Server bind address | `127.0.0.1:3000` | No |
| `DX_LOG_LEVEL` | Log level (`trace`, `debug`, `info`, `warn`, `error`) | `info` | No |
| `RUST_LOG` | Rust logging filter | `dx_www=info` | No |

## Authentication

| Variable | Description | Default | Required |
|----------|-------------|---------|----------|
| `DX_AUTH_SECRET` | Secret key for token signing (32+ bytes) | - | Yes (prod) |
| `DX_AUTH_ACCESS_TTL` | Access token TTL in seconds | `900` (15 min) | No |
| `DX_AUTH_REFRESH_TTL` | Refresh token TTL in seconds | `604800` (7 days) | No |
| `DX_AUTH_GRACE_PERIOD` | Token refresh grace period in seconds | `300` (5 min) | No |

## Database

| Variable | Description | Default | Required |
|----------|-------------|---------|----------|
| `DATABASE_URL` | PostgreSQL connection string | - | Yes (if using DB) |
| `DX_DB_POOL_SIZE` | Connection pool size | `10` | No |
| `DX_DB_TIMEOUT` | Query timeout in seconds | `30` | No |

## Security

| Variable | Description | Default | Required |
|----------|-------------|---------|----------|
| `DX_CSRF_SECRET` | CSRF token secret | Auto-generated | No |
| `DX_CSRF_TTL` | CSRF token TTL in seconds | `3600` (1 hour) | No |
| `DX_RATE_LIMIT_AUTH` | Auth endpoint rate limit (requests/minute) | `5` | No |
| `DX_RATE_LIMIT_API` | API endpoint rate limit (requests/second) | `100` | No |
| `DX_RATE_LIMIT_STATIC` | Static file rate limit (requests/second) | `1000` | No |

## SSL/TLS

| Variable | Description | Default | Required |
|----------|-------------|---------|----------|
| `DX_TLS_CERT` | Path to TLS certificate | - | No |
| `DX_TLS_KEY` | Path to TLS private key | - | No |
| `DX_HSTS_MAX_AGE` | HSTS max-age in seconds | `31536000` (1 year) | No |

## Caching

| Variable | Description | Default | Required |
|----------|-------------|---------|----------|
| `DX_CACHE_TTL` | Default cache TTL in seconds | `300` | No |
| `DX_CACHE_STALE_TTL` | Stale-while-revalidate TTL | `60` | No |
| `REDIS_URL` | Redis connection string (for distributed cache) | - | No |

## WebSocket/Sync

| Variable | Description | Default | Required |
|----------|-------------|---------|----------|
| `DX_WS_PING_INTERVAL` | WebSocket ping interval in seconds | `30` | No |
| `DX_WS_TIMEOUT` | WebSocket connection timeout in seconds | `10` | No |
| `DX_WS_MAX_CONNECTIONS` | Maximum concurrent WebSocket connections | `10000` | No |
| `DX_WS_BUFFER_SIZE` | Message buffer size per connection | `1000` | No |

## Monitoring

| Variable | Description | Default | Required |
|----------|-------------|---------|----------|
| `DX_METRICS_ENABLED` | Enable Prometheus metrics | `true` | No |
| `DX_METRICS_PATH` | Metrics endpoint path | `/metrics` | No |
| `DX_HEALTH_PATH` | Health check endpoint path | `/health` | No |

## Example .env File

```bash
# Core
DX_ENV=production
DX_BIND_ADDRESS=0.0.0.0:3000
DX_LOG_LEVEL=info

# Authentication
DX_AUTH_SECRET=your-very-long-secret-key-at-least-32-bytes
DX_AUTH_ACCESS_TTL=900
DX_AUTH_REFRESH_TTL=604800

# Database
DATABASE_URL=postgres://dxwww:password@localhost:5432/dxwww
DX_DB_POOL_SIZE=20
DX_DB_TIMEOUT=30

# Security
DX_RATE_LIMIT_AUTH=5
DX_RATE_LIMIT_API=100

# Caching
REDIS_URL=redis://localhost:6379

# Monitoring
DX_METRICS_ENABLED=true
```

## Environment-Specific Defaults

### Development Mode (`DX_ENV=development`)

- Relaxed CSP headers (allows hot reload)
- HSTS disabled
- Detailed error messages
- Debug logging enabled
- Rate limiting relaxed

### Production Mode (`DX_ENV=production`)

- Strict CSP headers
- HSTS enabled with 1-year max-age
- Generic error messages (no internal details)
- Info-level logging
- Full rate limiting enabled

## Security Best Practices

1. **Never commit secrets to version control**
   - Use `.env` files locally
   - Use environment variables or secrets management in production

2. **Generate strong secrets**
   ```bash
   # Generate a 32-byte secret
   openssl rand -base64 32
   ```

3. **Rotate secrets regularly**
   - Auth secrets should be rotated at least annually
   - CSRF secrets can be rotated more frequently

4. **Use different secrets per environment**
   - Development, staging, and production should have unique secrets

5. **Restrict access to environment files**
   ```bash
   chmod 600 .env
   ```
