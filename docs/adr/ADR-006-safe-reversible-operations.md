# ADR-006: Safe Reversible Operations & Rollback Journals

- **Status:** Accepted
- **Date:** 2026-04-12
- **Author:** NIGHTSHIFT Core Engineering
- **Context:** Milestone NS-00 Foundation

## Context
Workstation tuning scripts and environment managers often perform irreversible modifications (e.g., overwriting registry keys, altering PATH variables, deleting files). When an operation causes instability or is undesired, developers have no deterministic method to restore their prior state.

## Decision
Every state-modifying action in NIGHTSHIFT must adhere to the **Safe Reversibility Protocol**:
1. **Pre-Flight Inspection:** Inspect current state and compute reverse diff.
2. **Journaling:** Serialize the reverse action into a local, append-only rollback journal.
3. **Application:** Apply the mutation. If application fails midway, the journal is executed in reverse to restore initial state.
4. **Dry-Run Mode:** All mutation commands must support `--dry-run` to preview planned changes without applying them.

## Alternatives Considered
1. **Best-Effort Operations:** Apply changes directly without recording prior state. Rejected as unsafe for production developer environments.
2. **OS System Restore Points:** Triggering Windows System Restore points. Rejected as far too heavyweight, slow, and unavailable in standard user contexts.

## Consequences
- **Positive:** Complete confidence in environment operations; instant rollback of theme or configuration adjustments.
- **Negative:** Slightly increased I/O to maintain transaction logs; all adapter mutations must write corresponding inverse handlers.