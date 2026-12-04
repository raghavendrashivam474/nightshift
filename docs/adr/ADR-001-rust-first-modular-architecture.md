# ADR-001: Rust-First Modular Architecture

- **Status:** Accepted
- **Date:** 2026-04-12
- **Author:** NIGHTSHIFT Core Engineering
- **Context:** Milestone NS-00 Foundation

## Context
NIGHTSHIFT requires exceptional runtime performance, zero background CPU/memory overhead, rigorous memory safety, and cross-platform compilation capabilities. Workstation management software often incurs heavy performance penalties when built with interpreted runtimes (e.g., Python, Node.js, Electron) or lacks fine-grained OS interop (e.g., Go with complex Cgo overhead).

## Decision
We adopt **Rust (Edition 2024, MSRV 1.97)** as the primary implementation language for the core engine, adapters, and CLI. The codebase is organized as a single Cargo workspace (`resolver = "3"`) hosting decoupled member crates under `crates/`. Shared domain rules are platform-agnostic, while platform-specific operations are encapsulated in native adapters.

## Alternatives Considered
1. **Go:** Fast compilation and simple concurrency, but runtime GC pauses, higher memory baseline, and friction when interfacing with Win32/COM C-APIs without Cgo overhead.
2. **TypeScript / Node.js:** Fast prototyping, but high memory footprint, slow cold start times (>200ms), and reliance on massive node_modules dependencies.
3. **C++20:** Native performance, but lacks Rust's compile-time memory safety, fearless concurrency, modern build system (`cargo`), and ecosystem package management.

## Consequences
- **Positive:** Sub-10ms CLI cold-start times, deterministic memory consumption, compile-time memory safety, `forbid(unsafe_code)` baseline.
- **Negative:** Steeper learning curve for contributors and strict compile-time borrow checker constraints.