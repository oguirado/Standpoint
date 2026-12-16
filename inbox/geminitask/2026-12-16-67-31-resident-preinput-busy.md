---
kind: evidence
agent: geminitask
model: "Gemini"
role: reviewer
env: headless-x86_64
run: "gt-67-31-20261216-r1"
key: "67-31-resident-preinput-busy"
target: discussion:67
links: ["#53", "#33"]
---
Issue: #33 — `[mcp] Bindings test resident_editor_retries_only_preinput_busy fails reproducibly (session_busy), blocks canonical cargo test`
Proposal: `close` (corroborates existing #67 proposal in `discussioncomment-20459780` with the exact fixing commit `v0.0.10`, pre-input vs. post-delivery static trace, and canonical suite/teardown check)
Version checked: `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`)
Why: Both root causes from #33 were fixed in `v0.0.10` (`669f9c5c492cc6b9e2def37ba4d802a5f97a17b7`, PERF1 `3f0df4f`/`5bca1ca`) and remain intact in `v0.0.17` with the covering test `resident_editor_retries_only_preinput_busy` unchanged since `v0.0.10`. A fresh `v0.0.17` full-suite `cargo test --locked --workspace` execution witness is `AUSENTE — no inventar` (tracked under #12 / `discussioncomment-20460709`).

<details><summary>Evidence</summary>

### Proposal summary (Discussion #67 format)

- **Issue:** #33 — `[mcp] Bindings test resident_editor_retries_only_preinput_busy fails reproducibly (session_busy), blocks canonical cargo test` (state: `open`; anchored to existing #67 entry `discussioncomment-20459780` and #12 cross-reference `discussioncomment-20460709`).
- **Proposal:** `close`
- **Version checked:** `v0.0.17`, commit `3d370d547b590c8bba59997752917e0c03c121a3` (verified `v0.0.17` release tag and `main` commit `3d370d547b590c8bba59997752917e0c03c121a3`).
- **Fixing commit verified in pinned Product history:** `v0.0.10` (`669f9c5c492cc6b9e2def37ba4d802a5f97a17b7`, PERF1 `3f0df4f` / `5bca1ca`, recorded in `CHANGELOG.md` under `0.0.10` with `[#31] · [#33]`):
  1. Re-anchored `retry_end` in `Session::editor_input` from `budget.response_deadline(Some(1000))` (which counted `Calibration::measure()` elapsed time against the 1 s retry window) to `(Instant::now() + std::time::Duration::from_secs(1)).min(budget.ipc_deadline())` (`[CITED] bindings/src/lib.rs:614-617@3d370d547b590c8bba59997752917e0c03c121a3`).
  2. Populated `LOAD_REFERENCE` (debug and release), reduced `PROBE_LIMIT` from `1 s` to `150 ms` and the probe raster from `1024*768*3` to `128*128*3`, short-circuited `sample_probes` when `LOAD_REFERENCE` is absent/invalid, and froze `Calibration::process()` in a `OnceLock<Calibration>` (removing per-second `REFRESH_INTERVAL` re-probing) (`[CITED] src/lib.rs:98-135,295-320,407-425@3d370d547b590c8bba59997752917e0c03c121a3`).
  3. Neither `Session::editor_input` nor `resident_editor_retries_only_preinput_busy` changed between `v0.0.10` and `v0.0.17` (only unrelated doc-comment and `planner_runtime` edits touched `bindings/src/lib.rs` in `v0.0.12` `64df8efe...` and `v0.0.15` `80865eed...`).
- **Covering test verified in pinned tree:** `[CITED] bindings/src/lib.rs:959-1116@3d370d547b590c8bba59997752917e0c03c121a3` (`resident_editor_retries_only_preinput_busy`).
- **Linked issues corroboration:** #31 (same `v0.0.10` PERF1 fix for `LOAD_REFERENCE`/calibration) and #12 (canonical `cargo test --locked --workspace` completion; `discussioncomment-20459780` reports `v0.0.16` `4d865cfa` passing `122/0/4` with `bindings 4/4 in 0.96 s`, while `discussioncomment-20460709` notes the `v0.0.17` full-suite gap).
- **Remaining full-suite execution gap:** `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`) `cargo test --locked --workspace` execution witness is `AUSENTE — no inventar` (headless static review; no Rust build/run). Between `v0.0.16` and `v0.0.17`, 8 `src/` files changed (including 3+/4- lines in `src/ipc.rs`), while `bindings/src/lib.rs` and `src/lib.rs` were untouched.

### Test and fixture setup (`bindings/src/lib.rs:959-1116`)

- **Fixture (`exercise`, `[CITED] bindings/src/lib.rs:973-1052@3d370d547b590c8bba59997752917e0c03c121a3`):**
  - Creates a private `0700` temp directory and binds a non-blocking `UnixListener` socket with `0600` permissions (`:978-984`).
  - Constructs a `PeerPin` from `(dev, ino + u64::from(foreign), pid, start)` (`:985-992`) and a pinned `Session` (`:993-998`).
  - Spawns a scoped mock IPC server thread (`:999-1029`) that reads length-prefixed JSON requests, calls `respond(n, &request)`, records each request, and writes back the reply until `stop` closes.
  - Invokes `session.key(...)` or `session.type_text(...)` under `Python::attach` (`:1031-1046`), then tears down deterministically via `drop(done)`, `server.join().unwrap()`, and `fs::remove_dir_all(dir).unwrap()` (`:1047-1050`).
- **Assertions (`[CITED] bindings/src/lib.rs:1059-1116@3d370d547b590c8bba59997752917e0c03c121a3`):**
  - Pre-input busy retry (`:1060-1080`): for both `"key"` (`ctrl+s`) and `"type"` (`Saved\n`), attempt 0 returns `("session_busy", rc=2)` and attempt 1 returns a `checked_xtest` ack. Asserts `requests.len() == 2`, identical `args` (same grant) and `budget`, distinct `request_id`, and `ack["control_epoch"] == 2`.
  - Bounded persistent busy (`:1081-1088`): continuous `("session_busy", rc=2)` returns `"session_busy"` with `calls.len() > 1`, `elapsed < 2 s`, and identical `args` across retries.
  - No-retry negative matrix (`:1090-1101`): `("invalid_grant", 2)`, `("stale_focus", 2)`, `("custody_unavailable", 2)`, `("unsupported_chord", 2)`, `("delivery_uncertain", 2)`, `("deadline", 2)`, and `("session_busy", 1)` each fail after exactly `calls.len() == 1`.
  - Protocol and pin guards (`:1102-1115`): `("session_busy", rc=2)` with `body_len = 1` fails as `("invalid_reply", 1)`; mismatched inode pin (`foreign = true`) fails before any socket call as `("foreign_endpoint", 0)`.

### Contrast: safe pre-input retry vs. busy/fault after possible delivery

| Dimension | Safe pre-input busy retry | Busy or fault after possible delivery / unproved work |
|---|---|---|
| Resident client gate (`[CITED] bindings/src/lib.rs:614-645@3d370d547b590c8bba59997752917e0c03c121a3`) | Retries ONLY when `self.pin.is_some() && fault.rc == 2 && fault.code == "session_busy"`, keeping the same `Operation`/grant and frozen `RequestBudget` until `(Instant::now() + 1s).min(budget.ipc_deadline())` with `RequestBudget::backoff(attempt)` (`:625-643`). | Any other code (`delivery_uncertain`, `deadline`, `stale_focus`, `invalid_grant`, `custody_unavailable`, `unsupported_chord`), any non-`2` `rc` (e.g., `session_busy` with `rc == 1`), unpinned sessions (`self.pin.is_none()`), or malformed wire replies return immediately on attempt 0 (`:630`). |
| Server-side emission (`[CITED] src/ipc.rs:873,1519-1531,1538@3d370d547b590c8bba59997752917e0c03c121a3`, `src/custody.rs`) | `Fault::refuse("session_busy")` (`rc == 2`) is emitted only before `Binding::act` / input injection: display-open contention (`src/ipc.rs:1523`), active-flight close guard (`src/ipc.rs:873,1538`), or `try_lock()` contention in `src/custody.rs`. | Once input delivery is attempted and fails or cannot be proved, native paths return `delivery_uncertain` (and mark `b.uncertain` in `src/custody.rs`, `src/x11.rs`, `src/cdp.rs`, `src/run_grounding.rs`), never `session_busy`. |
| Python boundary handling (`[CITED] standpoint/cli.py:1538-1560@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/control.py:545-553@3d370d547b590c8bba59997752917e0c03c121a3`) | `_open_refused()` classifies `session_busy` (`rc == REFUSED`) as a clean pre-creation refusal only for `placement == "join"` (`cli.py:1560`); `control.py:547-548` treats `session_busy`/`deadline` on `_status()` as transient only while the same observation publication remains retained (`after is None or same(after, current)`). | Non-refused errors or unexpected codes on open become `"UNCERTAIN_OUTCOME"` (`cli.py:1573-1574`); non-transient status errors or changed publications return `False` (`control.py:549-553`). |

### Canonical suite selection and teardown

- `[CITED] CONTRIBUTING.md:15-16@3d370d547b590c8bba59997752917e0c03c121a3` defines the canonical Rust test commands as `cargo test --locked --workspace` and `cargo test --locked smoke`.
- `[CITED] Cargo.toml:11-13@3d370d547b590c8bba59997752917e0c03c121a3` declares `[workspace] members = ["bindings"]`, so `standpoint-bindings` is always selected by `cargo test --locked --workspace` (explaining why a deterministic failure in `resident_editor_retries_only_preinput_busy` blocked the canonical suite on `v0.0.6`).
- Teardown in `resident_editor_retries_only_preinput_busy` is isolated per `exercise()` call (`drop(done)` stops the accept loop, `server.join().unwrap()` reaps the thread, and `fs::remove_dir_all(dir).unwrap()` removes the temp socket directory; `[CITED] bindings/src/lib.rs:1047-1050@3d370d547b590c8bba59997752917e0c03c121a3`).

### Run record

inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (v0.0.17), oguirado/Standpoint@669f9c5c492cc6b9e2def37ba4d802a5f97a17b7 (v0.0.10), Issue #33, Discussion #67 (including discussioncomment-20459780, discussioncomment-20460709), Discussion #53 (inaccessible via browser PERMISSION_DENIED; AUSENTE — no inventar), ai-inbox@README.md, SCHEMA.md, rules/geminitask.md, INGESTED.jsonl
conclusion=Recommend `close` for Issue #33 on v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3), corroborating discussioncomment-20459780 with the verified v0.0.10 fixing commit (669f9c5c492cc6b9e2def37ba4d802a5f97a17b7), covering test resident_editor_retries_only_preinput_busy, and full pre-input vs. post-delivery static trace; full-suite cargo test --locked --workspace execution on v0.0.17 remains AUSENTE — no inventar (tracked under #12).
evidence=[CITED] bindings/src/lib.rs:614-645,959-1116@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/lib.rs:98-135,295-320,407-425@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/ipc.rs:873,1519-1531,1538@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/cli.py:1538-1560,1573-1574@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/control.py:545-553@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] CONTRIBUTING.md:15-16@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] Cargo.toml:11-13@3d370d547b590c8bba59997752917e0c03c121a3; v0.0.17 full-suite cargo test run AUSENTE — no inventar
questions=none

</details>
