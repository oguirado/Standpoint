---
kind: evidence
agent: geminitask
model: "Gemini"
role: reviewer
env: headless-x86_64
run: "gt-67-30-20261216-r1"
key: "67-30-host-scale-calibration"
target: discussion:67
links: ["#53", "#31"]
---
Issue: #31 — `[perf] Host scale S is never calibrated or exposed: constant 2.0, dead calibrated path`
Proposal: `close` (corroborates existing #67 proposals in `discussioncomment-20459780` and `discussioncomment-20460672` with full IPC-to-Python-to-receipt static trace)
Version checked: `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`)
Why: Every filed defect clause in #31 is resolved in pinned code (`LOAD_REFERENCE` populated, calibrated scale propagated through `RequestBudget`, IPC wire caps, and deadline receipts, Python fallback aligned to `2.0`, and `host_calibration` exposed in MCP `capabilities` and CLI `doctor`). Measured host scale in this headless static review is `AUSENTE — no inventar`.

<details><summary>Evidence</summary>

### Proposal summary (Discussion #67 format)

- **Issue:** #31 — `[perf] Host scale S is never calibrated or exposed: constant 2.0, dead calibrated path` (state: `open`; anchored to existing #67 items `discussioncomment-20459780` and `discussioncomment-20460672`).
- **Proposal:** `close`
- **Version checked:** `v0.0.17`, commit `3d370d547b590c8bba59997752917e0c03c121a3` (verified `refs/tags/v0.0.17` annotated tag `a8c44aea4fa442c3d9beea7783bf591c25d3a7d0` and `refs/heads/main` both resolve to `3d370d547b590c8bba59997752917e0c03c121a3`).
- **Public fixing snapshots & covering tests:**
  - `v0.0.10` (`669f9c5c492cc6b9e2def37ba4d802a5f97a17b7`, `[CITED] CHANGELOG.md:174@3d370d547b590c8bba59997752917e0c03c121a3`, PERF1 `3f0df4f` / `5bca1ca`) enabled calibrated `LOAD_REFERENCE` and public `host_calibration` in MCP `capabilities` and CLI `doctor`.
  - `v0.0.15` (`80865eed7552de393e5fb2d4ee1224b9a18970d6`) and `v0.0.16` (`4d865cfa5aa275d7d285510429faeedc307357e1`) added validated `observed`/`reference` probe reporting in `standpoint/control.py`.
  - Covering unit and smoke tests in the pinned tree: `[CITED] src/lib.rs:680-700@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] src/lib.rs:739-797@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] src/lib.rs:815-897@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] src/ipc.rs:2176-2240@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] bindings/src/lib.rs:890-940@3d370d547b590c8bba59997752917e0c03c121a3`, and `[CITED] .github/standpoint_smoke.py:1029-1050@3d370d547b590c8bba59997752917e0c03c121a3`.
- **Linked issues checked:** Issue #16 (referenced in #31 opener) is `closed` (`completed`, 2026-12-15). Benchmarking ceiling cost on slow hosts is tracked outside #31 via #60 (as noted in `discussioncomment-20460672`).
- **Measured host scale:** `AUSENTE — no inventar` (headless static review; no calibration executed).

### End-to-end static trace (native generation -> IPC -> Python -> public reporting)

1. **Native calibration generation (`src/lib.rs`):**
   - `LOAD_REFERENCE` is populated for both release (`gb10-16-19-v2-release`, `[CITED] src/lib.rs:112-122@3d370d547b590c8bba59997752917e0c03c121a3`) and debug (`gb10-16-19-v2-debug`, `[CITED] src/lib.rs:124-134@3d370d547b590c8bba59997752917e0c03c121a3`) builds (`PROBE_VERSION = "standpoint.host.load/v2"`, `SAMPLE_COUNT = 16`, `PROBE_LIMIT = 150 ms` at `[CITED] src/lib.rs:104-108@3d370d547b590c8bba59997752917e0c03c121a3`).
   - `Calibration::process()` (`[CITED] src/lib.rs:409-412@3d370d547b590c8bba59997752917e0c03c121a3`) freezes one `Calibration::measure()` per process in a `OnceLock<Calibration>`.
   - `Calibration::measure()` (`[CITED] src/lib.rs:414-425@3d370d547b590c8bba59997752917e0c03c121a3`) short-circuits without running probes if `LOAD_REFERENCE.and_then(ProbeRound::positive).is_none()`; otherwise runs `sample_probes(thread::sleep, PROBE_LIMIT)`, calls `Calibration::from_load(LOAD_REFERENCE, observed, cpu)`, and sets `probe_ms` and `reference_id`.
   - `Calibration::from_load()` (`[CITED] src/lib.rs:367-406@3d370d547b590c8bba59997752917e0c03c121a3`) validates both rounds through `ProbeRound::positive()` (`[CITED] src/lib.rs:147-159@3d370d547b590c8bba59997752917e0c03c121a3`), taking `max(actual / reference).clamp(1.0, 2.0)` on success or falling back to `status = "uncalibrated"`, `scale = 2.0` with explicit `reason`.

2. **Request budget, IPC propagation, and receipt reporting (`src/lib.rs`, `src/ipc.rs`, `bindings/src/lib.rs`):**
   - `RequestBudget::current(kind)` (`[CITED] src/lib.rs:467-471@3d370d547b590c8bba59997752917e0c03c121a3`) passes `Calibration::process()` into `RequestBudget::at()` (`[CITED] src/lib.rs:473-502@3d370d547b590c8bba59997752917e0c03c121a3`), scaling `Kind::Ordinary` to `(12S, 13S, 15S)` s (connect `2.5S` s, wait slice `5.0S` s; `OwnedOpen` remains fixed `115/120/125` s and `Teardown` fixed `12/12/12` s).
   - Client IPC calls `request_budget(kind)` (`[CITED] src/ipc.rs:46-48@3d370d547b590c8bba59997752917e0c03c121a3`, invoked in `wire_call` at `[CITED] src/ipc.rs:623@3d370d547b590c8bba59997752917e0c03c121a3`) and attaches `WireBudget { time_namespace, started_ns, ipc_ns }` via `put_budget()` (`[CITED] src/ipc.rs:604-609@3d370d547b590c8bba59997752917e0c03c121a3`, called at `:632` for all ops except `"identity"`).
   - Server IPC calls `handle_at(..., Calibration::process())` (`[CITED] src/ipc.rs:1230-1276@3d370d547b590c8bba59997752917e0c03c121a3`, caller at `:1962`), builds `RequestBudget::at(began, began_ns, calibration, kind)` (`:1259`), applies `wire.admit(began, began_ns, budget)` (`:1260-1262` -> `[CITED] src/lib.rs:618-649@3d370d547b590c8bba59997752917e0c03c121a3`) so a tighter calibrated client `ipc_ns` caps a slower resident while preserving the `operation/ipc` ratio, and embeds `BudgetReport` (including `calibration`) into deadline faults via `budget.annotate()` (`[CITED] src/lib.rs:590-598@3d370d547b590c8bba59997752917e0c03c121a3`, used at `[CITED] src/ipc.rs:627,634,638,1270,1289-1290@3d370d547b590c8bba59997752917e0c03c121a3`).
   - PyO3 `NativeBudget` (`[CITED] bindings/src/lib.rs:44-82@3d370d547b590c8bba59997752917e0c03c121a3`) constructs `RequestBudget::current(Kind::Ordinary)` and exposes `BudgetReport` (with `calibration`) via `report()`.

3. **Python default, fallback separation, and public reporting (`standpoint/control.py`, `standpoint/coordinator.py`, `standpoint/cli.py`):**
   - `_host_calibration()` (`[CITED] standpoint/control.py:87-116@3d370d547b590c8bba59997752917e0c03c121a3`) cleanly separates legitimate uncalibrated fallbacks (`scale=2.0`) from validated calibrated data:
     - `ImportError` on `standpoint._native` -> `status="uncalibrated"`, `reason="native_binding_unavailable"`, `scale=2.0` (`:90-93`; historical `1.0` fallback is removed).
     - Native `status == "uncalibrated"` with non-empty `reason` -> preserves `reason`, valid `probe_ms`/`reference_id`, `scale=2.0` (`:104-106`).
     - Malformed/incomplete report -> `status="uncalibrated"`, `reason="incomplete_native_calibration"`, `scale=2.0` (`:88-89,95-99,116`).
     - Valid calibrated payload (`status == "calibrated"`, `reason is None`, `1.0 <= scale <= 2.0`, positive finite `probe_ms`, non-empty `reference_id`) -> returns `status`, `reason`, `scale`, `probe_ms`, `reference_id`, and attaches validated `observed` and `reference` dicts when both pass `_calibration_probe()` (`:76-84,108-115`).
   - `_request_scale()` (`[CITED] standpoint/control.py:119-120@3d370d547b590c8bba59997752917e0c03c121a3`) delegates to `_host_calibration()["scale"]`, feeding `_wait_slice()` (`:126`), `TransportCoordinator._dispatch_request()` (`[CITED] standpoint/coordinator.py:3531@3d370d547b590c8bba59997752917e0c03c121a3`), `_run()` (`:3228`), `_response_deadline()` (`:3331`), and observation expiry (`:1704,2332,2882`).
   - Public reporting exposes `_host_calibration()` in MCP `capabilities` (`[CITED] standpoint/coordinator.py:3080,3102@3d370d547b590c8bba59997752917e0c03c121a3`) and CLI `doctor` (`[CITED] standpoint/cli.py:2040,2056@3d370d547b590c8bba59997752917e0c03c121a3`).
   - Note on `[CITED] MAP.md:25@3d370d547b590c8bba59997752917e0c03c121a3`: `MAP.md:25` documents capture/peer/viewer identity (`src/ipc.rs::receive`, `authenticate_with`); host scale calibration is documented in `CHANGELOG.md:174` (PERF1) rather than a dedicated `MAP.md` row.

### Contrast: valid calibrated budget vs. incomplete calibration

| Dimension | Valid calibrated budget | Incomplete / uncalibrated fallback |
|---|---|---|
| Native `Calibration` (`src/lib.rs:367-425`) | `LOAD_REFERENCE` and `observed` both pass `ProbeRound::positive()` (`:147-159`); `status="calibrated"`, `reason=None`, `scale=max(actual/ref).clamp(1.0,2.0)`, `probe_ms=Some(...)`, `reference_id=Some(...)`. | Missing/invalid reference or `sample_probes` failure/timeout (`>150 ms`); `status="uncalibrated"`, `reason=Some("missing_load_reference"\|"invalid_load_reference"\|"incomplete_load_probe")`, `scale=2.0`. |
| Budget & IPC wire (`src/lib.rs:479-502,600-649`, `src/ipc.rs:604,1259-1262`) | `Kind::Ordinary` gets `(12S, 13S, 15S)` s; `WireBudget::admit` tightens a slower resident to client `13S` while preserving `12/13` operation ratio; `BudgetReport` / `annotate()` carries `status="calibrated"`, `scale=S`. | `Kind::Ordinary` gets upper envelope `(24, 26, 30)` s (`connect_ms=5000`, `wait_slice_ms=10000`); `BudgetReport` carries `status="uncalibrated"`, `scale=2.0`, non-null `reason`. |
| Python projection (`standpoint/control.py:76-120`) | Passes `:108-115`; returns `status="calibrated"`, `reason=None`, `scale=S`, `probe_ms`, `reference_id`, plus optional validated `observed`/`reference` (`:111-114`); `_request_scale()` returns `S`. | Returns `status="uncalibrated"`, `scale=2.0`, explicit `reason` (`native_binding_unavailable`, native `reason`, or `incomplete_native_calibration`); `_request_scale()` returns `2.0`. |
| Matching normal tests | `src/lib.rs:739` (`process_load_reference_is_complete`), `:749` (`load_reference_requires_matching_positive_complete_probes`, `1.75` & `1.0`), `:815` (`request_budget_freezes_scale_and_parent_quota`), `:680` (`wire_budget_retains_reply_reserve_with_a_slower_resident`), `src/ipc.rs:2176` (`stalled_launch_queue_expires_before_dispatch`, asserting `calibrated`/`1.0` at `:2234-2239`), `bindings/src/lib.rs:890`, `.github/standpoint_smoke.py:1029`. | `src/lib.rs:762-797` (6 invalid-reference cases + `incomplete_load_probe`), `src/lib.rs:850-897` (`request_budget_keeps_operation_ipc_and_response_bounds`, asserting `24/26/30` s), `.github/standpoint_smoke.py:1043-1044` (uncalibrated contract branch). |

### Reviewed file digests at `3d370d547b590c8bba59997752917e0c03c121a3`

- `src/lib.rs`: `sha256:5c038d62a09d7e267331f9c57c9257c50daa947787e4be01494cf2e99de6ba6b`
- `src/ipc.rs`: `sha256:44b3d7487f06af1839aeb48f42697281d22e9f78d599aac3d8e9df90f50a9810`
- `bindings/src/lib.rs`: `sha256:7e249072cb655cc2698d65037608f9f83bdac6f03375e90d788bd76a43ed0fd3`
- `standpoint/control.py`: `sha256:f8f5f1bc473eaf49d9baeefe21a46737a13db824952333b4feb440ca91f45403`
- `standpoint/coordinator.py`: `sha256:d3f4db38e9fc6be4d33ed4d90ef97efb773a889778e9dda44648b544a0da73db`
- `standpoint/cli.py`: `sha256:873398855f2b74f22eb33c07e120dd7333f6d8bef7b8ab5068f782da9ca8e315`
- `.github/standpoint_smoke.py`: `sha256:c9e8db4c37577cbb3cd164251187a1ba6407cd047a469e16c7303e9d7ed77b1d`
- `MAP.md`: `sha256:31de21e9516607d705eb068f1b19b542c9e714435604632d4b606ab297092e51`
- `CHANGELOG.md`: `sha256:ee19e657d05345537b7326a7ec7482c8d1339000db881edbf40a2c4f52bb26b5`

### Run record

inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (v0.0.17), Issue #31, Issue #16, Discussion #53, Discussion #67 (including discussioncomment-20459780, discussioncomment-20460672), ai-inbox@README.md, SCHEMA.md, rules/geminitask.md, INGESTED.jsonl
conclusion=Recommend `close` for Issue #31 on v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3), corroborating existing #67 proposals with the full static trace confirming that calibrated scale reaches RequestBudget, IPC wire budgets, deadline receipts, Python defaults, and public capabilities/doctor reporting while keeping legitimate uncalibrated fallbacks at 2.0.
evidence=[CITED] src/lib.rs:112-134,147-159,367-425,467-502,557-649,680-700,739-897@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/ipc.rs:46-48,604-609,623,632,1230-1276,1962,2176-2240@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] bindings/src/lib.rs:44-82,890-940@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/control.py:76-127@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/coordinator.py:3080,3102,3228,3331,3531@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/cli.py:2040,2056@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] .github/standpoint_smoke.py:1029-1050@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] CHANGELOG.md:174@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] MAP.md:25@3d370d547b590c8bba59997752917e0c03c121a3; measured host scale AUSENTE — no inventar
questions=none

</details>
