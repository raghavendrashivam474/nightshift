# ADR-002: Trait-Based Platform Adapters

- **Status:** Accepted
- **Date:** 2026-04-12
- **Author:** NIGHTSHIFT Core Engineering
- **Context:** Milestone NS-00 Foundation

## Context
NIGHTSHIFT's long-term roadmap spans Windows 11, Linux, macOS, and Android. Spreading platform conditional checks (`#[cfg(target_os = "...")]`) throughout domain and application logic leads to unmaintainable spaghetti code, brittle unit testing, and difficult platform onboarding.

## Decision
We enforce a strict **Platform Adapter Pattern**. Platform interactions (Registry, filesystems, terminal virtualization, OS themes, process isolation) are defined as pure Rust traits in core/adapter boundaries. Concrete adapter crates implement these traits for each target platform (e.g., `adapters/windows`). Business logic interacts exclusively with trait definitions. Feature availability is discovered dynamically at runtime via capability query flags.

## Alternatives Considered
1. **Scattered `cfg` Blocks:** Inline `#[cfg(windows)]` and `#[cfg(unix)]` within business functions. Rejected due to tight coupling and unreadable code.
2. **Dynamic Plugin Architecture (`.dll` / `.so`):** Loading platform plugins dynamically at runtime. Rejected as unnecessarily complex for a single cohesive workstation binary.

## Consequences
- **Positive:** Domain logic is 100% testable using mock adapters on any OS host. Adding a new OS target requires only implementing defined traits.
- **Negative:** Requires disciplined interface design upfront to ensure traits are sufficiently general across POSIX and Windows paradigms.