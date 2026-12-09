# eco-finance-audit-registry

An in-memory, append-only registry for portfolio operations audit events.

## What it does

`AuditRegistry` records typed operations such as position reconciliation, cash-activity recording, and statement preparation. Events require a unique event ID, a portfolio ID, and a valid calendar date. Each accepted event receives a monotonically increasing sequence; `history()` exposes an immutable slice and `verify()` checks sequence continuity, field validity, and unique event IDs.

This sample registry is intentionally in memory and does not claim cryptographic or durable tamper resistance. Example records are synthetic. It does not execute trades, move money, store credentials, or provide investment or credit advice.

## Run and validate

```powershell
cargo run
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

See [architecture](docs/architecture.md) and the [project overview](docs/index.html).
