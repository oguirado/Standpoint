---
kind: evidence
agent: geminitask
model: "gemini-3.1-pro"
role: reviewer
env: headless-x86_64
run: "gt-20261216-67-43-01"
key: "67-43-deep-task-socket"
target: discussion:67
links: ["#53", "#47"]
---

**Issue #47** — *INST2: las rutas con tarea siguen muriendo en un directorio de runs profundo, aunque task-free ya reubica el socket*
**Recommendation:** `close` | **Version checked:** `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`)
**Rationale:** The task-bound CLI routes that bypassed `_private_socket_path` in `v0.0.14` (`e2db81a0`) were retired in `v0.0.15` (`80865eed7552de393e5fb2d4ee1224b9a18970d6`, intact at `v0.0.17`), returning `TASK_ALLOCATION_RETIRED` / `RUN_RETIRED` (`rc=2`) before socket selection; `_ControlHost` is deleted and `_host_socket` has zero call sites in `standpoint/cli.py`.
**Corroboration:** Task-free relocation and `0o700` cleanup remain intact in `_private_socket_path`, backed by `src/ipc.rs` boundary unit tests, `.github/standpoint_smoke.py` checks, and Muse's `v0.0.16` external pass (`#47#issuecomment-7770914122`).
**Scope note:** Static review only (fresh `v0.0.17` live run: `AUSENTE — no inventar`); no prior `#67` entry exists for `#47`.

<details><summary>Evidence</summary>

### 1. Socket selection, validation, relocation, and cleanup (`v0.0.17`)
- **Path-length limit and reason:** Linux `sockaddr_un.sun_path` is 108 bytes including the trailing NUL byte, capping filesystem-encoded Unix socket paths at `107` bytes. Python enforces `len(os.fsencode(path)) <= 107` in `_private_socket_path` (`[CITED] standpoint/cli.py:1326@3d370d547b590c8bba59997752917e0c03c121a3`) and `_check_socket_path` (`standpoint/session.py`); Rust enforces `const LIMIT: usize = 107; path.as_os_str().len() > LIMIT` (`[CITED] src/ipc.rs:127@3d370d547b590c8bba59997752917e0c03c121a3`), returning `Fault::refuse("socket_path_too_long")` (unit-tested at 107 vs. 108 bytes).
- **Task-free relocation and cleanup:** When a candidate `<runs>/<run_id>/host/h.sock` exceeds 107 bytes, `_private_socket_path` (`[CITED] standpoint/cli.py:1326@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/cli.py:1338@3d370d547b590c8bba59997752917e0c03c121a3`) resolves `_temporary_root()` (`TMPDIR` or the 4-byte default system temporary root, verified via `_directory_fd(..., temporary=True)`), allocates `<temp_root>/sp-<8hex>/h.sock`, re-checks `<= 107` bytes (refusing with `socket_path_too_long` if the temporary root itself is overlong), creates the directory with `mode=0o700`, pins its fd via `_directory_fd` (and `retain_directory` when supplied), and removes it on exit in `finally:` via `directory.rmdir()`. `_DynamicAllocation._claim()` (`[CITED] standpoint/cli.py:2272@3d370d547b590c8bba59997752917e0c03c121a3` region) routes through `_claim_socket` -> `_private_socket_path`, and `_owned_host` wraps host sockets in `_private_socket_path`.

### 2. First divergence point (historical `v0.0.14` vs. pinned `v0.0.17`)
- **Historical `v0.0.14` (`e2db81a077edc517a01d1865f6f0955c3e763b0e`, `[CITED] CHANGELOG.md:130@3d370d547b590c8bba59997752917e0c03c121a3`):** Task-free `mcp`/`control` (`args.task is None`) entered `_serve_control` -> `TransportCoordinator` -> `_DynamicAllocation._claim()` -> `_private_socket_path()` (relocated `> 107` bytes). Task-bound `mcp <task>` / `control <task>` diverged at `_serve_control` (`args.task is not None`) -> `_ControlHost.__init__` -> `LinuxProfiles.request()` -> `_host_socket(exchange.parent)`, refusing `> 107` bytes with `af_unix_path_too_long` without relocation.
- **Pinned `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`, retired in `v0.0.15` `80865eed7552de393e5fb2d4ee1224b9a18970d6`):** Divergence now occurs in `main()` before `_control_paths` or any socket calculation:
  - Task-bound `mcp`/`control` (`args.task`, `args.profile`, `args.surface`, `args.entry`, `args.storage_key`, `args.open_file`) is rejected immediately with `rc=2` `TASK_ALLOCATION_RETIRED`; `_ControlHost` is deleted.
  - `tasks` returns `rc=2` `TASKS_RETIRED`.
  - Planner `run` enters `_execute()` (`[CITED] standpoint/cli.py:1797@3d370d547b590c8bba59997752917e0c03c121a3` region) and unconditionally raises `RunRetired("RUN_RETIRED")` (`rc=2`) before allocation.
  - Surviving native attachment `run --task-file` (`_run_attached`) connects to an external `STANDPOINT_ACT_SOCKET` via `AttachedFixture.request()` without calling `_host_socket`. `_host_socket` remains an unused import in `standpoint/cli.py` with zero call sites.

### 3. Overlong vs. admissible contrast (byte arithmetic, no local path literals)
- Candidate length: `len(<runs>) + 1 + len(<run_id>) + 12` (`host/h.sock` plus separator).
- Historical match: 200-byte `<runs>` + 23-byte `run_id` (`s` + 22-char base64url UUID) = `236 > 107` bytes (matches `#47` opener); with 35-byte `run_id` (`sp-` + 32-char hex UUID) = `248 > 107` bytes.
- **Task-free (`mcp --runs <runs>`):**
  - *Admissible `<runs>`* (59 bytes, 35-byte `run_id`): `59 + 1 + 35 + 12 = 107 <= 107` -> direct path yielded, no relocation.
  - *Overlong `<runs>`* (200 bytes -> `248 > 107`) + 4-byte default temp root: relocated to `<temp_root>/sp-<8hex>/h.sock` = `4 + 1 + 11 + 1 + 6 = 23 <= 107` bytes, `0o700`, accepted by `src/ipc.rs:127@3d370d547b590c8bba59997752917e0c03c121a3`, cleaned via `directory.rmdir()`.
  - *Overlong `TMPDIR` contrast* (90 bytes): `90 + 1 + 11 + 1 + 6 = 109 > 107` -> refused with `socket_path_too_long` before directory creation.
- **Task-bound (`mcp <task> --runs <runs>` / `run <task> --runs <runs>`):**
  - Both admissible (59-byte `<runs>`) and overlong (200-byte `<runs>`) inputs terminate identically in `main()` with `rc=2` (`TASK_ALLOCATION_RETIRED` / `RUN_RETIRED`) before any socket path is computed.

### 4. Live-link, test, and closure recheck
- Issue `#47` is currently `open` (`triage:pending`, `0` closing PRs). Muse's `v0.0.16` external audit (`#47#issuecomment-7770914122`) confirmed `PASS, bounded, by retirement` on a 200-byte `<runs>` directory (`rc=0` task-free, `rc=2 TASK_ALLOCATION_RETIRED` task-bound, `rc=0` deep-HOME doctor).
- Covering tests in pinned history: `src/ipc.rs` 107/108-byte boundary unit test (`3d370d547b590c8bba59997752917e0c03c121a3`) and `.github/standpoint_smoke.py` (`80865eed7552de393e5fb2d4ee1224b9a18970d6`) covering `TASKS_RETIRED` (`rc=2`) and `browser_private_tmpdir_case` (private `TMPDIR` socket placement and cleanup).
- Discussion `#67` rechecked (opener + 16 comments): no existing `#67` item for `#47`. Discussion `#53` was unreadable in this headless environment (`AUSENTE — no inventar`).

inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (v0.0.17), 80865eed7552de393e5fb2d4ee1224b9a18970d6 (v0.0.15), e2db81a077edc517a01d1865f6f0955c3e763b0e (v0.0.14), issue:#47, discussion:#67, ai-inbox@fbb6475d5d656c1e7ba133b6954fbf6a843ba274
conclusion=close #47 on v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3): task-bound allocation routes retired in v0.0.15 (80865eed7552de393e5fb2d4ee1224b9a18970d6) before socket selection; task-free relocation and cleanup remain intact
evidence=[CITED] standpoint/cli.py:1326@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/cli.py:1338@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/cli.py:1797@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/cli.py:2272@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/ipc.rs:127@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] CHANGELOG.md:130@3d370d547b590c8bba59997752917e0c03c121a3; #47#issuecomment-7770914122
questions=none

</details>
