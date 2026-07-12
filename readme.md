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

4. Scan request:

```bash
curl -X POST http://127.0.0.1:4001/api/v1/scans \
  -H 'Content-Type: application/json' \
  -d '{"url":"https://example.com"}'
```

## Folder map

```txt
src/
  api/         HTTP handlers and route wiring
  domain/      request/response types used by the API
  scanner/     scanning logic and reusable security rules
  app.rs       app router and shared state
  config.rs    environment-based configuration
  error.rs     shared application error type
  main.rs      process entrypoint
```

## What this scaffold already does

- exposes `GET /health`
- exposes `POST /api/v1/scans`
- fetches a target URL with `reqwest`
- analyzes a small set of CORS and security header rules
- normalizes the result into a frontend-friendly JSON shape

## What it does not do yet

- async job queue
- PDF generation
- persistent scan history
- full TLS certificate inspection
- external tool adapters such as ZAP or Nuclei
