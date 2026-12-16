---
kind: report
target: wiki
title: Bake-off B — src/environment.rs (GeminiTask)
role: reviewer
---

# Independent Defect & Contract-Drift Review: `src/environment.rs`

- **Repository / Commit:** `oguirado/Standpoint` @ `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module:** `src/environment.rs` (blob SHA `056585a9c0bbc45b93ee709e13c81cddfdd6ec52`)
- **Start time (UTC):** `2026-12-16T11:00:57Z`
- **End time (UTC):** `2026-12-16T11:06:59Z`

## TL;DR

Review of `src/environment.rs` (5,659 lines of implementation plus callers and contracts at `80865eed7552de393e5fb2d4ee1224b9a18970d6`) identified **4 real defects** (**0 blocker, 3 major, 1 minor**):

1. **Major:** `Owned::open_program_inner` discards `retry_poll`'s expiration result and checks `Instant::now() < until` at the top of the loop with `"window_unproved"`, bypassing the `ambiguous_window` and unqualified `launcher_exited` timeout handlers at the bottom of the loop and flipping retryable refusals into non-retryable `WINDOW_UNPROVED`.
2. **Major:** `Owned::secrets_route` swallows post-spawn errors from `Owned::spawn` into `Ok(Route::Failed("proxy_unavailable"))` without reaping the `xdg-dbus-proxy` `Group` already pushed to `self.children`, leaking a live proxy process with undrained pipes for the session while `secrets_removal()` reports `"proxy_lifecycle": "not_created"`.
3. **Major:** `Owned::program_registry` drops the `Child` handle of `at-spi2-registryd` immediately on spawn and never kills or reaps it when readiness or witnessing fails, while `Owned::open_program_inner` swallows the error and continues the session—leaking a live or zombie `at-spi2-registryd` in the bus process group for the session's lifetime.
4. **Minor:** `adoptees()` skips *all* `fs::read_to_string("/proc/{pid}/stat")` errors instead of only `ErrorKind::NotFound`, turning non-`NotFound` procfs read failures (e.g. `EMFILE`) into a clean escapee census in violation of its documented `"Unreadable evidence leaves the census unproved"` invariant.

## Findings

### 1. `Owned::open_program_inner` overwrites `ambiguous_window` and unqualified `launcher_exited` with `window_unproved` on timeout

- **Severity:** `major`
- **Trace:**
  - `[CITED] src/environment.rs:Owned::open_program_inner@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4443–4519)
  - `[CITED] src/authority.rs:retry_named_poll@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 6277–6286)
  - `[CITED] standpoint/coordinator.py@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 494–498)
- **Trigger:**
  1. Launch a program via `open_program` that either:
     - maps two or more eligible primary windows simultaneously (so `select_main(found, focus)` returns `Err(Fault::refuse("ambiguous_window"))`), or
     - uses an unqualified launch (`binary.is_none()`, such as `Launch::Gedit` or unqualified `Launch::Argv`) whose process exits without mapping a window (so line 4445's `if binary.is_some()` guard is skipped and `select_main` returns `Ok(None)`).
  2. While `Instant::now() < until`, lines 4505–4514 do not match, so control enters `_ => { crate::authority::retry_poll(until); }` (line 4516).
  3. On the final poll slice (`remaining <= 25ms`), `retry_poll(until)` sleeps `remaining` until `Instant::now() >= until` and returns `false`—which line 4516 discards.
  4. The next iteration immediately executes line 4444: `require(Instant::now() < until, "window_unproved")?;` and returns `Err(Fault::refuse("window_unproved"))`.
  5. Lines 4506 (`Err(e) if Instant::now() >= until => return Err(e)`) and 4507–4514 (`Ok(_) if Instant::now() >= until => ... "launcher_exited"`) are therefore bypassed whenever the deadline expires during `retry_poll` (the standard case whenever the X11 scan completes before the last 25 ms slice).
- **Expected vs. Actual:**
  - **Expected:** Persistent multi-window ambiguity returns `ambiguous_window` (`AMBIGUOUS_WINDOW`, retryable in `docs/RUNBOOK.md` and `standpoint/coordinator.py`), and an exited unqualified launcher returns `launcher_exited` (`LAUNCHER_EXITED`, retryable).
  - **Actual:** Both exit at line 4444 with `window_unproved`, which `standpoint/coordinator.py` maps to non-retryable `WINDOW_UNPROVED`.

---

### 2. `Owned::secrets_route` swallows post-spawn errors from `Owned::spawn` and leaks `xdg-dbus-proxy` while reporting `"proxy_lifecycle": "not_created"`

- **Severity:** `major`
- **Trace:**
  - `[CITED] src/environment.rs:Owned::secrets_route@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5147–5166, 5191–5218)
  - `[CITED] src/environment.rs:Owned::spawn@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4010–4037)
  - `[CITED] src/environment.rs:Owned::open_profile_until@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4854–4876)
  - `[CITED] src/environment.rs:Owned::secrets_removal@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5283–5305)
- **Trigger:**
  1. During `Owned::open_owned_browser` for an account profile clone with `secrets_access = true`, `Owned::secrets_route` calls `self.spawn(&mut cmd, Stdio::piped(), None)` at line 5147.
  2. Inside `Owned::spawn`, `cmd.spawn()` succeeds (spawning `xdg-dbus-proxy` with piped `stdout` and `stderr`) and pushes `Group { child, pgid, since: None, reaped: false, launch_stderr: None }` onto `self.children` (lines 4023–4029).
  3. Either `LAUNCHED.lock()` (line 4030) or `x11::start(pid)?` (line 4034, e.g., transient `/proc/{pid}` read error or `EMFILE`) returns `Err`.
  4. `secrets_route` catches the error via `let Ok((pid, start)) = self.spawn(...) else { return Ok(Route::Failed("proxy_unavailable")); };` (lines 5147–5149) without checking whether `self.children` grew, without calling `self.reap_group(...)` (unlike line 5210), without unlinking `&socket`, and without populating `self.secrets.proxy`.
  5. `open_profile_until` treats `Route::Failed("proxy_unavailable")` as a non-fatal fallback to `--password-store=basic` and launches Chrome.
- **Expected vs. Actual:**
  - **Expected:** If `Owned::spawn` fails after starting `xdg-dbus-proxy` and appending to `self.children`, the pushed `Group` is reaped (and any socket removed) before falling back, or the failure is propagated to abort and roll back the open.
  - **Actual:** The post-spawn error is silently converted into `Route::Failed("proxy_unavailable")`. The spawned `xdg-dbus-proxy` remains running in `self.children` with undrained `stdout`/`stderr` pipes (lines 5150–5166 were skipped) for the entire browser session, while `secrets_receipt()` reports `"reason": "proxy_unavailable"` and `secrets_removal()` reports `"proxy": null, "proxy_lifecycle": "not_created", "removal_proved": true`.

---

### 3. `Owned::program_registry` leaks `at-spi2-registryd` on readiness/witness failure while `open_program_inner` continues the session

- **Severity:** `major`
- **Trace:**
  - `[CITED] src/environment.rs:Owned::program_registry@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4596–4630)
  - `[CITED] src/environment.rs:Owned::open_program_inner@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4389–4401)
- **Trigger:**
  1. Launch a qualified `Launch::Argv` program (`binary.is_some()`).
  2. `Owned::program_registry` spawns `/usr/libexec/at-spi2-registryd` in the session bus's process group (`bus.0`) via `let pid = cmd.spawn().map_err(|_| Fault::refuse(UNAVAILABLE))?.id();` (line 4619), immediately dropping the `std::process::Child` handle.
  3. One of `x11::start(pid)` (line 4620), `access.wait_ready()` (line 4627, e.g., slow registry startup exceeding the 5 s / budget limit or bus verification failure), or `access.image.witnessed(pid, start, UNAVAILABLE)` (line 4628) returns `Err`.
  4. `open_program_inner` catches `Err(error)` at lines 4395–4398, records `info["accessibility"] = {"status": "unavailable", "reason": error.code}`, sets `NO_AT_BRIDGE=1`, and continues launching and running the session.
- **Expected vs. Actual:**
  - **Expected:** When `program_registry` fails after spawning `at-spi2-registryd`, the spawned child is terminated and reaped before `open_program_inner` falls back to `"unavailable"` and proceeds with the session.
  - **Actual:** The `Child` handle is discarded on spawn and no cleanup occurs on error. A timed-out `at-spi2-registryd` stays running live on the private session bus (or an exited one sits as an unreaped zombie direct child of the host process) for the entire session lifetime until `close_instance` drains the bus process group.

---

### 4. `adoptees()` swallows non-`NotFound` `/proc/<pid>/stat` read errors, contradicting its census-unproved contract

- **Severity:** `minor`
- **Trace:**
  - `[CITED] src/environment.rs:adoptees@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3217–3244)
  - `[CITED] src/environment.rs:census@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3249–3277)
- **Trigger:**
  1. During `Owned::close_instance` -> `census()` -> `adoptees()`, `host_children()` returns a live or zombie child PID.
  2. `fs::read_to_string(format!("/proc/{pid}/stat"))` (line 3224) fails with a non-`NotFound` error (e.g., `EMFILE`, `EACCES`, or `EIO`).
  3. Line 3224 executes `let Ok(stat) = fs::read_to_string(...) else { continue; };`, skipping the PID instead of propagating the error (unlike `reap_profile_crashpad` at lines 1329–1330, `process_children` at lines 1390–1391, and `browser_processes` at lines 3826–3827, which only skip `ErrorKind::NotFound`).
- **Expected vs. Actual:**
  - **Expected:** Per the doc comment at line 3218 (`"Unreadable evidence leaves the census unproved"`), only `io::ErrorKind::NotFound` (a child that disappeared concurrently) should be skipped; other I/O errors should return `Err(Fault::cleanup(...))`.
  - **Actual:** Any `read_to_string` error is silently ignored, allowing `census()` to return `Ok(())` and report a clean close even when an escaped child's `/proc/<pid>/stat` was unreadable.
