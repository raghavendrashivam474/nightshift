# ADR-003: CLI-First Interface & Justified Dependency Onboarding

- **Status:** Accepted
- **Date:** 2026-04-12
- **Author:** NIGHTSHIFT Core Engineering
- **Context:** Milestone NS-00 Foundation

## Context
NIGHTSHIFT aims to serve developers who spend their days in terminal environments. Before introducing graphical interfaces (GUI) or web consoles, the platform must provide a complete, deterministic, and scriptable Command-Line Interface (CLI). Furthermore, dependency bloat must be avoided in foundational milestones.

## Decision
We establish **`nightshift` (crate: `ns-cli`) as the primary control plane**. For NS-00, argument handling is implemented strictly using `std::env::args` because the current scope requires only product identity, banner, help, and version output. We deliberately defer introducing heavy CLI frameworks (such as `clap`) until milestone NS-01 when complex subcommand parsing and value validation are actually implemented.

## Alternatives Considered
1. **Immediate `clap` Integration in NS-00:** Adding `clap` with derive macros immediately. Rejected to avoid premature dependencies without an active functional use case in NS-00.
2. **GUI-First Development:** Building a native window or webview interface first. Rejected because headless workstation automation and CI scriptability are mandatory core requirements.

## Consequences
- **Positive:** Fast build times, zero external dependencies in NS-00, clean binary output, simple testing.
- **Negative:** Basic argument parsing in NS-00 only handles simple flags (`-h`, `--help`, `-V`, `--version`) and defers subcommand routing to NS-01.