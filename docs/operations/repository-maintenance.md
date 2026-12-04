## NIGHTSHIFT — Repository Maintenance & Operations

This document defines maintenance operations, dependency management, security scanning, and release procedures for the NIGHTSHIFT repository.

---

### 1. Dependency Management

#### 1.1 Lockfile Tracking
The root `Cargo.lock` is tracked in version control to guarantee deterministic, reproducible builds across developer workstations and CI runners.

#### 1.2 Routine Dependency Updates
```powershell
# Check for outdated dependencies without modifying manifests
cargo outdated

# Update dependencies within allowed semver ranges
cargo update

# Run complete quality gate to ensure no regressions
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

```

#### 1.3 Security Audits

Perform regular security scans on third-party dependencies:

```powershell
# Scan dependencies against the RustSec Advisory Database
cargo audit

```

---

### 2. Toolchain Upgrades

Toolchain policy is governed by `rust-toolchain.toml`:

* NIGHTSHIFT pins the minor series (e.g., `channel = "1.97"`) rather than specific patch numbers.
* When advancing the MSRV (Minimum Supported Rust Version):
1. Update `channel` in `rust-toolchain.toml`.
2. Update `rust-version.workspace` in root `Cargo.toml`.
3. Verify that all CI runners build cleanly against the new version.
4. Record an update in `CHANGELOG.md`.



---

### 3. Continuous Integration Policy

The CI workflow (`.github/workflows/ci.yml`) executes on:

* Every push to the primary branch (`master` / `main`).
* Every pull request targeting the primary branch.

A pull request may only be merged when:

* `cargo fmt --all -- --check` passes.
* `cargo check --workspace` passes.
* `cargo clippy --workspace --all-targets -- -D warnings` produces zero warnings.
* `cargo test --workspace` passes with 100% test success.
* `cargo build --workspace` compiles successfully.

---

### 4. Workspace Hygiene

To clean local build artifacts and release disk space without affecting repository state:

```powershell
# Remove Cargo compilation outputs
cargo clean

# Verify working tree status
git status

```

---

### 5. Release Tagging Procedure

When cutting a new milestone release (e.g., `v-NS-0.0.0`):

1. **Verify Quality Gates:** Ensure all Section 9 verification checks pass locally.
2. **Review CHANGELOG:** Update `CHANGELOG.md` with release notes, date, and completed work packages.
3. **Verify Clean Tree:** Ensure no uncommitted modifications or untracked artifacts exist:
```powershell
git status --short

```


4. **Create Annotated Release Tag:**
```powershell
git tag -a v-NS-0.0.0 -m "Release v-NS-0.0.0 — NS-00 Repository Bootstrap & Engineering Foundation"

```


5. **Verify Tag:**
```powershell
git tag -n1

```



```