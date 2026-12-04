# ADR-008: Least Privilege Security Model

- **Status:** Accepted
- **Date:** 2026-04-12
- **Author:** NIGHTSHIFT Core Engineering
- **Context:** Milestone NS-00 Foundation

## Context
Running workstation tools as Administrator/Root by default introduces catastrophic security risks, including privilege escalation vulnerabilities, accidental system file destruction, and permission contamination of user profile files.

## Decision
NIGHTSHIFT strictly enforces **Least Privilege Execution**:
- The binary executes in standard user context by default.
- User-level configurations (user environment variables, terminal settings, developer workspaces, user themes) never request elevation.
- If a specific command strictly requires machine-wide administrative privileges, it checks for elevation and prompts the user explicitly before proceeding.
- The root CLI command rejects running under elevated privileges for standard user operations to prevent profile contamination.

## Alternatives Considered
1. **Require Administrator on Windows:** Forcing all operations to run with high integrity. Rejected as dangerous, poor security hygiene, and unnecessary.
2. **Silent Elevation via UAC Bypass:** Rejected unconditionally as malicious practice.

## Consequences
- **Positive:** Maximum security, zero risk of contaminating user file permissions, fully compatible with enterprise managed workstations.
- **Negative:** Operations that genuinely require administrative rights must be isolated and explicitly elevated.