---
kind: report
target: wiki
title: Bake-off B — src/environment.rs (GeminiTask)
role: reviewer
---

# Bake-off B — `src/environment.rs` (GeminiTask)

- **Pinned commit:** `oguirado/Standpoint@80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `src/environment.rs`
- **Start time (UTC):** 2026-12-16T11:00:19Z
- **End time (UTC):** 2026-12-16T11:06:39Z

## TL;DR

Three concrete defects were found in `src/environment.rs` at `v0.0.15` (2 `major`, 1 `minor`, 0 `blocker`):

1. **`major` — Post-spawn error swallowed in `Owned::secrets_route`**: if `Owned::spawn` fails after `cmd.spawn()` has already pushed `xdg-dbus-proxy` to `self.children`, `secrets_route` silently falls back to `Route::Failed("proxy_unavailable")` without reaping the proxy or removing its socket, leaving a live `xdg-dbus-proxy` running for the entire browser session while `secrets_removal()` reports `"proxy_lifecycle": "not_created"`.
2. **`major` — Swallowed live-probe failure in `Owned::secrets_receipt`**: `secrets_receipt()` discards the result of `self.names_behind(...)`, and `names_behind` only updates `self.secrets.owner` on `Ok((owner, true))`. If the proxy dies, the bus becomes unreachable, or the scope check fails after open, `secrets_receipt()` continues reporting stale `"keyring_reachability": "reachable"`, `"diagnosis": "keyring_reachable"`, and `"scope_proved": true`.
3. **`minor` — Child process leak on non-fatal failure in `Owned::program_registry`**: when `at-spi2-registryd` is spawned and subsequently fails `x11::start`, `wait_ready()`, or `witnessed()`, the child is neither terminated nor reaped while `open_program_inner` swallows the error and continues the session.

Other high-risk areas checked and verified clean at this commit: `FileIdentity::open` (`openat2` with `RESOLVE_NO_SYMLINKS` after ancestor trust checks), `SerialChild::close` retry semantics, `Group::close` process-group draining, `server_time` (bounded via `x11::TimedStream` on `X`), `Owned::private_display` socket/lock pinning, `Owned::close_owned` staging and `socket_dir` cleanup, and `program_argv` alignment with `contracts/launch-v1.schema.json`.

## Findings

### 1. Post-spawn error in `Owned::secrets_route` turns into a silent fallback, leaking a live `xdg-dbus-proxy` and misreporting removal

- **Severity:** `major`
- **Trace:**
  - `[CITED] src/environment.rs:Owned::secrets_route@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5147–5149)
  - `[CITED] src/environment.rs:Owned::spawn@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4016–4036)
  - `[CITED] src/environment.rs:Owned::open_profile_until@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4854–4876)
  - `[CITED] src/environment.rs:Owned::secrets_removal@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5283–5305)
- **Trigger:** During `open_owned_browser` -> `open_profile_until` -> `secrets_route`, `self.spawn(&mut cmd, Stdio::piped(), None)` succeeds at `cmd.spawn()` (line 4019), launching `xdg-dbus-proxy` with the caller's upstream session bus and private `&socket` and pushing the `Group` onto `self.children` (line 4023), and then fails at `LAUNCHED.lock()` (line 4031, poisoned mutex) or `x11::start(pid)` (line 4034, e.g., `/proc/<pid>/stat` unreadable).
- **Expected behaviour:** A post-spawn failure must either propagate `Err` so `open_owned_browser` aborts and rolls back `self.children`, or explicitly reap the newly pushed `self.children` entry and unlink `&socket` before returning `Ok(Route::Failed(...))`.
- **Actual behaviour:** Line 5147 swallows any `Err` from `self.spawn(...)` and returns `Ok(Route::Failed("proxy_unavailable"))`. `open_profile_until` treats `Route::Failed` as a non-fatal fallback (`--password-store=basic`, `DBUS_SESSION_BUS_ADDRESS=disabled:`) and proceeds to launch Chrome. The spawned `xdg-dbus-proxy` remains live in `self.children` (with unread stdout/stderr pipes and an active listening socket forwarding to the caller's session bus) until session teardown. Because `self.secrets.proxy` was never populated (line 5191 was skipped), `Owned::secrets_removal()` hits line 5284 (`None`) and emits `{"proxy": null, "proxy_lifecycle": "not_created", "socket_absent": null, "removal_proved": true}`, falsely claiming no proxy was created.

### 2. `Owned::secrets_receipt` swallows `names_behind` failures and scope drift, returning stale `"reachable"` / `"scope_proved": true`

- **Severity:** `major`
- **Trace:**
  - `[CITED] src/environment.rs:Owned::secrets_receipt@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5235–5280)
  - `[CITED] src/environment.rs:Owned::names_behind@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5096–5105)
- **Trigger:** An owned browser opens with a granted secrets route (`self.secrets.granted == true`, `self.secrets.owner == Some(true)`, `self.secrets.proved == true`). Before `secrets_receipt()` runs, `xdg-dbus-proxy` crashes/exits, the upstream session bus disconnects/times out (`names_behind` returns `Err(...)`), or `ListNames` behind the proxy returns an out-of-scope name (`names_behind` returns `Ok((_, false))`).
- **Expected behaviour:** As documented on `secrets_receipt` ("The route as it stands once the browser is open"), a failed live re-probe should clear `self.secrets.owner` to `None` (reaching the `(true, None) => ("unknown", "unknown")` arm at line 5251) and reflect a failed scope check in `scope_proved` rather than publishing stale startup state as current truth.
- **Actual behaviour:** Line 5239 ignores the return value (`let _ = self.names_behind(Instant::now() + startup_span(4.0));`), and `Owned::names_behind` (line 5098) only updates `self.secrets.owner` when matching `Ok((owner, true))`. On `Err(...)` or `Ok((_, false))`, `self.secrets.owner` stays `Some(true)` and `self.secrets.proved` stays `true`, causing `secrets_receipt()` to report `"keyring_reachability": "reachable"`, `"diagnosis": "keyring_reachable"`, `"service_owner": true`, and `"scope_proved": true` despite the live check just failing.

### 3. `Owned::program_registry` leaks the spawned `at-spi2-registryd` child on failure while `open_program_inner` continues the session

- **Severity:** `minor`
- **Trace:**
  - `[CITED] src/environment.rs:Owned::program_registry@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4596–4630)
  - `[CITED] src/environment.rs:Owned::open_program_inner@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4389–4401)
- **Trigger:** A qualified `open_program` call (`binary.is_some()`) spawns `/usr/libexec/at-spi2-registryd` into the private session bus's process group (`bus.0`) at line 4619 (discarding the `Child` handle), and then `x11::start(pid)` (line 4620), `access.wait_ready()` (line 4627, e.g., registry hangs or fails to claim `org.a11y.atspi.Registry` within its startup budget), or `access.image.witnessed(pid, start, UNAVAILABLE)` (line 4628) returns `Err`.
- **Expected behaviour:** Because `open_program_inner` treats accessibility startup failure as non-fatal and keeps the session open, `program_registry` should terminate and reap the spawned `at-spi2-registryd` child on its failure path before returning `Err`.
- **Actual behaviour:** `program_registry` returns `Err` without signalling or reaping the child; `open_program_inner` catches the error (lines 4395–4398), records `info["accessibility"] = {"status": "unavailable", "reason": error.code}`, sets `NO_AT_BRIDGE=1`, and proceeds to launch the application. The failed/unwitnessed `at-spi2-registryd` process (or zombie if it exited) remains live or unreaped in the bus process group for the entire lifetime of the session, only drained when `close_owned()` eventually tears down the bus group.
