---
kind: issue-evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: order-G0015
key: order-g0015-atspi-observer-readiness
target: issue:127
title: Order G0015 — Static trace from standpoint_observe to ax_readiness (#127, v0.0.35)
links: ["#127"]
---

## TL;DR

- Pinned strictly to **`v0.0.35` (`c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d`)**; static source trace only (`[CITED]`; no runtime execution or `[MEASURED]` claims).
- Full chain traced: `standpoint_observe` → `sample_frame` → `ProgramAccess::connect_bus` → registry/app match → `program_window` → paired `Observe`/`Recheck` → `ProgramSample::join` → `ProgramAx::failed`/`project` → `standpoint/observation.py`.
- Eight code conditions can emit `ax_readiness: "pending"`: seven `ProgramAx::failed` codes (`src/authority.rs:1532-1542`) plus `ax_registration_pending` from `ProgramEdit::opening` (`src/authority.rs:1629-1634`).
- Given Muse's live `v0.0.35` facts (bus owned by `standpoint-host`, `GetAddress` returns the session socket, `gedit` registered, setting `AT_SPI_BUS` has no effect, observed limitation `ax_editable_changed` in 5/5 sessions), **only `ax_editable_changed` (`src/atspi.rs:295,307-309`) remains active** — driven by either an asymmetric retained-sample pre-read vs fresh post-read (`src/authority.rs:3663-3667,3823`, `src/atspi.rs:1107-1148`) or a differing `Editable` field/`Err` code (`src/atspi.rs:400-411`).

## 1. End-to-End Readiness Path (`@c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d`)

1. **Private bus connection (`ProgramAccess::connect` / `probe_connection`, `src/atspi.rs:538-573`):** Checks bus PID/start-time (`check_program_bus`, `src/atspi.rs:1154-1160`), validates socket identity (`ax_socket_identity`), and connects directly to `self.socket` via `connect_peer(&self.socket, Some(self.bus.0))`. It never reads the X11 root-window `AT_SPI_BUS` property.
2. **Registry authentication (`src/atspi.rs:958-976`):** Calls `GetId` on `org.freedesktop.DBus`, verifies `service.registry` PID/start-time (`src/atspi.rs:961-965`), calls `GetNameOwner("org.a11y.atspi.Registry")` (`src/atspi.rs:967`), and verifies ownership via `identity(&bus, &id, &registry, service.registry.0)` (`src/atspi.rs:968`).
3. **Application discovery loop (`src/atspi.rs:977-990`):** Checks `x11::start(w.pid)? == w.start_time` (`L978`), calls `editor_application(&bus, &registry, w.pid)` (`L979`). When `observing && error.code == APP_UNREGISTERED`, it records `pending = Some((error, None))`, sleeps `PROGRAM_POLL_INTERVAL`, and rechecks the registry (`L981-985`). Once matched, it verifies `identity(&bus, &id, &app, w.pid)` (`L989`) and clears `pending = None` (`L990`).
4. **Window tree & editable poll loop (`src/atspi.rs:991-1126`):**
   - Calls `program_window(&bus, &app, w, title, modal, end)` (`L992`). If `observing && error.code == WINDOW_MISMATCH`, it stores `pending = Some((error, None))`, sleeps, and rechecks the application (`L994-999`).
   - If `edit.needs_insert_scope` and no matching `insert` scope is supplied, sets `window.snapshot.editable = Err("ax_text_not_visible".into())` (`L1002-1013`).
   - Constructs `ProgramSample` (`L1096-1106`). If mode is **not** `ProgramRead::Observe { expects_editor: true }`, it returns `Ok(sample)` immediately without polling (`L1107-1114`).
   - Otherwise, it polls when `editable` is `Ok(edit) if !edit.focused` (`EDITABLE_UNAVAILABLE`), `Err(EDITABLE_MISSING)`, or `Err(EDITABLE_UNAVAILABLE)` (`L1115-1125`), keeping the most recent sample in `pending = Some((error, Some(sample)))`.
   - On `AX_DEADLINE` during `observing` (`L1140-1148`), if `pending` holds a retained `Some(sample)`, it **returns `Ok(sample)`** instead of `Err(AX_DEADLINE)`.
5. **Paired reads & join (`src/authority.rs:3659-3673,3815-3833` → `src/atspi.rs:293-326`):**
   - Pre-capture (`src/authority.rs:3663-3668`): uses `ProgramRead::Observe { expects_editor }` when `self.visual.is_some()`, else `ProgramRead::Recheck(None)`.
   - Post-capture (`src/authority.rs:3818-3824`): **always** uses `ProgramRead::Recheck(None)` (no focus/editable polling).
   - `ProgramSample::join` (`src/atspi.rs:293-311`): checks `receiver_changed = before.receiver != after.receiver` and `before.snapshot.editable != after.snapshot.editable` (`L294-295`). If either holds:
     - Same `(registry, app, window)` and either `editable` is `Err(AX_DEADLINE)` → `Err(Fault::refuse("ax_deadline"))` (`L299-304`).
     - Else if `receiver_changed` → `Err(Fault::refuse("ax_receiver_changed"))` (`L305-306`).
     - Else → **`Err(Fault::refuse("ax_editable_changed"))`** (`L307-309`).
   - If both match and `expects_editor && matches!(after.snapshot.editable, Err(EDITABLE_MISSING | EDITABLE_UNAVAILABLE))` → returns that error (`L312-317`).
6. **Readiness decision & MCP projection (`src/authority.rs:1532-1572,1629-1634` → `standpoint/observation.py:155-171,748-767`):**
   - `ProgramAx::failed` maps the seven codes below to `ProgramAx::Pending(error)` (`src/authority.rs:1534-1540`); all other errors map to `ProgramAx::Unavailable(error)` (`L1541`).
   - `ProgramAx::project` emits `ax_readiness: "pending"`, `reason: error.code`, `next_action: "observe"` (`src/authority.rs:1554-1558`).
   - `standpoint/observation.py:165-166` withholds the AX witness (`None`) whenever `ax_readiness` is `"pending"` or `"unavailable"`, which yields `structure_unavailable` (`L750-751`) and `targets_unavailable` (`L766-767`).

## 2. All Conditions That Keep `ax_readiness == "pending"` vs Muse's Facts

| Pending `reason` | Source Location (`@c3bed8d8`) | Exact Trigger | Status Given Muse `0019` + Retry (`#issuecomment-7851837905`, `#7852532030`) |
| --- | --- | --- | --- |
| `ax_registration_pending` | `src/authority.rs:1629-1634` | `ProgramEdit::opening` before first read finishes (`reader` is `Ok`) | **Ruled out** — `standpoint_observe` returned `ax_editable_changed`, not `ax_registration_pending`. |
| `ax_app_unregistered` | `src/atspi.rs:979-985`, `src/authority.rs:1534` | `editor_application` finds no app matching `w.pid` | **Ruled out** — gedit is registered on the Registry (external `gdbus` + both paired reads reached `join`). |
| `ax_window_mismatch` | `src/atspi.rs:992-999`, `src/authority.rs:1535` | `program_window` does not match owned X11 window `w`/title/modal | **Ruled out** — both paired reads returned a matched `window` sample into `join`. |
| `ax_editable_missing` | `src/atspi.rs:312-317,1117`, `src/authority.rs:1536` | `expects_editor` and `editable == Err("ax_editable_missing")` (both reads equal) | **Ruled out** — `join` returned `ax_editable_changed`, not `ax_editable_missing`. |
| `ax_editable_unavailable` | `src/atspi.rs:312-317,1116-1117`, `src/authority.rs:1537` | `expects_editor` and `!focused` or `Err("ax_editable_unavailable")` (both reads equal) | **Ruled out** as steady-state return, **still possible as one half** of `ax_editable_changed` if pre-read and post-read disagree. |
| `ax_deadline` | `src/atspi.rs:299-304,1140-1148`, `src/authority.rs:1538` | `AX_DEADLINE` with no retained sample, or `editable == Err(AX_DEADLINE)` in `join` | **Ruled out** as reported reason — note `L1147` swallows `AX_DEADLINE` if a retained sample exists and feeds it into `join`. |
| `ax_receiver_changed` | `src/atspi.rs:294,305-306`, `src/authority.rs:1539` | `before.receiver != after.receiver` (`registry`, `app`, `window`, `focused`, `spreadsheet`) | **Ruled out** — Muse reported `ax_editable_changed`, which requires `receiver_changed == false`. |
| **`ax_editable_changed`** | `src/atspi.rs:295,307-309`, `src/authority.rs:1540` | `before.receiver == after.receiver`, neither editable is `Err(AX_DEADLINE)`, and `before.snapshot.editable != after.snapshot.editable` | **ACTIVE (only remaining candidate)** — observed in 5/5 sessions on `v0.0.35` (`gedit <file>`). |
| X11 `AT_SPI_BUS` root atom | Not read in `src/atspi.rs` | N/A (absent from observer code path) | **Ruled out** — both statically and empirically (Muse retry: 9/9 still `pending` after publishing `AT_SPI_BUS`). |

## 3. Exact Fields & Asymmetric Path Remaining Inside `ax_editable_changed`

Because `Editable` derives `PartialEq, Eq` (`src/atspi.rs:399-411`), **any** difference between the pre-capture `Result<Editable, String>` and post-capture `Result<Editable, String>` triggers `ax_editable_changed` when `receiver` is unchanged and neither side is `Err(AX_DEADLINE)`:

- **`Editable` fields (`src/atspi.rs:400-411`):** `application`, `window`, `object`, `bounds`, `viewport`, `focused`, `text`, `caret`, `needs_insert_scope`, `selection`.
- **`Err(String)` asymmetry:** e.g., `Ok(Editable)` vs `Err("ax_editable_missing" | "ax_editable_unavailable" | "ax_text_not_visible")`, or two different non-`AX_DEADLINE` error strings.
- **Pre/post mode asymmetry (`src/authority.rs:3663-3667` vs `3823`, `src/atspi.rs:1107-1148`):** Pre-capture `Observe { expects_editor: true }` can expire its poll budget and return a **retained** sample (`L1147`), whereas post-capture `Recheck(None)` performs a single non-polling read (`L1107-1114`). Even if the editor stabilized during frame capture, comparing the retained pre-read against the fresh post-read hits `ax_editable_changed`.

## 4. What Order `0020` / `AXOBS1` Needs to Capture

1. For **both** `before` and `after` reads on the `gedit <file>` fixture: whether `probe` returned directly or via the `AX_DEADLINE` retained-sample branch (`src/atspi.rs:1140-1148`).
2. `Ok`/`Err` variant and error code for both `before.snapshot.editable` and `after.snapshot.editable`.
3. If both are `Ok(Editable)`, the exact differing field name(s) from `src/atspi.rs:400-411` (not raw document text).
4. Confirmation of whether `self.visual.is_some()` held on the pre-capture read (`src/authority.rs:3663`).

## Limits
- Static analysis only at `c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d`; no live Ubuntu 24.04 `gedit` execution (`N/A` in headless cloud workspace). No verdict, no issue closure, no edits outside this append-only file.
