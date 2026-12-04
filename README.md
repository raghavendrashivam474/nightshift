# NIGHTSHIFT

> **Engineering the Workstation**  
> *Your environment. Your engineering.*

[![CI](https://github.com/raghav/NIGHTSHIFT/actions/workflows/ci.yml/badge.svg)](https://github.com/raghav/NIGHTSHIFT/actions/workflows/ci.yml)
[![Rust Version](https://img.shields.io/badge/rustc-1.97+-blue.svg)](https://www.rust-lang.org)
[![Edition](https://img.shields.io/badge/edition-2024-purple.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License: UNLICENSED](https://img.shields.io/badge/license-UNLICENSED-lightgrey.svg)](#license)

---

## 1. Overview

**NIGHTSHIFT** is a Rust-first, modular, cross-platform workstation environment manager.
It provides a unified, ergonomic, and deterministic interface for configuring, inspecting, and managing developer workstation environments across operating systems.

The long-term vision is to establish a secure, personalized digital environment that engineers carry seamlessly across physical workstations, cloud instances, and companion devices.

---

## 2. Status & Scope Boundary

NIGHTSHIFT is currently at milestone **NS-00 (Repository Bootstrap & Engineering Foundation)**.

### Implemented Capabilities (NS-00)
* ✅ Virtual Cargo workspace (`resolver = "3"`, Rust Edition 2024, MSRV 1.97).
* ✅ Zero-overhead CLI identity executable (`nightshift` / `crates/ns-cli`).
* ✅ Complete architectural documentation (`docs/architecture/*`).
* ✅ Foundational Architecture Decision Records (`docs/adr/ADR-001` through `ADR-008`).
* ✅ Engineering standards, lint rules (`forbid(unsafe_code)`), and operational guides (`docs/engineering/*`, `docs/operations/*`).
* ✅ Automated continuous integration pipeline on Windows runner (`.github/workflows/ci.yml`).

### Out of Scope / Scheduled Capabilities
The following capabilities belong to subsequent implementation milestones and are **not** present in NS-00:
* ❌ System discovery, diagnostics, and hardware scanning (*NS-01*).
* ❌ Declarative configuration schema and user settings store (*NS-02*).
* ❌ Visual identity palettes and theme engines (*NS-03*).
* ❌ Windows registry customization and terminal adapters (*NS-04*).
* ❌ Shell integration and developer workspace management (*NS-05*, *NS-06*).
* ❌ Desktop GUI control center (*NS-08*).
* ❌ Guest session isolation (*NS-09*).
* ❌ Mobile companion integration and device state synchronization (*NS-10*, *NS-11*).

---

## 3. Logical Architecture

```text
              +-----------------------------------+
              |        PRESENTATION LAYER         |
              |     CLI (nightshift) / Future GUI |
              +-----------------+-----------------+
                                |
                                v
              +-----------------+-----------------+
              |         APPLICATION LAYER         |
              |    Commands / Use Cases / Flows   |
              +-----------------+-----------------+
                                |
                                v
              +-----------------+-----------------+
              |             RUST CORE             |
              |    Domain / Policies / State      |
              +--------+--------+--------+--------+
                       |        |        |
     +-----------------+        |        +-----------------+
     |                          |                          |
     v                          v                          v
+-----------------+    +-----------------+    +-----------------+
|     SYSTEM      |    |      THEME      |    |    WORKSPACE    |
|    DISCOVERY    |    |     ENGINE      |    |     ENGINE      |
+--------+--------+    +--------+--------+    +--------+--------+
         |                      |                      |
         +-----------------+    |    +-----------------+
                           |    |    |
                           v    v    v
              +-----------------+-----------------+
              |         PLATFORM ADAPTERS         |
              | Windows (Win32/COM) | Linux (XDG) |
              +-----------------+-----------------+

```

For complete architectural details, see:

* [System Overview](https://www.google.com/search?q=docs/architecture/system-overview.md)
* [System Architecture](https://www.google.com/search?q=docs/architecture/system-architecture.md)
* [Platform Strategy](https://www.google.com/search?q=docs/architecture/platform-strategy.md)
* [Security Model](https://www.google.com/search?q=docs/architecture/security-model.md)

---

## 4. Repository Structure

```text
NIGHTSHIFT/
├── .github/
│   └── workflows/
│       └── ci.yml           # Automated Windows CI verification pipeline
├── adapters/                # Native platform adapter crates (future)
├── assets/                  # Static assets, wallpapers, color palettes
├── configs/                 # Default declarative configuration profiles
├── crates/
│   └── ns-cli/              # Primary CLI binary crate (nightshift)
│       ├── Cargo.toml
│       └── src/
│           └── main.rs
├── docs/
│   ├── adr/                 # Architecture Decision Records (ADR-001 - ADR-008)
│   ├── architecture/        # System architecture specifications
│   ├── engineering/         # Development & engineering standards
│   └── operations/          # Maintenance & operational runbooks
├── interfaces/              # Interface definitions (future schemas/RPC)
├── scripts/                 # Maintenance and automation scripts
├── tests/                   # Integration test suites
├── Cargo.toml               # Virtual workspace root manifest
├── Cargo.lock               # Workspace lockfile (tracked)
├── rust-toolchain.toml      # Toolchain policy (channel "1.97")
├── .gitignore               # Repository hygiene rules
├── CHANGELOG.md             # Release history and milestone notes
└── README.md                # Project documentation and onboarding

```

---

## 5. Getting Started

### Prerequisites

* **Operating System:** Windows 11 (MSVC x86_64 target)
* **Rust Toolchain:** Version `1.97+` managed via `rustup` (automatically configured by `rust-toolchain.toml`)
* **Shell:** PowerShell 7+ or Windows PowerShell

### Building the Project

Clone the repository and build the workspace:

```powershell
# Clone the repository
git clone [https://github.com/raghav/NIGHTSHIFT.git](https://github.com/raghav/NIGHTSHIFT.git)
cd NIGHTSHIFT

# Build the workspace
cargo build --workspace

```

### Running the CLI

```powershell
# Display identity banner
cargo run -p ns-cli

# Display help information
cargo run -p ns-cli -- --help

# Display version
cargo run -p ns-cli -- --version

```

---

## 6. Verification & Quality Gates

All contributions must pass the six mandatory verification gates prior to submission:

```powershell
# 1. Metadata check
cargo metadata --no-deps

# 2. Formatting verification
cargo fmt --all -- --check

# 3. Compilation check
cargo check --workspace

# 4. Strict Clippy lints (warnings treated as errors)
cargo clippy --workspace --all-targets -- -D warnings

# 5. Unit and integration tests
cargo test --workspace

# 6. Binary compilation
cargo build --workspace

```

---

## 7. Roadmap Baseline

| Milestone | Target | Description | Status |
| --- | --- | --- | --- |
| **NS-00** | `v-NS-0.0.0` | Repository Bootstrap & Engineering Foundation | Completed |
| **NS-01** | `v-NS-0.1.0` | System Discovery & Diagnostics Engine | Scheduled |
| **NS-02** | `v-NS-0.2.0` | Configuration Management & Versioned Schema | Scheduled |
| **NS-03** | `v-NS-0.3.0` | Visual Identity & Workstation Theme Engine | Scheduled |
| **NS-04** | `v-NS-0.4.0` | Windows Platform Customization Adapter | Scheduled |
| **NS-05** | `v-NS-0.5.0` | Shell & Terminal Integration Suite | Scheduled |
| **NS-06** | `v-NS-0.6.0` | Developer Workspace Lifecycle Manager | Scheduled |
| **NS-07** | `v-NS-0.7.0` | Hardware & System Diagnostics Insights | Scheduled |
| **NS-08** | `v-NS-0.8.0` | Desktop Control Center (Native GUI) | Scheduled |
| **NS-09** | `v-NS-0.9.0` | Presence & Workstation Guest Isolation Mode | Scheduled |
| **NS-10** | `v-NS-0.10.0` | Mobile Companion Experience (Android) | Scheduled |
| **NS-11** | `v-NS-1.0.0` | Secure Multi-Device State Synchronization | Scheduled |

---

## 8. Security Principles

* **Least Privilege:** Standard user execution by default. Zero blanket elevation.
* **Safe Reversibility:** Every state change emits an undo journal for deterministic rollback.
* **Zero In-Memory Leakage:** Guest sessions operate in isolated ephemeral containers.
* **No Background Telemetry:** Air-gapped by default; no tracking or cloud dependencies.

For complete security model specifications, see [Security Model](https://www.google.com/search?q=docs/architecture/security-model.md) and ADR-008.

---

## 9. License

This repository is currently private and **UNLICENSED**. All rights reserved. Formal open source licensing terms may be established in future releases by the project owner.

```