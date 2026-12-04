# NIGHTSHIFT — Platform Strategy

## 1. Windows 11 as Initial Implementation Target

NIGHTSHIFT begins with Windows 11 (x86_64) as its primary implementation platform.

### Rationale
- **Primary Workstation Need:** Windows developers frequently contend with disparate configuration surfaces (Windows Terminal, Registry, Environment Variables, PowerShell profiles, WinGet, Group Policy).
- **Modern OS Features:** Windows 11 provides stable, documented APIs for modern terminal virtualization, DWM theme hooks, dark/light modes, and credential isolation.
- **Strict Validation Surface:** Delivering rock-solid, reversible operations on Windows ensures the core abstraction boundary can handle complex OS idiosyncrasies before expanding to POSIX environments.

---

## 2. Multi-Platform Support Roadmap

| Platform | Architecture | Tier | Primary Integration Surfaces |
| :--- | :--- | :--- | :--- |
| **Windows 11** | `x86_64-pc-windows-msvc` | **Tier 1 (NS-00 - NS-04)** | Windows Terminal, Win32 Registry, COM, PowerShell 7, Credential Vault |
| **Linux (Desktop)** | `x86_64-unknown-linux-gnu` | **Tier 2 (Post NS-04)** | XDG Base Directory, D-Bus, Freedesktop themes, systemd user services |
| **macOS** | `aarch64-apple-darwin` | **Tier 2 (Post NS-06)** | CoreGraphics, Defaults, Terminal/iTerm2, Launchd |
| **Android** | `aarch64-linux-android` | **Tier 3 (NS-10)** | Android Companion Service, Termux environment, JNI notifications |

---

## 3. Capability-Based Feature Model

NIGHTSHIFT does not perform platform checks via scattered compile-time flags (`#[cfg(windows)]`) across business logic.
Instead, platform adapters expose a **Dynamic Capability Matrix**:

```rust
pub struct PlatformCapabilities {
    pub can_manage_terminal_theme: bool,
    pub can_manage_system_accent: bool,
    pub can_isolate_guest_session: bool,
    pub can_inspect_hardware_sensors: bool,
    pub requires_elevation_for_dns: bool,
}
```

### Degradation Rules

* Core engines query the active adapter's `capabilities()` prior to planning actions.
* If a capability is absent on the host OS:
  * Command line operations report an informative status explaining that the capability is not supported on the host.
  * The operation exits gracefully without failure or unexpected side effects.
  * No mock or silent no-op execution is allowed unless `--dry-run` was explicitly passed.