---
kind: report
target: wiki
title: "Bake-off B — src/environment.rs (GeminiTask)"
role: reviewer
---

- **Start time (UTC):** `2026-12-16T11:16:17Z`
- **End time (UTC):** `2026-12-16T11:22:08Z`
- **Repository:** `oguirado/Standpoint`
- **Commit SHA:** `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`)
- **Module reviewed:** `src/environment.rs` (with callers/callees verified in `src/authority.rs`, `src/run_serial.rs`, `src/atspi.rs`, `src/x11.rs`, `src/ipc.rs`, `src/profile.rs`, `src/lib.rs`, `bindings/src/lib.rs`, `MAP.md`, and `docs/RUNBOOK.md`)

## TL;DR

`src/environment.rs` is heavily hardened around fd-pinned directory creation/cleanup, process-group custody, X11 display authentication, and bounded waits. Four concrete defects were verified at `80865eed7552de393e5fb2d4ee1224b9a18970d6` (2 `major`, 2 `minor`, 0 `blocker`):

1. **Major — Swallowed non-`ENOENT` procfs errors in `adoptees()`:** turns unreadable child evidence into a proved-clean escape census during `Owned::close_instance()`, violating the function's documented contract.
2. **Major — Unsignalled process group on natural leader exit in `SerialChild::close()`:** if the serial child leader exits before `close()` while a descendant remains in its PGID, `close()` reaps the leader without sweeping the group, permanently preventing retries from signalling the surviving descendant or releasing the `LAUNCHED` entry.
3. **Minor — Unterminated `at-spi2-registryd` child on readiness failure in `Owned::program_registry()`:** when accessibility startup fails, `open_program_inner()` continues launching the program without killing or reaping the spawned registry process.
4. **Minor — Swallowed post-fork `Owned::spawn()` error in `Owned::secrets_route()`:** if `self.spawn()` fails after pushing `xdg-dbus-proxy` into `self.children` (e.g., `EMFILE` in `x11::start`), `secrets_route()` returns `Route::Failed("proxy_unavailable")` without reaping the proxy or recording `self.secrets.proxy`, leaving unread pipes and a misleading `not_created` removal receipt.

## Findings

### 1. `adoptees()` swallows non-`ENOENT` errors reading `/proc/{pid}/stat`, turning unreadable evidence into a proved-clean census

- **Concrete trace:** `[CITED] src/environment.rs:adoptees@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3217–3244), called from `[CITED] src/environment.rs:census@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 3250) and `[CITED] src/environment.rs:Owned::close_instance@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 4721).
- **Trigger input or sequence:**
  1. A launched program escapes its process group and is adopted by the subreaper host (so its PID is returned by `host_children()`).
  2. During `Owned::close_instance()` → `census()` → `adoptees()`, `fs::read_to_string(format!("/proc/{pid}/stat"))` fails with a non-`NotFound` error (e.g., `EMFILE` or `PermissionDenied`).
  3. Unlike sibling procfs readers (`reap_profile_crashpad` lines 1326–1331, `process_children` lines 1388–1392, `browser_processes` lines 3824–3828), `adoptees()` does not distinguish `io::ErrorKind::NotFound` from other I/O errors and executes `continue`.
- **Expected vs. actual behaviour:**
  - **Expected:** Per the doc comment (`Unreadable evidence leaves the census unproved.`), only `io::ErrorKind::NotFound` should be skipped; any other I/O error must propagate as `Err(...)` so `census()` fails cleanup and retains staging custody.
  - **Actual:** Every read error on `/proc/{pid}/stat` is silently ignored. `adoptees()` omits the child and returns `Ok(vec![])`, `census()` returns `Ok(())`, and `close_instance()` removes staging and reports cleanup proved while an escaped child is still alive.
- **Severity:** `major`

### 2. `SerialChild::close()` reaps a naturally exited leader without signalling surviving PGID descendants, making cleanup permanently unrecoverable

- **Concrete trace:** `[CITED] src/environment.rs:SerialChild::close@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1274–1316; struct invariant at lines 1060–1061), called from `[CITED] src/run_serial.rs:Serial::cleanup_resources@80865eed7552de393e5fb2d4ee1224b9a18970d6` (line 1089).
- **Trigger input or sequence:**
  1. A `SerialChild` leader spawns a descendant in its own process group (`self.pgid()`) and then exits on its own before `SerialChild::close(end)` is called.
  2. `SerialChild::close(end)` observes `self.exit.is_none()` and `gone == true` while `self.method == "natural"`, skipping both `SIGTERM` (line 1280) and `SIGKILL` (line 1288).
  3. Line 1297 calls `self.collect()?`, reaping the leader and setting `self.exit = Some(...)`.
  4. In the drain loop (lines 1302–1314), `self.absent()?` returns `Ok(false)` because the surviving descendant still holds the PGID, returning `Err(Fault::cleanup("serial group disappearance unproved"))`.
- **Expected vs. actual behaviour:**
  - **Expected:** Before reaping the leader during teardown, `SerialChild::close()` should sweep any surviving members of `self.pgid()` (mirroring `Group::close()` at lines 2232–2233) so the leader remains waitable until the last group signal is delivered.
  - **Actual:** The leader is reaped without ever signalling the group. Surviving descendants remain alive, `LAUNCHED` retains `self.pgid()`, and any retry of `SerialChild::close()` skips lines 1275–1296 because `self.exit.is_some()`, permanently failing with `serial group disappearance unproved`.
- **Severity:** `major`

### 3. `Owned::program_registry()` leaks the spawned `at-spi2-registryd` child when readiness fails and program open continues

- **Concrete trace:** `[CITED] src/environment.rs:Owned::program_registry@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4596–4630), called from `[CITED] src/environment.rs:Owned::open_program_inner@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4389–4401).
- **Trigger input or sequence:**
  1. `open_program_inner()` starts the private session bus and calls `self.program_registry(...)`.
  2. `cmd.spawn()` succeeds (spawning `at-spi2-registryd` into `dbus-daemon`'s process group) and drops the `Child` handle.
  3. `access.wait_ready()` times out or fails (or `x11::start(pid)` / `witnessed(...)` returns `Err`), and `open_program_inner()` catches the `Err`, sets `NO_AT_BRIDGE=1`, and continues running the program session.
- **Expected vs. actual behaviour:**
  - **Expected:** On failure after `cmd.spawn()`, `program_registry()` should terminate and reap the `at-spi2-registryd` child it spawned before returning `Err` to the fallback path.
  - **Actual:** The spawned `at-spi2-registryd` process is neither signalled nor reaped on failure and remains running (or an unreaped zombie) for the lifetime of the session.
- **Severity:** `minor`

### 4. `Owned::secrets_route()` swallows post-fork `Owned::spawn()` errors without reaping the spawned `xdg-dbus-proxy`

- **Concrete trace:** `[CITED] src/environment.rs:Owned::secrets_route@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5147–5149), calling `[CITED] src/environment.rs:Owned::spawn@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4010–4037), and observed in `[CITED] src/environment.rs:Owned::secrets_removal@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5283–5287).
- **Trigger input or sequence:**
  1. `self.spawn(&mut cmd, Stdio::piped(), None)` spawns `xdg-dbus-proxy` and pushes the new `Group` into `self.children` (lines 4016–4029).
  2. Immediately afterward inside `Owned::spawn()`, `LAUNCHED.lock()` or `x11::start(pid)` fails (e.g., `EMFILE`).
  3. `secrets_route()` catches the `Err` via `let Ok(...) = ... else { return Ok(Route::Failed("proxy_unavailable")); };`, skipping pipe-drain threads and failure cleanup, and `open_profile_until()` proceeds to launch Chrome.
- **Expected vs. actual behaviour:**
  - **Expected:** If `self.spawn()` fails after pushing a child into `self.children`, `secrets_route()` should reap that newly pushed group and remove any socket it created before falling back to `Route::Failed("proxy_unavailable")`.
  - **Actual:** The spawned `xdg-dbus-proxy` remains live in `self.children` with open, unread pipes for the lifetime of the browser session, while `secrets_removal()` reports `"proxy_lifecycle": "not_created", "removal_proved": true`.
- **Severity:** `minor`
