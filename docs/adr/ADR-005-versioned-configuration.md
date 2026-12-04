# ADR-005: Declarative Versioned Configuration Schema

- **Status:** Accepted
- **Date:** 2026-04-12
- **Author:** NIGHTSHIFT Core Engineering
- **Context:** Milestone NS-00 Foundation

## Context
Workstation configurations evolve over time as new tools, terminal options, and theme schemas are introduced. Systems without versioned configuration schemas suffer from configuration drift, silent corruption, and backward incompatibility when updating tools.

## Decision
All NIGHTSHIFT configuration files (located under `configs/` or user config directories) must carry an explicit schema version header (e.g., `schema_version = 1`). Configuration parsing must validate version tags prior to deserialization and apply explicit migration transformations when loading older schema revisions.

## Alternatives Considered
1. **Unversioned Ad-Hoc Configs:** Parsing raw key-value pairs without schema versioning. Rejected due to high risk of config corruption across updates.
2. **Strict Lock-in (Fail on mismatch):** Refusing to load any file that does not match the exact current version without migration. Rejected as hostile to developer ergonomics.

## Consequences
- **Positive:** Clean upgrade path, automated configuration migrations, forward and backward compatibility validation.
- **Negative:** Requires maintaining migration functions when updating configuration schemas in future milestones.