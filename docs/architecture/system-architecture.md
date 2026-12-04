# NIGHTSHIFT — System Architecture

## 1. Architectural Principles

NIGHTSHIFT's technical architecture is governed by eleven mandatory engineering principles:

1. **Modularity:** Isolated components with explicit trait boundaries.
2. **Evolvability:** Subsystems can be refactored or replaced without cascading side effects.
3. **Performance:** Instant command execution with minimal binary footprint and zero runtime allocations where avoidable.
4. **Reversibility:** Every state-modifying action records its reverse delta before applying changes.
5. **Platform Abstraction:** Core domain logic never references platform-specific APIs.
6. **Configuration-Driven:** All behaviors are declared in validated, versioned schemas.
7. **Observability:** Structured logging (`tracing`) with structured levels and diagnostic correlation.
8. **Security & Least Privilege:** Operations execute at standard user privilege by default.
9. **Unified Experience:** Uniform vocabulary, flags, output formats, and error semantics across all interfaces.
10. **Session Isolation:** Complete state isolation between personal developer profiles and temporary guest profiles.
11. **Graceful Adaptation:** Dynamic feature discovery and graceful degradation when OS capabilities are absent.

---

## 2. Logical Layered Architecture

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
              |    Trait Boundary Abstraction     |
              +--------+--------+--------+--------+
                       |        |        |
     +-----------------+        |        +-----------------+
     |                          |                          |
     v                          v                          v
+-----------------+    +-----------------+    +-----------------+
|     WINDOWS     |    |      LINUX      |    |     ANDROID     |
|   (Win32/COM)   |    |   (D-Bus/XDG)   |    |    (NDK/JNI)    |
+--------+--------+    +--------+--------+    +--------+--------+
         |                      |                      |
         v                      v                      v
+-----------------+    +-----------------+    +-----------------+
|   WINDOWS 11    |    |  LINUX DISTRO   |    |     ANDROID     |
|  OPERATING OS   |    |  OPERATING OS   |    |       OS        |
+-----------------+    +-----------------+    +-----------------+

```

---

## 3. Layer Boundary Rules

### 3.1 Presentation Layer (`crates/ns-cli`, future GUI)

* Formats outputs (human-readable tables, ANSI text, JSON, YAML).
* Dispatches user intent into command objects.
* Contains no domain logic and no direct calls to OS APIs.

### 3.2 Application Layer

* Coordinates workflow execution (e.g., "apply theme", "restore snapshot", "inspect hardware").
* Manages transaction boundaries and rollback journals.
* Emits structured events for tracing and diagnostic reporting.

### 3.3 Rust Core Layer

* Contains pure domain entities, configuration schemas, transaction validation, and business rules.
* Fully platform-agnostic. Compiles identically on all targets.
* Forbids `unsafe_code` across all members.

### 3.4 Subsystem Engines

* **Discovery Engine:** Detects installed tools, terminals, shells, and hardware capabilities.
* **Theme Engine:** Manages palettes, fonts, accent colors, and workstation styling artifacts.
* **Workspace Engine:** Organizes directory trees, Git remotes, toolchains, and project environments.

### 3.5 Platform Adapters (`adapters/`)

* Implements core platform traits using native operating system calls.
* Encapsulates OS-specific dependencies (e.g., `windows`, `winreg`, `libc`).
* Translates native error codes into structured domain errors.

```