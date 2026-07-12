# TrustScope Scanner Service

Rust backend scaffold for the TrustScope `Security Scanner` feature.

## Why this service exists

The frontend screen already models:

- scan target
- findings
- raw headers
- audit entries
- summary metrics

This service is the first backend skeleton that can produce that shape from a real URL.

## Quick start

1. Copy `.env.example` values into your shell or env manager.
2. Run:

```bash
cargo run
```

3. Health check:

```bash
curl http://127.0.0.1:4001/health
```

4. Protected scan request:

```bash
curl -X POST http://127.0.0.1:4001/api/v1/scans \
  -H 'Content-Type: application/json' \
  -H 'Authorization: Bearer your-token' \
  -d '{"url":"https://example.com"}'
```

## Access policy

Current deploy recommendation:

- keep `/health` public
- protect `/api/v1/scans` with bearer token auth
- restrict browser origins with `ALLOWED_ORIGINS`
- enable per-client rate limiting for scan requests

Important env values:

```env
API_AUTH_ENABLED=true
SCANNER_API_TOKEN=replace-with-a-long-random-token
ALLOWED_ORIGINS=https://your-frontend-domain.com
RATE_LIMIT_ENABLED=true
RATE_LIMIT_REQUESTS=10
RATE_LIMIT_WINDOW_SECS=60
```

## Scanner backends

### 1. `internal`

Default backend.

What it does:

- Rust `reqwest` request
- input URL validation
- basic CORS / header analysis

This is enough for the current phase-1 scanner flow.

### 2. `nuclei`

Optional Docker-based backend.

What it does:

- runs `projectdiscovery/nuclei` through Docker
- reads JSONL output
- normalizes it into the TrustScope response shape

Important:

- phase-1 validation does **not** require Nuclei
- Nuclei is an additional scanner adapter, not a replacement for the input safety rules
- the same URL validation policy still runs before Nuclei execution

Example env setup:

```bash
SCANNER_BACKEND=nuclei
NUCLEI_ENABLED=true
NUCLEI_DOCKER_BIN=docker
NUCLEI_IMAGE=projectdiscovery/nuclei:latest
```

Example image pull:

```bash
docker pull projectdiscovery/nuclei:latest
```

## Current safety rules

The scanner now blocks a first set of risky targets before sending any upstream request.

Blocked by default:

- `localhost` and `.localhost`
- embedded credentials in URLs
- private IPv4 ranges
- loopback and link-local ranges
- cloud metadata style addresses such as `169.254.169.254`
- unique-local and link-local IPv6 ranges
- redirect following is disabled for the MVP

## Folder map

```txt
src/
  api/         HTTP handlers and route wiring
  domain/      request/response types used by the API
  scanner/     scanning logic, validation, reusable security rules, scanner adapters
  security/    auth middleware and rate limiting
  app.rs       app router and shared state
  config.rs    environment-based configuration
  error.rs     shared application error type
  main.rs      process entrypoint
```

## What this scaffold already does

- exposes `GET /health`
- exposes protected `POST /api/v1/scans`
- validates input URL and blocks risky local/internal targets
- supports bearer token auth for API access
- supports origin allowlisting for browser clients
- supports per-client rate limiting for scan requests
- supports `internal` and `nuclei` scanner backends
- fetches a target URL with `reqwest` or runs Nuclei via Docker
- normalizes the result into a frontend-friendly JSON shape

## What it does not do yet

- per-user auth
- role-based access control
- request body size limiting
- async job queue
- PDF generation
- persistent scan history
- full TLS certificate inspection
- streaming scan progress
