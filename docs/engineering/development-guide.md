# NIGHTSHIFT — Engineering & Development Guide

This guide establishes the mandatory engineering standards, toolchain conventions, and local developer workflows for the NIGHTSHIFT repository.

---

## 1. Prerequisites & Toolchain Setup

### Required Environment
* **Operating System:** Windows 11 (MSVC x86_64 target)
* **Shell:** PowerShell 7+ or Windows PowerShell 5.1
* **Rust Toolchain:** Managed via `rustup` according to `rust-toolchain.toml`:
  * **Channel:** `1.97` (Edition 2024, resolver = "3")
  * **Profile:** `minimal`
  * **Required Components:** `rustfmt`, `clippy`
* **Git:** 2.40+ configured with valid `user.name` and `user.email`

### Initial Setup Verification
```powershell
# Verify active rust toolchain matches repository override
rustup show

# Check that required components are available
rustc --version
cargo --version
cargo clippy --version
cargo fmt --version

```

---

## 2. Core Cargo Development Commands

Execute all Cargo commands from the repository root:

```powershell
# Metadata and dependency check
cargo metadata --no-deps

# Check compilation across all workspace members
cargo check --workspace

# Run formatting checks
cargo fmt --all -- --check

# Format code in-place
cargo fmt --all

# Run Clippy lints with warnings as errors
cargo clippy --workspace --all-targets -- -D warnings

# Execute test suite
cargo test --workspace

# Build unoptimized debug binaries
cargo build --workspace

# Run the CLI binary
cargo run -p ns-cli -- --help

```

---

## 3. Engineering Standards

### 3.1 Code Formatting

* Code must adhere strictly to standard `rustfmt` formatting.
* CI and pre-commit checks will fail if unformatted files are detected.
* Never manually disable formatting without documented justification in code comments (`#[rustfmt::skip]`).

### 3.2 Linting & Unsafe Code Policy

* **Clippy Baseline:** All code must compile cleanly with `cargo clippy --workspace --all-targets -- -D warnings`.
* **Zero Unsafe Code:** The root workspace enforces:
```toml
[workspace.lints.rust]
unsafe_code = "forbid"

```


* Any future introduction of `unsafe` (e.g., Win32 FFI bindings inside platform adapters) requires:
* An approved Architecture Decision Record (ADR).
* Encapsulation inside a dedicated, isolated adapter crate.
* Exhaustive `// SAFETY:` invariant comments.



### 3.3 Error Handling Conventions

* **Structured Library Errors:** Crates under `crates/` and `adapters/` must define explicit domain error enums using `thiserror` (once introduced). Never use generic strings or silent unwrap/expect in library code.
* **Application Boundary Handling:** Top-level CLI entrypoints and command handlers may use `anyhow` for user-facing error reporting with context.
* **No Silent Error Drops:** Never ignore results or use `let _ = ...` on error paths without explicit commentary explaining why failure is impossible or harmless.
* **Zero Panics in Normal Paths:** Production code paths must never call `unwrap()`, `expect()`, or `panic!()`. Use `Result` and propagate errors via `?`.

### 3.4 Structured Logging & Observability

* **Standard Framework:** Logging is structured around `tracing` and `tracing-subscriber`.
* **Log Levels:**
* `ERROR`: Unrecoverable command failures, system state corruption risks.
* `WARN`: Recoverable degradation, fallback activations, deprecated config values.
* `INFO`: Normal operational milestones visible to users in verbose mode.
* `DEBUG`: Internal execution steps, adapter dispatch, transaction journaling.
* `TRACE`: High-frequency payload dumps, raw API inputs/outputs.


* **Redaction:** Tracing subscribers must redact tokens, secret keys, or identifiable credentials before writing to outputs or logs.
* **No Background Telemetry:** Telemetry collection without explicit opt-in is strictly forbidden.

### 3.5 Testing Rules

* **Unit Tests:** Placed adjacent to source code in `src/` inside `mod tests`.
* **Integration Tests:** Placed under root `tests/` testing workspace interactions end-to-end.
* **Adapter Testing:** Platform adapter tests must provide mocked implementations of OS traits to verify business logic independently of host OS privileges.
* **Deterministic Tests:** Tests must not modify host system state (no creating real registry keys or modifying live user profiles during test runs).

### 3.6 Dependency Policy

Before adding any dependency to `[workspace.dependencies]`:

1. **Assess `std`:** Can this be implemented cleanly using the Rust Standard Library?
2. **Justification:** Does the dependency have an active, non-speculative use case?
3. **Audit Status:** Is the crate actively maintained, well-documented, and free from known advisories?
4. **Footprint:** Does it introduce heavy transitive dependencies or significant compile-time overhead?

---

## 4. Git Commit Standards

Commits must follow the **Conventional Commits** specification:

* `feat(scope): description` — New functional capability.
* `fix(scope): description` — Bug or regression fix.
* `chore(scope): description` — Toolchain, workspace manifests, build scripts.
* `docs(scope): description` — Documentation changes or additions.
* `ci(scope): description` — GitHub Actions or build pipeline changes.
* `refactor(scope): description` — Code restructuring with no behavior change.

Each commit message must be accompanied by a bulleted explanation of changes in the commit body.

```