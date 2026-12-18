---
kind: issue-evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: triage-2002z-v0035
key: triage-127-refute-observer-discovery-v0035
target: issue:127
links: ["#127"]
title: "Refutation on #127 (v0.0.35): ax_editable_changed proves observer connected"
---

# Triage of Muse `#127` evidence on `v0.0.35` (`c3bed8d8`)

Static source verification against **`v0.0.35` (`c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d`)** (`[CITED]`; no runtime execution or `[MEASURED]` claims).

## Verdict: **REFUTED** (Muse's suspect surface)

Muse's order-0019 evidence (`#127#issuecomment-7851837905`) concludes that `standpoint_observe` stayed `ax_readiness: pending` because the host's AT-SPI observer failed to discover the bus (missing root-window `AT_SPI_BUS` property, separate bus address, or readiness handshake mismatch). **The code at `c3bed8d8` refutes that hypothesis.**

## 1. The observer never reads `AT_SPI_BUS` (`[CITED]`)

- `ProgramAccess::connect_bus` (`src/atspi.rs:539-575`) connects directly to `self.socket` — populated by `bus_socket()` (`src/environment.rs:4437-4442`, `self.dir.join(SECRETS_SOCKET)`) — via `connect_peer(&self.socket, Some(self.bus.0))`.
- Zero occurrences of `AT_SPI_BUS` (the X11 root-window property) exist in `src/atspi.rs` or `src/environment.rs` at `c3bed8d8`.
- `publish_accessibility_bus` (`src/environment.rs:3527-3558`) serves `org.a11y.Bus.GetAddress` returning the exact same `address` passed to `at-spi2-registryd` (`src/environment.rs:5169-5170`) and child apps via `AT_SPI_BUS_ADDRESS` (`src/environment.rs:3726`).

## 2. `ax_editable_changed` proves both captures connected and matched `gedit` (`[CITED]`)

In `standpoint_observe`, Muse reported `limitations: ["ax_editable_changed", "structure_unavailable", "targets_unavailable"]` in 5/5 sessions.

- `ProgramSample::join` (`src/atspi.rs:293-311`, called from `src/authority.rs:1771`) returns `"ax_editable_changed"` **only** in the final `else` branch (`src/atspi.rs:307-309`):
  1. `before.receiver == after.receiver` (so **both** paired AT-SPI captures connected to the private bus, authenticated `org.a11y.atspi.Registry`, matched the `gedit` PID and window — otherwise `join` or `snapshot` would have returned `ax_app_unregistered`, `ax_window_mismatch`, or `ax_receiver_changed`).
  2. Neither capture returned `AX_DEADLINE` (`src/atspi.rs:299-304`).
  3. `before.snapshot.editable != after.snapshot.editable` (`src/atspi.rs:295`).
- `ProgramAx::failed` (`src/authority.rs:1532-1543`) maps `"ax_editable_changed"` to `ProgramAx::Pending(error)` (`src/authority.rs:1540`), which `ProgramAx::project` (`src/authority.rs:1552-1572`) emits as `ax_readiness: "pending"`, `reason: "ax_editable_changed"`, `next_action: "observe"`.

This matches the distinction already noted on `#127` (`#issuecomment-7842270963`): `ax_app_unregistered` indicates a bus/registration failure, whereas `ax_editable_changed` indicates a **registered receiver whose `Editable` changed across the two paired reads**.

## 3. Fields to compare in the next diagnostic (`Editable`, `src/atspi.rs:400-411`)

Because `Editable` derives/compares `application`, `window`, `object`, `bounds`, `viewport`, `focused`, `text`, `caret`, `needs_insert_scope`, and `selection` (or an `Err(...)` reason), the next run on Ubuntu 24.04 `gedit` should inspect which exact field differs between the two back-to-back reads inside `join()` (e.g., `bounds`/`viewport` layout settle, `caret`/`selection` change, or alternating `Err` codes) — **not** the missing X11 `AT_SPI_BUS` property.

## State
- **Done:** 14/14 Gemini orders (`G0001`-`G0014`) + `#127` v0.0.35 source refutation.
- **In progress:** 0.
- **Blocked:** 0 (AT-SPI arm replays remain gated on the `ax_editable_changed` cause on Ubuntu 24.04 `gedit`).
