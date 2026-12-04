# ADR-004: Optional Runtime Execution Model

- **Status:** Accepted
- **Date:** 2026-04-12
- **Author:** NIGHTSHIFT Core Engineering
- **Context:** Milestone NS-00 Foundation

## Context
Many workstation management tools install persistent background services, system daemons, or notification tray agents that continuously consume RAM and CPU cycles even when no active workstation management task is executing.

## Decision
NIGHTSHIFT operates strictly as an **On-Demand Executable** in version 1.0. Commands execute, perform their state transition or diagnostic inspection, and immediately terminate. No persistent daemon, background service, or system task is required for core functionality. Any future background sync (e.g., NS-11) will be completely optional and opt-in.

## Alternatives Considered
1. **Mandatory Background Daemon:** Running a persistent Windows Service or systemd daemon. Rejected due to resource overhead and unnecessary privilege surface.
2. **Scheduled Task Automation:** Implicitly installing background cron/Task Scheduler jobs. Rejected to maintain full transparency and user control.

## Consequences
- **Positive:** Zero idle memory footprint, zero background battery drain, no lingering processes.
- **Negative:** State synchronization or presence monitoring can only trigger when explicitly invoked or integrated into shell startup scripts.