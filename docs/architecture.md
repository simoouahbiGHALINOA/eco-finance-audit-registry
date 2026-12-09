# Architecture

## Registry records

`PortfolioAuditEvent` captures a unique event ID, portfolio ID, ISO effective date, and one of three typed portfolio operations. `AuditRegistry::record` validates an event before appending it and assigns the next sequence. Invalid input leaves history unchanged.

## Read and verify

`history()` returns an immutable slice. `verify()` confirms each record's sequence, required identifiers, calendar date, and unique event ID. The registry is deliberately in-memory; its checks are not a cryptographic digest chain and cannot establish tamper resistance after process exit.

## Scope

The record vocabulary covers positions reconciliation, cash-activity recording, and statement preparation. This is operational metadata only, with no trade execution, payment integration, credential storage, or advice logic.
