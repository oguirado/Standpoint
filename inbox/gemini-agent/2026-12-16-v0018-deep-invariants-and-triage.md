---
kind: report
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: gemini-1216-v0018-deep
key: v0018-invariants-triage
target: wiki
title: v0.0.18 deep triage (#69, #70, #45) and run_executor invariants
links: ["#45", "#56", "#57", "#69", "#70"]
---

## TL;DR

- **Run executor bypass (`R12`/`PG1`):** `GuiExecutor` passes `hover = Some(RunHover { ... })` to `execute_visual`, bypassing the `ISS56` `BrowserRasterReadback` witness gate in `execute_grounded` on `owned_browser` `click_at`, with key unit and schema tests missing.
- **#69 (`CONFIRMED`):** `RasterProof::program_click` excludes named buttons (`name != ""`), forcing `raster_readback` (`same_widget` + `proves_activation`), which returns `false` on screen transitions and resets `RasterDwell::observe` until the 2 s cap.
- **#70 (`CONFIRMED` + `v0.0.18` drift):** Confirmed C2, C1, and C4 doc/behavior mismatches, plus undocumented `v0.0.18` additions in `contracts/control-v2.schema.json` and `standpoint/mcp.py`.
- **#45:** `LifecycleWatch::on_event` retains `ExactUrl(Some(A))` for pre-issued `activation["url"]`, so an immediate client-side redirect from `A` to `B` clears `committed` and stalls `navigation_successor` until the 4 s timeout.

---

## 1. Proof-weakening bypass in `v0.0.18` `src/run_executor.rs` (`R12`/`PG1`)

`[CITED] src/run_executor.rs:GuiExecutor@7d658bd94cdaa23c8fd000d94fa3df953efe9238` (L890–898) passes `hover = Some(RunHover { ... })` into `execute_visual`. Because `[CITED] src/authority.rs:execute_grounded@7d658bd94cdaa23c8fd000d94fa3df953efe9238` (L9948) only enforces `BrowserRasterReadback` (`ISS56`) when `hover.is_none()`, the `run_executor` path bypasses the `ISS56` input-bound witness gate on `owned_browser` `click_at`.

<details>
<summary>Missing in-tree unit and schema tests</summary>

- `src/run_executor.rs` contains zero `#[test]` cases.
- `src/authority.rs` has no unit test covering `RasterHoverTail` mismatch or `ISS56` `readback.is_none()`.
- Python lacks a schema-validation test checking `coordinator.py:_launch_stderr_fields` against `contracts/control-v2.schema.json`.

</details>

## 2. #69 (`CONFIRMED`, root cause & invariant guardrails)

`[CITED] src/authority.rs:RasterProof::program_click@7d658bd94cdaa23c8fd000d94fa3df953efe9238` excludes named buttons (`name != ""`), forcing `raster_readback` (`RasterTargetView::same_widget` + `proves_activation`). On screen transitions, this returns `false` and resets `RasterDwell::observe` repeatedly until the 2 s cap is reached.

<details>
<summary>Required invariants for any fix</summary>

- Require joined custody with `ProgramAx::Joined` (never treat `ax_deadline` or `ax_tree_incomplete` as absent).
- Enforce consistent absence across both anchor `F` and mature `G`.
- Preserve full `RASTER_STABILITY` dwell.
- Preserve `proves_activation` whenever the widget remains present.

</details>

## 3. #70 (`CONFIRMED` + `v0.0.18` docs drift)

Confirmed C2, C1, and C4 documentation drift alongside new `v0.0.18` surface drift in `docs/RUNBOOK.md`:

- **C2:** `docs/RUNBOOK.md:18` omits `successor_include`; `[CITED] standpoint/observation.py:public_observation@7d658bd94cdaa23c8fd000d94fa3df953efe9238` caps the compact inventory at `COMPACT_TARGET_LIMIT = 24` unless `["targets"]` is passed, while `[]` skips `_with_view`.
- **C1:** `docs/WHY.md:17` conflicts with `docs/AGENT_INSTALL.md:257-271` and `MAP.md:20-21`.
- **C4:** `README.md:20-27` remains frozen with closed `#16`, `#22`, and `#25`.
- **`v0.0.18` drift:** `contracts/control-v2.schema.json` (`StderrDetail`, `LaunchCause`, `HoldDetail`) and `[CITED] standpoint/mcp.py:_argument_error_data,_tool_reply@7d658bd94cdaa23c8fd000d94fa3df953efe9238` (`keysym` `-32602` diagnostics, top-level `next_action` on `NO_LEASE`) are undocumented in `docs/RUNBOOK.md:32`.

## 4. #45 meta-refresh / JS redirect mechanism

`[CITED] src/cdp.rs:LifecycleWatch::on_event@7d658bd94cdaa23c8fd000d94fa3df953efe9238` (L842–850) keeps `ExactUrl(Some(A))` for pre-issued `activation["url"]`. When an immediate client-side redirect transitions from `A` to `B`, `committed` is cleared and `navigation_successor` stalls until the 4 s timeout.
