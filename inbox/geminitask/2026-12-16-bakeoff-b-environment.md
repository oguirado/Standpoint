---
kind: report
target: wiki
title: Bake-off B — src/environment.rs (GeminiTask)
role: reviewer
---

# Bake-off B — `src/environment.rs` (GeminiTask)

- **Pinned revision:** `oguirado/Standpoint@80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`, blob SHA `056585a9c0bbc45b93ee709e13c81cddfdd6ec52`)
- **Review start (UTC):** `2026-12-16T10:49:10Z`
- **Review end (UTC):** `2026-12-16T10:56:01Z`

## TL;DR

Independent defect and contract-drift review of `src/environment.rs` (5,659 lines of production code plus callers/callees in `src/authority.rs`, `src/profile.rs`, `src/x11.rs`, `src/atspi.rs`, and `src/run_serial.rs`) at commit `80865eed7552de393e5fb2d4ee1224b9a18970d6`.

Overall, the module's custody, TOCTOU-hardening (`openat2`, inode pinning, `pidfd_open`, `WNOWAIT` group reaping), deadline enforcement, and stderr redaction are unusually disciplined. Four concrete defects were identified (**0 blockers, 1 major, 3 minor**):

1. **[major]** Unrecoverable cleanup deadlock and staging/lease leak in `Owned::close_owned` for non-owned cloned profiles (`open_fixture` and cloned `open_profile`) when Chrome exits or times out after creating `Singleton*` markers but before `self.profile_markers` is witnessed.
2. **[minor]** `Owned::secrets_route` swallows post-spawn failures from `Owned::spawn`, leaking a live `xdg-dbus-proxy` with undrained pipes and causing `secrets_removal()` to report `"not_created"`.
3. **[minor]** `tally` breaks out of its read loop and closes `xdg-dbus-proxy` log pipes on `io::ErrorKind::Interrupted` (`EINTR`), risking `SIGPIPE` termination of the live keyring proxy.
4. **[minor]** `adoptees` silently skips `/proc/{pid}/stat` on any `io::Error` (not just `NotFound`), contradicting its fail-closed contract ("Unreadable evidence leaves the census unproved") and allowing escaped-child checks to succeed under descriptor pressure or I/O errors.

## Findings

### 1. Unrecoverable cleanup deadlock and staging/lease leak for non-owned cloned profiles (`major`)

- **Trace:**
  - `[CITED] src/environment.rs:Owned::close_owned@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5587–5632)
  - `[CITED] src/environment.rs:Owned::open_fixture@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4916–4956)
  - `[CITED] src/environment.rs:Owned::open_profile_until@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4804–4817)
  - `[CITED] src/environment.rs:Owned::launch_profile@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5318, 5332–5342)
  - `[CITED] src/profile.rs:singleton_idle@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 103–114)
- **Trigger sequence:**
  1. Open a browser via `Owned::open_fixture` or via `Owned::open_profile` with `lease = None` (private clone). Both paths set `self.profile_cloned = true` while leaving `self.owned_browser = false`.
  2. `Owned::launch_profile` spawns Chrome and records `self.profile_child = Some(pgid)` (line 5318).
  3. Chrome creates at least one singleton symlink (`SingletonLock`, `SingletonSocket`, or `SingletonCookie`) in the private staging tree (`self.dir` or `self.dir/chrome`), then crashes, exits, or hits the startup deadline before `launch_profile` observes `p.native_owner()` and populates `self.profile_markers` (lines 5332–5342). `self.profile_markers` remains `None`.
  4. The caller invokes `owned.rollback()` (`src/authority.rs:4691`, `5264`) -> `teardown()` -> `close_owned()`.
- **Actual behaviour:**
  - All child groups and crashpad helpers are reaped (`self.children.is_empty()`, `helpers_gone == true`, `staging_proved == true`).
  - Line 5589 enters `else if !self.owned_browser && staging_proved && let Some(p) = &self.profile` and calls `p.native_idle()`, which calls `singleton_idle(&root)` (`src/profile.rs:103`). Because the stale `Singleton*` symlink exists, `singleton_idle` returns `Err(Fault::refuse("profile_busy"))`.
  - The `.or_else` handler (lines 5594–5604) requires `self.profile_markers` to be `Some`, so it cannot release the markers and returns `Err("profile_busy")`.
  - Line 5606 only drops `self.profile_lease` on `profile_busy` when `!self.profile_cloned`, so the exclusive flock is retained; line 5610 records `first = Some(Fault::cleanup("profile_busy"))` and leaves `self.profile_child = Some(pgid)`.
  - Line 5617 gates staging removal on `(self.profile_child.is_none() || self.owned_browser)`, which is `false`, so `remove_private_directory(&self.dir, &self.directory)` is skipped.
  - `rollback()` fails with `Fault::cleanup("profile_busy")` and `has_custody(true)` stays `true`. Because nothing ever removes the stale `Singleton*` entry inside the private staging directory, every subsequent `rollback()` retry fails identically forever—permanently leaking the staging directory, the flock descriptor (`self.profile_lease`), and an unremovable `CLEANUP_UNPROVED` pending custody entry.
- **Expected behaviour:**
  - As the comment at lines 5627–5628 already recognizes for `self.owned_browser`, a browser in an exclusively owned cloned staging directory (`self.profile_cloned == true`) can die before startup witnesses all its singleton symlinks. Once all child groups and crashpad helpers are reaped and the pinned staging tree is verified (`self.profile_cloned && helpers_gone && staging_proved`), removing the private staging directory proves cleanup for `open_fixture` and cloned `open_profile` as well, without deadlocking on stale `Singleton*` symlinks.

---

### 2. `Owned::secrets_route` swallows post-spawn failure from `Owned::spawn`, leaking a live `xdg-dbus-proxy` and falsifying `secrets_removal()` (`minor`)

- **Trace:**
  - `[CITED] src/environment.rs:Owned::secrets_route@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5147–5149, 5191–5218)
  - `[CITED] src/environment.rs:Owned::spawn@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4010–4037)
  - `[CITED] src/environment.rs:Owned::secrets_removal@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5283–5305)
- **Trigger sequence:**
  1. During `Owned::open_owned_browser_until` -> `open_profile_until` -> `Owned::secrets_route`, line 5147 calls `self.spawn(&mut cmd, Stdio::piped(), None)` to launch `xdg-dbus-proxy --filter --log --talk=org.freedesktop.secrets`.
  2. Inside `Owned::spawn`, `cmd.spawn()` succeeds and pushes the running `Group` onto `self.children` (line 4023), after which `LAUNCHED.lock()` (line 4031) or `x11::start(pid)` (line 4034, e.g., under transient `EMFILE` or `/proc` read failure) returns `Err`.
- **Actual behaviour:**
  - Line 5147 swallows the error with `let Ok((pid, start)) = self.spawn(...) else { return Ok(Route::Failed("proxy_unavailable")); };`, without checking whether `self.children` grew, without reaping the spawned proxy, and without removing its socket.
  - `open_profile_until` treats `Route::Failed("proxy_unavailable")` as non-fatal and launches Chrome with `--password-store=basic`, while the spawned `xdg-dbus-proxy` remains running in `self.children` with an active connection to the caller's session bus and undrained `stdout`/`stderr` pipes for the entire session.
  - Because `self.secrets.proxy` remains `None`, `Owned::secrets_removal()` at close time reports `{"proxy": null, "proxy_lifecycle": "not_created", "socket_absent": null, "removal_proved": true}` even though a proxy process was spawned and later reaped by `close_owned()`.
- **Expected behaviour:**
  - Distinguish a pre-spawn failure from a post-spawn failure (e.g., check `self.children.len()` before/after `self.spawn`, or only map pre-spawn `cmd.spawn()` errors to `Route::Failed("proxy_unavailable")`). If a child was spawned before `self.spawn` failed, either propagate the error so rollback cleans it up, or reap the group and remove the socket before returning `Route::Failed`.

---

### 3. `tally` exits and closes `xdg-dbus-proxy` log pipes on `EINTR` (`minor`)

- **Trace:**
  - `[CITED] src/environment.rs:tally@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3696–3713)
  - `[CITED] src/environment.rs:Owned::secrets_route@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 5150–5166)
  - Contrast with `[CITED] src/environment.rs:LaunchStderr::start@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 1705–1710)
- **Trigger sequence:**
  1. `Owned::secrets_route` spawns `xdg-dbus-proxy --filter --log` with piped `stdout` and `stderr`, drained by two threads running `tally(pipe, calls)`.
  2. A blocking `pipe.read(&mut buffer)` at line 3699 returns `Err(e)` with `e.kind() == io::ErrorKind::Interrupted` (`EINTR`).
- **Actual behaviour:**
  - Line 3700 matches `Ok(0) | Err(_) => break`, exiting the drain thread and dropping `pipe` (closing the read end). On the next `--log` write by `xdg-dbus-proxy`, the kernel delivers `SIGPIPE` / `EPIPE`, terminating the active keyring proxy mid-session and silently ending call accounting.
- **Expected behaviour:**
  - Handle `Err(e) if e.kind() == io::ErrorKind::Interrupted => continue` (matching `LaunchStderr::start` at line 1708) so transient signal interruptions do not sever the proxy's log pipes.

---

### 4. `adoptees` silently skips non-`NotFound` errors reading `/proc/{pid}/stat`, violating its fail-closed census contract (`minor`)

- **Trace:**
  - `[CITED] src/environment.rs:adoptees@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3217–3244)
  - `[CITED] src/environment.rs:census@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 3249–3277)
  - `[CITED] src/environment.rs:Owned::close_instance@80865eed7552de393e5fb2d4ee1224b9a18970d6` (lines 4714–4737)
- **Trigger sequence:**
  1. During `Owned::close_instance` -> `census` -> `adoptees`, `host_children()` lists an adopted escaped child PID.
  2. `fs::read_to_string(format!("/proc/{pid}/stat"))` at line 3224 fails with an error other than `io::ErrorKind::NotFound` (for example, `EMFILE` under file-descriptor exhaustion, `EACCES`, or `EIO`).
- **Actual behaviour:**
  - Line 3224 (`let Ok(stat) = ... else { continue; };`) silently swallows all I/O errors and omits the PID from `found`. If that PID is the only escaped child, `adoptees()` returns `Ok(vec![])`, `census()` returns `Ok(())`, and `close_instance()` removes staging and releases custody—turning an unreadable-evidence failure into a clean close.
  - This directly contradicts the function's documented contract at line 3218 (`"Unreadable evidence leaves the census unproved."`) and diverges from every other `/proc` scanner in the same module (`reap_profile_crashpad` line 1329, `process_children` line 1390, and `browser_processes` line 3826 all `continue` strictly on `io::ErrorKind::NotFound` and propagate all other errors).
- **Expected behaviour:**
  - Match on the `io::Error`: `continue` only on `io::ErrorKind::NotFound` (process reaped concurrently) and return `Err(Fault::cleanup(e))` on any other error so unreadable evidence leaves the census unproved.
