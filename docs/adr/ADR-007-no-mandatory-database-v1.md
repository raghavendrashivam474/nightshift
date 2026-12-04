# ADR-007: No Mandatory Database Engine in v1

- **Status:** Accepted
- **Date:** 2026-04-12
- **Author:** NIGHTSHIFT Core Engineering
- **Context:** Milestone NS-00 Foundation

## Context
Foundational applications often prematurely introduce relational or embedded database engines (e.g., SQLite, sled, rocksdb) to store modest amounts of state or configuration, introducing build complexity, native C compilation dependencies, and file locking issues.

## Decision
NIGHTSHIFT v1 will **not require a database engine**. State, rollback journals, discovery caches, and configuration profiles are stored as structured, human-readable files (JSON, TOML) in platform-standard application data paths (`%LOCALAPPDATA%\nightshift` on Windows). Binary or embedded database engines are deferred until complex relational search or high-volume metrics justify the dependency.

## Alternatives Considered
1. **Embedded SQLite (via rusqlite):** Powerful querying, but adds C compilation dependencies, file-lock contention across concurrent CLI runs, and opaque binary files.
2. **Pure-Rust Embedded KV Store (sled/redb):** No C dependency, but opaque storage prevents transparent manual inspection by developers.

## Consequences
- **Positive:** Human-auditable state files, zero external database dependencies, trivial backups and Git tracking.
- **Negative:** Not optimized for querying millions of records (not required for workstation environment management).