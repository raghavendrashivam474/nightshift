## NIGHTSHIFT — Security & Operational Model

### 1. Principle of Least Privilege

* **Default Execution:** NIGHTSHIFT must run successfully as a standard, unprivileged user process.
* **Elevation Boundary:** Standard workstation configuration tasks (terminal settings, user environment variables, user themes, developer workspaces) operate entirely in user space.
* **Explicit Elevation:** System-wide operations requiring administrative privileges (e.g., system-level services, machine environment keys) must prompt the user explicitly before initiating elevation.
* **Never Run Root by Default:** The CLI rejects blanket execution under elevated privileges unless a specific administrative subcommand is invoked.

### 2. Reversibility & Rollback Journals

To eliminate the danger of corrupted workstation states:

* **Pre-Flight Delta Calculation:** Before applying any mutation, NIGHTSHIFT calculates the current state and the intended state.
* **Transaction Journaling:** The reverse action (the exact state needed to undo the operation) is written to a local transaction journal before mutations occur.
* **Rollback Command:** Every state change emits a reversible transaction ID:
  ```sh
  nightshift undo --transaction-id <TXID>

```

* **Idempotence:** Re-running an identical configuration command results in zero mutations.

### 3. Session Isolation & Guest Mode

NIGHTSHIFT NS-09 introduces Guest Mode. The security constraints for this capability are:

* **Zero Profile Leakage:** Guest sessions run within isolated environment containers with no access to the primary user's SSH keys, AWS/cloud tokens, Git credentials, or browser data.
* **Ephemeral State:** All changes made in Guest Mode are staged in memory or temporary isolated directories wiped upon session termination.
* **Read-Only Access:** Guest sessions are strictly prevented from altering workstation baseline configurations.

### 4. Sensitive Data & Secrets Redaction

* **No Plaintext Secrets in Configs:** NIGHTSHIFT configurations never store raw API tokens, passwords, or encryption keys. Secrets are stored in platform credential vaults (Windows Credential Manager, Secret Service API, Keychain).
* **Log Redaction:** Tracing and diagnostic subscribers must filter out sensitive strings (tokens, file paths containing sensitive identifiers, user keys) prior to output.
* **Zero Remote Exfiltration:** Diagnostics and system discovery data remain strictly local unless the user explicitly requests an export.

```