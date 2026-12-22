# Miam Africa API

Rust API built with Axum. This service owns application business rules and exposes the versioned HTTP API.

## Requirements

- Rust stable (see the workspace toolchain file)
- PostgreSQL 15+ (optional for local health checks; required for readiness and recipe data)

## Run locally

```bash
cp ../../.env.example ../../.env
cargo run -p miam-africa-api
```

The API listens on `0.0.0.0:8080` by default.

- `GET /healthz`: process liveness (does not require PostgreSQL)
- `GET /readyz`: readiness; returns 503 until PostgreSQL is configured and reachable
- `GET /api/v1/`: API identity endpoint

When `DATABASE_URL` is set, the service opens a PostgreSQL pool and applies versioned SQL migrations at startup. Never commit real credentials.

## Checks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
