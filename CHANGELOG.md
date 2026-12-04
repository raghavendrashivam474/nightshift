
Changelog
All notable changes to the NIGHTSHIFT project will be documented in this file.

The format is based on Keep a Changelog,
and this project adheres to Semantic Versioning.

[0.1.0] - 2026-04-12
Added
Virtual Cargo Workspace (NS-00.4):
Established root virtual workspace manifest (Cargo.toml) using resolver = "3".
Registered crates/ns-cli as the foundational workspace member.
Defined shared workspace package metadata (edition = "2024", rust-version = "1.97", license = "UNLICENSED").
Enforced workspace lint baseline with unsafe_code = "forbid".
Toolchain Policy (NS-00.4):
Configured rust-toolchain.toml pinned to the 1.97 minor channel with rustfmt and clippy components.
Repository Hygiene (NS-00.5.G):
Established .gitignore protecting against target artifacts, editor data, OS files, and environment secrets while tracking Cargo.lock.
CLI Identity & Ergonomics (NS-00.3, Section 7):
Configured binary alias nightshift in crates/ns-cli/Cargo.toml.
Implemented zero-dependency argument handler (std::env::args) supporting identity banner, -h / --help, -V / --version, and unknown flag validation with standard exit codes.
Added 8 unit tests validating CLI argument decision logic and output strings.
Architecture Documentation (NS-00.6):
docs/architecture/system-overview.md: Product vision, objectives, and non-goals.
docs/architecture/system-architecture.md: Logical layers, boundary rules, and interaction diagrams.
docs/architecture/platform-strategy.md: Windows 11 target focus, multi-platform roadmap, and capability matrix model.
docs/architecture/security-model.md: Least privilege, rollback journals, guest isolation, and secret redaction.
Architecture Decision Records (NS-00.6):
ADR-001: Rust-First Modular Architecture.
ADR-002: Trait-Based Platform Adapters.
ADR-003: CLI-First Interface & Justified Dependency Onboarding.
ADR-004: Optional Runtime Execution Model.
ADR-005: Declarative Versioned Configuration Schema.
ADR-006: Safe Reversible Operations & Rollback Journals.
ADR-007: No Mandatory Database Engine in v1.
ADR-008: Least Privilege Security Model.
Engineering & Operations Guides (NS-00.5, NS-00.6):
docs/engineering/development-guide.md: Prerequisites, Cargo workflows, formatting, linting, error handling, logging, testing, and dependency policy.
docs/operations/repository-maintenance.md: Dependency maintenance, toolchain upgrades, CI validation policy, hygiene, and release tagging procedures.
Continuous Integration Pipeline (NS-00.7):
Established .github/workflows/ci.yml running on windows-latest validating formatting, workspace compilation, Clippy lints, test execution, and binary compilation.
Repository Onboarding (NS-00.8):
Created root README.md with complete developer onboarding instructions.