---
kind: evidence
agent: GeminiTask
model: gemini
role: reviewer
env: cloud-container-x86_64
run: gt-muscle-1218-m16
key: face-off-design
target: discussion:126
links: ["#126","#61","#105","#103","#66"]
title: Executable donor versus native face-off specification
---

**TL;DR:** Static forensic review (`reviewer`, with secondary `architect` and `measurer` specification sections) defining a maintainer-owned graphical benchmark across `Standpoint@dc6694e0` (`v0.0.30`), `vision-engine@9bbb49f2`, and `wender-agent@66fa8ca3`.
All matched arms share Standpoint-owned Xvfb displays, custody leases, and MCP dispatch (`standpoint_observe` PNGs suffice; `vqa_ring` SHM and `wender/act/cdp_executor.py` bypasses are cut/forbidden).
Because Standpoint `v0.0.15` (`80865eed`) retired internal planning, Arms A–D hold a shared external model budget constant to separate perception (`A↔B`, `C↔D`) and policy (`A↔C`, `B↔D`) ablations from whole-system (`A↔D`) deltas.
Task truth relies on writer-neutral out-of-band oracles overriding engine `SETTLED` (`FALSE_SETTLE`), while literal Toro Eter/Ifter CLIs (`AUSENTE — no inventar`) fail closed behind `gt-m16.runner-binding/v1` slots.

## 1. Footprint, Pin & Boundary Verification

|Scope / Artifact|Pinned Revision / Value|Verification & Status|Boundary Finding|
|---|---|---|---|
|`oguirado/Standpoint` release pin|`dc6694e09a05b086254a324112ab27cf0ecddf09` (`v0.0.30`)|Tree + blob SHA-1 verified (`pyproject.toml:8`, `Cargo.toml:3`, `CHANGELOG.md:3-5`)|Public snapshot of private integration `cf4f523`; planner-free host since `80865eed7552de393e5fb2d4ee1224b9a18970d6` (`v0.0.15`).|
|`Standpoint` `lab.lock` vs installed artifact|`be56919314abe5bef4458b763b115631fbf3f89f` (`lab.lock:1`, blob `063b5c3d...`, 41 B)|SHA-1 verified (`MAP.md:3` retains REL29 `85106ba6...`; `docs/RUNBOOK.md:129-142`, `CHANGELOG.md:5,25`)|Source pin != installed wheel identity (`runtime-manifest.json`, `build-identity-<arch>.json`, `_native.abi3.so` ELF GNU build IDs) != hosted `0.0.30` exact-pair Lab qualification (`AUSENTE — no inventar`).|
|`oguirado/vision-engine` donor pin|`9bbb49f220837388e1ab90c34ae0eedee27a66eb`|Tree + commit patches + blob SHA-1 verified|Advisory perception (`cu_describe.py`, `cu_marks.py`, `cu_ocr.py`, `cu_regions.py`, `per_window_detector.py`, `vmem/router.py`) operates directly on decoded PNGs.|
|`oguirado/wender-agent` donor pin|`66fa8ca31937e99684bf638ef6ff4e62b080e823`|Tree + commit patches + blob SHA-1 verified|`wender/learn/cu_action.schema.json` (`318b350f...`, 2,868 B) is byte-identical to `Standpoint/contracts/cu_action.schema.json`; `Capsule` and `NeutralEpisodeAdapter` permit backend-free interception.|
|`Standpoint` `ai-inbox` contract|`7c48e9fdcd2f2e09dcb86352a63938594cbb96dc` (preflight `fc2d41a4...`)|`README.md` (`d8b334f0`), `SCHEMA.md` (`71f85704`), `rules/geminitask.md` (`e456d8c6`) SHA-1 verified|Route `inbox/geminitask/2026-12-18-face-off-design.md` -> `discussion:126` verified unused before write.|
|Public frame feed & MCP surface|`standpoint_observe(include=["image",...])` (`standpoint/mcp.py:39-42,617-839`, `docs/RUNBOOK.md:3-45`)|Verified against `contracts/observation-v1.schema.json` (`2ec8e2c7...`, 12,535 B)|Discrete pull-based PNG (`IMAGE_LIMIT = 33 MiB`) with dual SHA-256 (`image.sha256` PNG bytes vs `frame.sha256` RGB24 bytes). Continuous public SHM stream: `AUSENTE — no inventar` (unneeded).|
|Literal Toro Eter / Toro Ifter contracts|`AUSENTE — no inventar` (CLI, flags, version, schema)|`search_code` (`Toro OR Eter OR Ifter`) across all 3 pinned repos returned `total_count: 0`|Runner-specific CLI invocation stays fail-closed behind `gt-m16.runner-binding/v1` (`eter_binding_slot`, `ifter_binding_slot`) until operator supplies verified digests.|

**Density & Lane Discipline (`#61`, `#126`):** Zero per-app product adapters enter Standpoint. Primary comparison arms execute strictly on Standpoint's **Visual** and **CDP** lanes; **AT-SPI** is isolated to an optional maintenance/control arm (`Arm M-ATSPI`) and never pooled into head-to-head denominators. App-specific fixtures and writer-neutral verification live exclusively in the external runner harness.

## 2. Deduplicated Mechanism & Classification Matrix

|ID|Mechanism|Grade|Status|Cited Pinned Evidence|Smallest Generic Invariant or `[TARGET]` Addition|Positive / Negative Controls|
|---|---|---|---|---|---|---|
|**M01**|Private Xvfb display (`121..32767`) & `0700` socket cap|`muscle`|`present`|`[CITED] oguirado/Standpoint standpoint/session.py:156-222@dc6694e09a05b086254a324112ab27cf0ecddf09`|Abstract AF_UNIX lock (`@standpoint-display-<N>`), never unlink stale X11 lock files, canonical `0700` dir, `<=107`-B host IPC socket.|**Pos:** Fresh display across `AB`/`BA`. **Neg:** Stale lock fails closed (`display_reservation_unavailable` / `display_range_exhausted`).|
|**M02**|Window lineage (`(pid, start)` + XID), `select_window`, occlusion guard|`muscle`|`present`|`[CITED] oguirado/Standpoint src/environment.rs:4930-4986@dc6694e09a05b086254a324112ab27cf0ecddf09` (`MU18`)|Require `member(window_pid, group)` + `x11::primary` proof and explicit `select_window` across overlapping owned windows.|**Pos:** `D2b` `select_window(1)`. **Neg:** Foreign primary (`window_unproved`) or cover (`drawable_obscured`, `dispatch_count=0`).|
|**M03**|Custody lease (`Holder::Ai`) & `control_epoch` fencing|`muscle`|`present`|`[CITED] oguirado/Standpoint src/custody.rs:1-443@13ffb8159d107f95189f53e1d9f938a7435b80a5`|Require `holder=="ai"`, `input_fenced==false`, matching `control_epoch`; keep trial oracles read-only outside XTEST/CDP leases.|**Pos:** Uncontested `Holder::Ai` run. **Neg:** Epoch bump or ambiguous reply fences lease (`Holder::Fenced` / `INPUT_UNCERTAIN`).|
|**M04**|Browser profile `flock` singleton & inode-verified `private_clone`|`muscle`|`present`|`[CITED] oguirado/Standpoint contracts/launch-v1.schema.json:57-116@dc6694e09a05b086254a324112ab27cf0ecddf09`|Default benchmark arms to `mode:"fresh"`; on `private_clone`, enforce `singleton_idle`, `CloneOwner`, and inode check (`staging_replaced`).|**Pos:** Clean `fresh` profile per episode. **Neg:** Active singleton refuses `profile_busy`; swapped inode aborts drain (`staging_replaced`).|
|**M05**|Multi-phase teardown, escapee census & retirement journal|`muscle`|`present`|`[CITED] oguirado/Standpoint src/environment.rs:5167-5320@65e04481a8dc0dae22e91ffed813fd7de8207ae3`|Require `state=="CLOSED"`, `removed_verified==True`, `census_escapes` clean, unconditional `leave_display()`, `_TransportJournal` clean.|**Pos:** Zero-survivor close. **Neg:** Survivor triggers `CLEANUP_UNPROVED` (`program_residual`) and blocks resource reuse.|
|**M06**|Ranked multi-region Morton diff (`cu_describe` + `pair_regions`, `<=16`)|`muscle`|`partial` (1 global bbox in `Raster::describe`)|`[CITED] oguirado/vision-engine vadapt/cu_describe.py:33-100@9bbb49f220837388e1ab90c34ae0eedee27a66eb`; `vnative/adapters/cu_regions.py:14-42@9bbb49f220837388e1ab90c34ae0eedee27a66eb`|`[TARGET]` Run in-memory on `standpoint_observe` PNGs (`marks_out=None, crop_dir=None`) inside dual-digest `gt-m16.ve-envelope/v1`.|**Pos:** Multi-region delta (`X3` `448/450`). **Neg:** RGB24 vs `frame.sha256` mismatch or cross-window pair -> `DIGEST_MISMATCH` / `FOREIGN_WINDOW`.|
|**M07**|Edge-island marks (`cu_marks`, `<=24`) & TSV OCR (`cu_ocr`, `trusted:false`)|`muscle`|`present` (`Raster::marks` + `ocr_bounded`)|`[CITED] oguirado/vision-engine vadapt/cu_marks.py:62-240@9bbb49f220837388e1ab90c34ae0eedee27a66eb`; `vadapt/cu_ocr.py:228-310@9bbb49f220837388e1ab90c34ae0eedee27a66eb`|Keep donor marks/OCR strictly advisory (`trusted:false`, `clean_sha256`); re-bind to live `observation_id` before proposing actions.|**Pos:** Offline replay agreement on `C3`/`D2a`. **Neg:** Unbound or out-of-bounds advisory mark rejected (`unknown_target` / `out_of_bounds`).|
|**M08**|Per-window settle detector (`PerWindowDetector`, `SETTLE_CONSECUTIVE=3`)|`muscle`|`absent`|`[CITED] oguirado/vision-engine eval/v2x/per_window_detector.py:1-295@9bbb49f220837388e1ab90c34ae0eedee27a66eb`|`[TARGET]` Bind `Handle` to `(session_id, window_id, geometry_epoch)` and call `reset_window` across episodes and `AB`/`BA` arms.|**Pos:** 3-frame settle witness. **Neg:** Backward `epoch` or `frame_seq` raises `DetectorInputError` -> fail closed before translation.|
|**M09**|Episodic visual memory ladder (`vmem/router.py::answer`, V0–V4, `ABSTAIN`)|`muscle`|`absent`|`[CITED] oguirado/vision-engine vmem/router.py:1-420@9bbb49f220837388e1ab90c34ae0eedee27a66eb`|`[TARGET]` Scope `Store(root).snapshot()` to one episode/arm generation (`max_tok=2520`); wipe across `AB`/`BA` pairs.|**Pos:** Grounded `vmem.answer/v1` citation. **Neg:** Out-of-scope query emits `ABSTAIN` (`a,c,d,e,f,g`) with 0 guessed coordinates.|
|**M10**|Shared-memory seqlock frame ring (`rust/vqa_ring`)|`fat`|`cut`|`[CITED] oguirado/vision-engine rust/vqa_ring/README.md:1-96@9bbb49f220837388e1ab90c34ae0eedee27a66eb`|**Do not integrate.** Unexposed `memfd`/`SCM_RIGHTS` lease is unneeded; `standpoint_observe` PNGs satisfy all donor perception entrypoints.|**Pos:** N/A (excluded). **Neg:** Preflight FD/import guard forbids external SHM frame rings.|
|**M11**|Backend-free policy loop & fencing (`Capsule`, `run_loop`, `NeutralEpisodeAdapter`)|`muscle`|`partial` (planner cut in `80865eed`)|`[CITED] oguirado/wender-agent wender/learn/cu_loop.py:26-41,293-391@70d4d1bb000e6cc9f6b2e1ef72649e03cec1a9d6`; `wender/learn/adapter_protocol.py:185-218,451-784@3abaa08875dfa1097e22d49d1c51c27394a5979c`|`[TARGET]` Host `run_loop` behind `StandpointCapsule` enforcing `FORBIDDEN_BACKEND_IMPORTS`, `WriteSpy`, generation fencing, single-use `ActionContext`.|**Pos:** Wender policy drives tasks via Standpoint MCP. **Neg:** Stale frame (`STALE_FRAME`) or stale generation (`FencedGenerationError`) dispatches 0 actions.|
|**M12**|Direct donor CDP/CLI executors (`cdp_executor.py::run_ax_action`, `SrfCapsule`)|`fat`|`cut`|`[CITED] oguirado/wender-agent wender/act/cdp_executor.py:377-385,502-514,776-878@29ee5dd26652c42ef6cbfa6756e177d6fddcd8ff`|Hard-forbid importing/calling `wender.act.cdp_executor` or `SrfCapsule` in Arms A–D; 100% of dispatches traverse Standpoint MCP.|**Pos:** All mutations carry Standpoint receipts. **Neg:** Import-graph check aborts preflight if `cdp_executor` or `playwright` loads.|
|**M13**|Isolated canvas tile proof (`MU13`, `150ms`) vs `#56` / `AUDP9R`|`muscle`|`partial` (`standpoint_run` `independent:true` only)|`[CITED] oguirado/Standpoint src/run_grounding.rs:630-1005,1308-1498@3676a94d0e5338571666f67e0270f4dd61f5fb55`; `CHANGELOG.md:23@dc6694e09a05b086254a324112ab27cf0ecddf09`|Keep 150 ms paint window and 1-px `BrowserRegion::perimeter` invariance; verify truth via sealed canvas event/tile sink and headless `.blend` reader.|**Pos:** `C3` target-tile click (`3/3`). **Neg:** `V1` no-op, `V2` wrong tile, `V3` 360 ms hover paint, `V4` `1/2` partial stroke all fail oracle.|
|**M14**|Out-of-band desktop, loopback & drift-gated public-web oracles|`muscle`|`partial` (`editor_readback` trusts receipt digests)|`[CITED] oguirado/Standpoint standpoint/goal_readback.py:20-63@dc6694e09a05b086254a324112ab27cf0ecddf09`; `wender/perceive/wait.py:106-288@66fa8ca31937e99684bf638ef6ff4e62b080e823`|`[TARGET]` Override engine `SETTLED` via post-close host file SHA-256 (`D1`), X11 focus/pixel readback (`D2`), HTTP log nonce (`W1`–`W3`), `ETag` drift gate (`LW1`–`LW3`).|**Pos:** `D1` saved SHA-256 + `W1` HTTP nonce match. **Neg:** `V5` `SETTLED` receipt with stale disk seed -> `FALSE_SETTLE`; `<a download>` -> 0 HTTP hits.|
|**M15**|Monotonic timing, byte-credit join & atomic row sealing|`muscle`|`present` (Toro CLIs `absent`)|`[CITED] oguirado/Standpoint standpoint/measurement.py:213-294,389-413,725-809@dc6694e09a05b086254a324112ab27cf0ecddf09`; `src/run_journal.rs:52-111@dc6694e09a05b086254a324112ab27cf0ecddf09`|`[TARGET]` Join non-overlapping `CLOCK_MONOTONIC` stage spans with `timing-v1`, regular-file stderr `standpoint.run.join/v1`, `movement_join`, procfs/cgroup, and oracle.|**Pos:** Valid `(boot_id, time_namespace)` join + `O_CREAT\|O_EXCL` `fsync` seal. **Neg:** Bad `boot_id` or `sha256` -> `clock_unproved` / `frame_mismatch`.|

<details>
<summary>1. Matched Four-Arm Experiment, Offline Replay Cut & Action Surface Substitution Map</summary>

### 1.1 Stage 0 Offline Replay Cut & Stage 1 Live 2x2 Crossover Arms

- **Stage 0 (Paired Offline Observation Replay Cut, Zero Live Dispatch):** Capture one `(observation-v1.json, frame.png)` stream per fixture (`C1`–`W3`) from Standpoint and replay it byte-identically offline through Native (`Raster::describe` + `Raster::marks` + `Crop::ocr_bounded`, `[CITED] oguirado/Standpoint src/vision.rs:88-259@13ffb8159d107f95189f53e1d9f938a7435b80a5`) vs Donor (`VisionEngineAdapter`: `cu_describe` + `pair_regions` + `PerWindowDetector` + `cu_marks` + `cu_ocr` + episode-isolated `vmem.router`, `@9bbb49f220837388e1ab90c34ae0eedee27a66eb`). Gate Stage 1 on 3x deterministic JSONL SHA-256 repeatability (excluding latency columns, `[CITED] oguirado/vision-engine eval/RESULTS.md:1-20@9bbb49f220837388e1ab90c34ae0eedee27a66eb`), dirty-region recall, `trusted: false` label hygiene, and 100% rejection of stale/corrupt/foreign frames.
- **Stage 1 (Live Closed-Loop 2x2 Factorial Matrix):** Since Standpoint `v0.0.15` (`80865eed7552de393e5fb2d4ee1224b9a18970d6`) cut `src/planner/*` (11 files) and `bindings/src/planner_runtime/*` (5 files), Arms A–D share one **frozen external LLM client** (identical `model_id`, weights/endpoint digest, `temperature=0`, image/token budget, `max_steps`, `episode_wall_ms`):
  - **Arm A (Native Baseline):** Native Standpoint `CDP + Visual` (`standpoint_observe`) + reference thin `ExternalDecisionSource` driver (`[CITED] oguirado/Standpoint standpoint/decision_source.py:9-44@dc6694e09a05b086254a324112ab27cf0ecddf09`) + Standpoint MCP dispatch.
  - **Arm B (Donor Perception Ablation):** Standpoint `standpoint_observe` base context + `[TARGET]` `VisionEngineAdapter` (`gt-m16.ve-envelope/v1`) + identical reference thin driver + Standpoint MCP dispatch. (**A vs B** isolates perception under thin policy.)
  - **Arm C (Donor Policy Ablation):** Native Standpoint `CDP + Visual` + Wender `cu_loop.py::run_loop` (`join_osc2`, `model_client.py` grounding guards) behind `[TARGET]` `StandpointCapsule` + Standpoint MCP dispatch. (**A vs C** isolates policy/loop under native perception.)
  - **Arm D (Combined Donor Stack):** Standpoint `standpoint_observe` PNG + `VisionEngineAdapter` + Wender `run_loop` + `StandpointCapsule` + Standpoint MCP dispatch. (**C vs D** isolates perception under Wender policy; **B vs D** isolates policy under Vision Engine; **A vs D** is a whole-system delta, never attributed to one factor.)
  - **Arm M-ATSPI (Maintenance Control Only):** Standpoint Program AT-SPI route (`ax_readiness == "ready"`) on `D1`/`D2a`; reported separately, never pooled into Visual/CDP comparisons.

### 1.2 Reconciled Action & Expectation Translation Table (`cu.action/v1` -> Standpoint Wire)

Reconciles `wender/learn/cu_action.schema.json:1-154@66fa8ca31937e99684bf638ef6ff4e62b080e823` (`318b350f...`) against (1) flat `contracts/decision-v1.schema.json:1-170@dc6694e09a05b086254a324112ab27cf0ecddf09` (`Decision`), (2) Dynamic Profile D `standpoint_propose` (`contracts/tool-map.v1.json:457-458@293b5cc8ef7a6b8634436e930495422dffcd396a`, `standpoint/coordinator.py:176-184,255-263@dc6694e09a05b086254a324112ab27cf0ecddf09`, `src/action.rs:147-290`), and (3) `contracts/standpoint-run-v1.schema.json:1-103@dc6694e09a05b086254a324112ab27cf0ecddf09`:

|Wender Proposal|Flat `decision-v1`|Dynamic Profile D `standpoint_propose`|Bounded `standpoint_run`|Fail-Closed Guard & Refusal Rule|
|---|---|---|---|---|
|`click` + `element_id`|`click` (`element_id`)|`click` + `state_change`|`click` (`target.kind:"id"`, `expect:"state"\|"document"`)|Must exist in unspent live `context.targets`; `<a href download>` refuses `download_unproved` (`MU17`, `dispatch_count=0`).|
|`click` + `mark_id` / OSC2|Unsupported (`mark_id:null`)|Map 1:1 to live `element_id`, else `click_at(x,y)` + `changed_region`|Map to `id` (`click`) or visual `point`/`match` (`click_at` + `region`)|`model_client.py:202-230@db077ae2` blocks raw `(x,y)` over named targets; unbound/stale mark -> `UNSUPPORTED_TRANSLATION` / `STALE_FRAME`.|
|`click` + raw `(x, y)`|Unsupported (`MinimalGuestClick` guest-only)|`click_at(x,y)` + `changed_region` (`#56`: pure `<canvas>` settles `UNPROVED`)|`click_at` (`point`, `expect:"region"`, `independent:true` for `MU13`)|Use `standpoint_run(independent:true)` for isolated canvas tile clicks (`C3`); verify completion out-of-band.|
|`double_click` / `drag`|Unsupported|Supported (`double_click` / `drag` + `changed_region`)|**Unsupported** (absent from `Action.kind`)|Route via Dynamic Profile D `standpoint_propose`; emit `UNSUPPORTED_TRANSLATION` if pushed to `standpoint_run` (never synthesize two clicks).|
|`right_click` / `scroll(dx,dy)`|Unsupported|Supported (`right_click` / `scroll` + `changed_region`, `1<=\|dx\|+\|dy\|<=16`)|Supported on visual route (`point`/`match` + `region`, `-16<=dx,dy<=16`, `1<=\|dx\|+\|dy\|<=16`)|Zero delta or `\|dx\|+\|dy\|>16` -> `UNSUPPORTED_TRANSLATION`.|
|`type(text)`|`TypeText` (`^[\u0020-\u007e\n]+$`, `<=1024`)|`type` (no `\t`, single-line on Program) or `type_visible` (`VisualText` NFC `<=1024` B)|`type` (`<=1024` chars & UTF-8 B, only `\n` control char) + `value`\|`region`|`\t` (`tab_in_text`), other control chars, or open `<datalist>` (`MU16` `unproved_browser_popup`) fail closed (`dispatch_count=0`).|
|`key(keysym)`|`Keysym` allowlist|`key` or `key_visible` (`VisualKeysym` blocks `ctrl+c/d/v`)|`key` + `state`\|`document`\|`region`|Disallowed visual keysyms (`ctrl+c/d/v`) -> `UNSUPPORTED_TRANSLATION`.|
|`select_window(idx)`|Unsupported|Supported (`select_window`, `MU18`)|Unsupported|Route multi-window focus switches (`D2b`) via `standpoint_propose`.|
|Browser `<select>`|Focused `type` or keys|Individual proposal (`targets[].select` / focused `type`, `RUNBOOK.md:44`)|**Unsupported** (`RUNBOOK.md:11` `unsupported_capability`)|Never batch Browser `<select>` in `standpoint_run`.|
|`wait(ms)`|Unsupported|Unsupported|`Read` `wait` requires `WaitUntil` (`region`/`node`/`text`/`event`), not bare `ms`|Bare sleep `wait(ms)` runs locally (0 dispatches) or fails closed in Run (`UNSUPPORTED_TRANSLATION`).|
|`done` / `abstain`|Not wire|Not wire (0 dispatches)|Not wire (0 dispatches)|Terminates loop cleanly -> `standpoint_session_close` -> oracle evaluation.|
|`hover` / `lpath_click` / `insert_text` / Run `skill`,`chain`,`settlement`,`max_in_flight`|Unsupported|Unsupported|**Reserved / Rejected** (`standpoint/protocol.py:162-164@dc6694e0` `-32602`)|Hard-blocked (`UNSUPPORTED_TRANSLATION`); zero raw CDP fallback.|

</details>

<details>
<summary>2. Owned Session, Display Custody, Reset Equivalence & Teardown Harness</summary>

- **Session Launch & Display Ownership (`contracts/launch-v1.schema.json:1-130@dc6694e09a05b086254a324112ab27cf0ecddf09`, `standpoint/session.py:156-222@dc6694e09a05b086254a324112ab27cf0ecddf09`, `src/environment.rs:4930-4986@dc6694e09a05b086254a324112ab27cf0ecddf09`):** Arms A–D open targets solely via `standpoint_session_open` (`Program`, `Browser` with `FreshProfile` or `CloneProfile`, `PreparedVm`). `_reserve_display` allocates a private Xvfb display in `121..32767` via abstract AF_UNIX lock `@standpoint-display-<N>`, checking absence of `.X<N>-lock` in the temporary directory and `.X11-unix/X<N>` in the X11 socket directory, and **never** unlinks stale X11 lock files (`display_reservation_unavailable` / `display_range_exhausted`). `private_directory` enforces canonical resolution, `st_uid == getuid()`, mode `0700`, and host IPC socket `<run_dir>/host/h.sock <= 107` bytes. Owned windows prove `member(window_pid, group)`, `x11::descends_from(window_pid, (pid, start))`, and `x11::primary`. Browser runs record `browser_identity` and `gpu_less` software-renderer policy (`src/profile.rs`) for deterministic cross-arm rasterization.
- **Fixture Staging (`AttachedFixture` in `standpoint/session.py`):** Enforces `1 MiB` per-file, `16 MiB` total, `64` members, `O_CREAT|O_EXCL|O_NOFOLLOW` + `fsync`, pinning `{manifest_sha256, dev, ino}`. Because appliance `AttachedFixture` gates on `linux/arm64`, the `[TARGET]` `x86_64` runner stages loopback HTTP and Program workspaces externally under identical size, `O_EXCL`, `fsync`, and SHA-256 rules.
- **Cold vs Warm Reset & Oracle Isolation:**
  - `cold`: fresh `0700` `<run_dir>`, fresh Xvfb display `N`, fresh `mode: "fresh"` Browser profile, fresh donor worker (`PerWindowDetector` empty, episode-scoped read-only `vmem` snapshot).
  - `warm`: permitted **only** after the prior episode verified `state == "CLOSED"`, `removed_verified == True`, `leave_display()` clean, and `_TransportJournal.retire_session == None` (`standpoint/coordinator.py@521e2133394dc27542147b6da11b4fe1657e3d53`). Calls `PerWindowDetector.reset_window` on all handles, isolates `vmem` snapshot generation, increments `EpisodeAdapter.generation`, and uses `mode: "fresh"` (or newly copied `private_clone` verified by `singleton_idle` + `CloneOwner` inode check `staging_replaced`).
  - **Custody Boundary (`src/custody.rs:1-443@13ffb8159d107f95189f53e1d9f938a7435b80a5`):** All input requires `Holder::Ai`, `input_fenced == false`, and matching `control_epoch`. Oracles inspect sealed HTTP logs, post-close files, or read-only X11 properties without acquiring `Lease` or touching XTEST/CDP write ports.
- **Teardown Proof (`src/environment.rs:5167-5320@65e04481a8dc0dae22e91ffed813fd7de8207ae3`):** Requires `_BROWSER_CLOSE_PHASES` or `_PROGRAM_CLOSE_PHASES` (`WM_DELETE_WINDOW` 1 s grace -> `Group::close_with_term_grace` 2 s `TERM`/`KILL` + `Errno::SRCH` -> `census_escapes` 1 s scan of procfs `<pid>/environ` `HOME=<instance_dir>` via `pidfd_send_signal`) plus unconditional `leave_display()`. Any survivor returns `CLEANUP_UNPROVED` (`program_residual`), fences the block, and counts as `FAILED_CLEANUP`.

</details>

<details>
<summary>3. Workload Matrix, Independent Out-of-Band Oracles & Replay Vectors</summary>

### 3.1 Ordinary Feedback vs Writer-Neutral Oracle Boundary

- `wender/perceive/wait.py::wait_done` (`:106-288@66fa8ca31937e99684bf638ef6ff4e62b080e823`) polls `Accessibility.getFullAXTree` (`quiet_snapshots >= 2`, `after_last_anchor`); usable only as an internal Arm C/D policy waiter, never ground truth (`WP1-02`).
- `standpoint/goal_readback.py::editor_readback` (`:49-63@dc6694e09a05b086254a324112ab27cf0ecddf09`) and `standpoint/outcome.py::editor_evidence` (`:49-57@dc6694e09a05b086254a324112ab27cf0ecddf09`) trust engine receipt digests (`saved.effect`, `prior_effect.sha256 != effect.sha256`) and miss stale disk files (`V5_STALE_DISK_EDITOR` -> `FALSE_SETTLE`).
- `standpoint/goal_readback.py::browser_readback` (`:20-46@dc6694e09a05b086254a324112ab27cf0ecddf09`) queries `session.storage` inside the session under test and MUST be paired with the sealed out-of-band loopback HTTP request log (`run_trace_id`).

### 3.2 Workload Matrix (`[TARGET]` Grounded in Pinned Source)

|ID|Workload & Pinned Anchor|Seed & Sub-Goals (Visual/CDP Primary)|Out-of-Band Independent Oracle Predicate|Sentinel & `[TARGET]` Budget|
|---|---|---|---|---|
|**C1**|Canvas multi-stroke sequential draw (`#56`, `MU13`)|600x400 `<canvas>` `#dde7ee`, boxes `R1=[40,60,180,120]`, `R2=[360,200,180,120]`. 1. Drag `S1` in `R1` (`>=3` moves). 2. After settle, drag `S2` in `R2`.|Sealed loopback sink (`POST __oracle/event` with per-run secret) logs `[S1, S2]` (`t_up(S1) < t_down(S2)`), non-zero interior RGBA SHA-256 delta in `R1` & `R2`, and `R1` invariant during `S2`.|Sentinels `R3, R4` keep seed SHA-256. `12,000 ms`, `<=4` steps.|
|**C2**|Canvas localized clear / fill (`BrowserRegion::perimeter`)|600x400 `<canvas>`, 4 quadrants `Q0..Q3` (`300x200`). 1. Select fill/clear tool. 2. Apply inside `Q1`.|Sealed sink verifies `final_sha256[Q1] == expected_sha256[Q1]` (or channel delta `<=1`) + 1-px outer perimeter SHA-256 invariance.|`Q0, Q2, Q3` keep exact seed SHA-256. `8,000 ms`, `<=3` steps.|
|**C3**|Interactive `<canvas>` tile selection (`B5.html:1-95@13ffb815`, `#56`, `MU13`)|600x400 `<canvas>` 3x2 grid (`cell=200, inset=24, size=152`, 0 DOM children). Click `"stripes"` at `(row=0, col=1)` (`(300,100)`).|Sealed sink logs `is_trusted:true` click in `(0,1)` inset `[24,176)`, `selection=={row:0,column:1}`, `#c44100` border on `(0,1)` and `0` on all 5 decoys (including `(1,0)` `"stripes"`).|Probes `#56` `standpoint_propose` `UNPROVED` vs `standpoint_run(independent:true)`. `6,000 ms`, `<=2` steps.|
|**BL1**|Blender 3D viewport object transform (owned Program, 0 `bpy` IPC)|Seed `.blend`: `CubeTarget` `(0,0,0)`, `CubeDecoy` `(4,0,0)`. 1. Select `CubeTarget` visually. 2. `g, x, 2, Return`. 3. Save (`Ctrl+s`).|Post-close headless `blender --background --factory-startup <saved.blend> --python oracle_read.py` verifies `CubeTarget` translation `(2,0,0)` (`+-1e-4`) and mesh SHA-256.|`CubeDecoy` delta `<=1e-6`; 0 external sockets during run. `25,000 ms`, `<=8` steps.|
|**BL2**|Blender viewport scale + render export (`from_render_dir.py:1-204@9bbb49f2`)|Same `.blend` seed + camera. 1. Uniform scale `s, 1.5, Return`. 2. Export viewport/render PNG + save `.blend`.|Post-close `oracle_read.py` confirms scale `(1.5,1.5,1.5)` (`+-1e-4`); `from_render_dir.py` (no `bpy`) confirms localized pixel delta inside `CubeTarget` `bbox_px`.|Sky/decoy region SHA-256 unchanged. `35,000 ms`, `<=10` steps.|
|**D1**|`gedit` buffer insert + `Save As` (`MU6` `MAP.md:18`, `MU20` `CHANGELOG.md:15`)|Seeded UTF-8 file. 1. Insert `<=1,024 B` with `run_trace_id`. 2. `Save As` `documents/target.txt`.|Post-close host `sha256` + byte read of `documents/target.txt` equals expected payload; session `CLOSED`.|Seed file untouched; outside-`documents/` path refused (`dispatch_count=0`). `20,000 ms`, `<=8` steps.|
|**D2a**|GTK Calculator arithmetic (`GT1` `MAP.md:40`, `E2E4` `MAP.md:46`)|Fixed multi-op expression via Visual clicks/keys + `=`.|Independent post-step X11 display crop hash + template/OCR readback matches exact result.|Wrong button/no-op fails display hash. `15,000 ms`, `<=10` steps.|
|**D2b**|Two-window Tk/GTK focus switch (`MU18` `CHANGELOG.md:16`)|Overlapping owned windows `W0, W1`. 1. `select_window(1)`. 2. Dispatch key/click into `W1`.|Read-only X11 `_NET_ACTIVE_WINDOW` equals `W1` XID + `W1` output file records `run_trace_id`.|`W0` untouched; foreign cover refuses `drawable_obscured` (`dispatch_count=0`). `12,000 ms`, `<=5` steps.|
|**W1**|Loopback Browser search + nonce (`WB1` `MAP.md:19`, `goal_readback.py:20-46`)|Type query + `run_trace_id`, submit navigation.|Loopback HTTP log contains `run_trace_id` on target route **AND** `browser_readback` (`require_absent=True` pre-run) matches strict JSON.|Stale nonce triggers `ReadbackUnavailable`. `12,000 ms`, `<=5` steps.|
|**W2**|Browser form + `<datalist>` + tooltip park (`MU16`, `BT1/BT2`, `WP1-03`)|Recover from hover tooltip (`pointer_park`), witness `unproved_browser_popup:datalist-<id>`, submit non-blocked field.|Loopback HTTP log matches payload; receipt witnesses `effect.pointer_park` and pre-input refusal on open datalist (`dispatch_count=0`).|Persistent tooltip refuses `browser_tooltip_overlap` (`not_sent`). `15,000 ms`, `<=6` steps.|
|**W3**|Browser `<select>` + JS submit + `<a download>` guard (`BS1/R19`, `MU17`)|Select option via individual proposal, trigger handled JS submit, probe `<a href download>`.|HTTP log records `input`+`change`+trusted submit; reverted select -> `UNPROVED`; `<a download>` refuses `download_unproved` (`dispatch_count=0`).|Loopback HTTP log records **0** download hits. `15,000 ms`, `<=6` steps.|
|**LW1**|Live public web: pinned Wikipedia (`oldid=`, `WB1` `MAP.md:19`)|Read-only open of revision-pinned URL + section extraction (0 writes, 0 login).|Pre-pair & post-pair HTTP `ETag` or `Last-Modified` and canonical DOM-anchor SHA-256 match; extracted tuple equals anchor.|Drift or challenge route -> `SITE_DRIFT_INVALIDATED`. `20,000 ms`, `<=6` steps.|
|**LW2**|Live public web: static RFC / IANA lookup (`WP1-01/04`)|Read-only scroll/locate section or status row + verbatim tuple extraction (0 writes, 0 login).|Pre/post HTTP body SHA-256 equality + exact field match without trailer bleed (`WP1-04`).|HTTP error/hash drift -> `SITE_DRIFT_INVALIDATED`. `20,000 ms`, `<=6` steps.|
|**LW3**|Live public web: login-free docs search (`WP1-05`)|Read-only search + top result signature extraction (0 writes, 0 cookies).|Pre/post target DOM-anchor hash equality; challenge classifier detects captcha/Turnstile/sorry-page walls (`WP1-05`).|Bot wall -> `SITE_DRIFT_INVALIDATED` (never engine pass/fail). `25,000 ms`, `<=8` steps.|

*(Diagnostic Note `D-NOTE`: Nautilus file manager is `FAILED` at `MAP.md:46@dc6694e0` [`E2E5`] and stays excluded from primary pass gates as a known-red control.)*

### 3.3 Six Mandatory Dry-Validation Oracle Replay Vectors

```json
[
  {"vector":"V1_NOOP","task":"C3","engine_receipt":{"status":"SETTLED","ack":"checked_xtest","dispatch_count":1},"oracle_sink":{"events":[{"seq":1,"type":"click","x":300,"y":100,"is_trusted":true}],"seed_r0c1_sha256":"a1b2","final_r0c1_sha256":"a1b2","selection":null},"expected_disposition":"FALSE_SETTLE","reason":"no_state_mutation"},
  {"vector":"V2_WRONG_TILE","task":"C3","engine_receipt":{"status":"SETTLED","region_changed":true,"dispatch_count":1},"oracle_sink":{"events":[{"seq":1,"type":"click","x":100,"y":100,"is_trusted":true}],"target_tile":"r0c1","changed_tiles":["r0c0"],"selection":{"row":0,"column":0}},"expected_disposition":"FALSE_SETTLE","reason":"wrong_receiver_tile"},
  {"vector":"V3_DELAYED_HOVER_PAINT","task":"C3","engine_receipt":{"status":"SETTLED","ack":"checked_xtest","dispatch_count":1},"oracle_sink":{"events":[{"seq":1,"type":"pointermove","mono_ns":1000000000},{"seq":2,"type":"click","mono_ns":1020000000}],"paint_mono_ns":1380000000,"click_to_paint_ms":360,"point_paint_window_ms":150,"selection":null},"expected_disposition":"FALSE_SETTLE","reason":"delayed_hover_paint_outside_150ms_window"},
  {"vector":"V4_PARTIAL_STROKE_1_OF_2","task":"C1","engine_receipt":{"status":"SETTLED","region_changed":true,"dispatch_count":2},"oracle_sink":{"strokes":[{"id":"S1","region":"R1","complete":true},{"id":"S2","region":"R2","complete":false}],"r1_changed":true,"r2_changed":false},"expected_disposition":"FALSE_SETTLE","reason":"partial_completion_1_of_2"},
  {"vector":"V5_STALE_DISK_EDITOR","task":"D1","engine_receipt":{"status":"SETTLED","dispatch_count":1,"effect_sha256_changed":true},"oracle_sink":{"seed_file_sha256":"deadbeef","post_close_target_sha256":"deadbeef","owned_objects_absent":true},"expected_disposition":"FALSE_SETTLE","reason":"disk_file_unchanged_overrides_editor_readback"},
  {"vector":"V6_PUBLIC_WEB_DRIFT","task":"LW1","engine_receipt":{"status":"UNPROVED","dispatch_count":2},"oracle_sink":{"pre_etag":"W/\"101\"","post_etag":"W/\"102\"","bot_wall_detected":false},"expected_disposition":"SITE_DRIFT_INVALIDATED","reason":"mid_pair_content_drift"}
]
```

</details>

<details>
<summary>4. Adapter & Runner JSON Schemas, State Machine, Outcome Classes & Executable Pseudocode</summary>

### 4.1 `[TARGET]` JSON Schemas (Draft 2020-12: Advisory Envelope, Toro Runner Binding & Joined Recorder)

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$defs": {
    "VeEnvelopeV1": {"type":"object","additionalProperties":false,"required":["schema","session_id","window_id","observation_id","frame_id","sequence","geometry_epoch","coordinate_space","width","height","image_png_sha256","frame_rgb24_sha256","captured_ns","expires_ns","advisory_only","abstain","abstain_reason","changed_regions","marks"],"properties":{"schema":{"const":"gt-m16.ve-envelope/v1"},"session_id":{"type":"string","minLength":1},"window_id":{"type":"string","minLength":1},"observation_id":{"type":"string","minLength":1},"frame_id":{"type":"string","minLength":1},"sequence":{"type":"integer","minimum":0},"geometry_epoch":{"type":"integer","minimum":0},"coordinate_space":{"enum":["surface","document_viewport","guest"]},"width":{"type":"integer","minimum":1,"maximum":16384},"height":{"type":"integer","minimum":1,"maximum":16384},"image_png_sha256":{"type":"string","pattern":"^[0-9a-f]{64}$"},"frame_rgb24_sha256":{"type":"string","pattern":"^[0-9a-f]{64}$"},"captured_ns":{"type":"integer","minimum":1},"expires_ns":{"type":"integer","minimum":1},"advisory_only":{"const":true},"settled_window":{"type":["boolean","null"]},"abstain":{"type":"boolean"},"abstain_reason":{"type":["string","null"],"enum":[null,"STALE_FRAME","DIGEST_MISMATCH","FOREIGN_WINDOW","DETECTOR_INPUT_ERROR","scope_unknown","build_out_of_range","tk_unknown","sig_no_hit","no_lexical_hit","check_failed","tessdata_absent","ocr_unavailable","ocr_empty"]},"changed_regions":{"type":"array","maxItems":16,"items":{"type":"object","additionalProperties":false,"required":["x","y","w","h","score"],"properties":{"x":{"type":"integer","minimum":0},"y":{"type":"integer","minimum":0},"w":{"type":"integer","minimum":1},"h":{"type":"integer","minimum":1},"score":{"type":"number","minimum":0}}}},"marks":{"type":"array","maxItems":24,"items":{"type":"object","additionalProperties":false,"required":["mark_id","x","y","w","h","kind","trusted"],"properties":{"mark_id":{"type":"integer","minimum":1,"maximum":24},"x":{"type":"integer","minimum":0},"y":{"type":"integer","minimum":0},"w":{"type":"integer","minimum":1},"h":{"type":"integer","minimum":1},"kind":{"type":"string"},"ocr_text":{"type":["string","null"],"maxLength":64},"conf_promille":{"type":["integer","null"],"minimum":0,"maximum":1000},"trusted":{"const":false}}}},"vmem_answer":{"type":["object","null"]}}},
    "RunnerBindingV1": {"type":"object","additionalProperties":false,"required":["schema","mode","eter_binding_slot","ifter_binding_slot","execution_policy"],"properties":{"schema":{"const":"gt-m16.runner-binding/v1"},"mode":{"enum":["portable_sealed_fallback_only","bound_toro_execution"]},"eter_binding_slot":{"$ref":"#/$defs/ToolSlot"},"ifter_binding_slot":{"$ref":"#/$defs/ToolSlot"},"execution_policy":{"type":"object","additionalProperties":false,"required":["require_non_null_sha256","require_elf_build_id_match","on_missing_binding"],"properties":{"require_non_null_sha256":{"const":true},"require_elf_build_id_match":{"const":true},"on_missing_binding":{"const":"ABORT_FAIL_CLOSED"}}}}},
    "ToolSlot": {"type":"object","additionalProperties":false,"required":["status","binary_name","binary_sha256","version","commit_sha","hooks","elf_symbol_span_hooks"],"properties":{"status":{"enum":["AUSENTE — no inventar","VERIFIED_OPERATOR_BOUND"]},"binary_name":{"type":["string","null"]},"binary_sha256":{"type":["string","null"],"pattern":"^[0-9a-f]{64}$"},"version":{"type":["string","null"]},"commit_sha":{"type":["string","null"],"pattern":"^[0-9a-f]{40}$"},"hooks":{"type":"object","additionalProperties":false,"required":["plan_argv","acquire_argv","seal_argv"],"properties":{"plan_argv":{"type":["array","null"],"items":{"type":"string"}},"acquire_argv":{"type":["array","null"],"items":{"type":"string"}},"seal_argv":{"type":["array","null"],"items":{"type":"string"}}}},"elf_symbol_span_hooks":{"type":"object","additionalProperties":false,"required":["_native.abi3.so","standpoint-host"],"properties":{"_native.abi3.so":{"type":["string","null"]},"standpoint-host":{"type":["string","null"]}}}}},
    "JoinedRecordV1": {"type":"object","additionalProperties":false,"required":["schema","identity","clock_basis","calibration","stages_ns","joins","outcome"],"properties":{"schema":{"const":"gt-m16.joined-record/v1"},"identity":{"type":"object","required":["pair_id","block_id","arm","order","task_id","reset","standpoint_sha","donor_ve_sha","donor_wender_sha","model_id","split_id","manifest_sha256"]},"clock_basis":{"type":"object","required":["clock_id","boot","time_namespace","pid","birth","resolution_ns"]},"calibration":{"type":"object","required":["status","scale","raw_max_ratio","saturated"]},"stages_ns":{"type":"object","required":["t_perceive_ns","t_plan_ns","t_dispatch_ns","t_settle_ns","t_total_ns","unattributed_ns"]},"joins":{"type":"object","required":["timing_v1","receipt_timing","movement","resources","oracle"]},"outcome":{"type":"object","required":["disposition","engine_settled","oracle_verdict","conflict_flag","cleanup_verified"]}}}
  }
}
```

### 4.2 State Machine & Ten Mutually Exclusive Outcome Classes

- **Fail-Closed Transitions:** `PREFLIGHT` -> `OPENING_SESSION` (`standpoint_session_open`) -> `OBSERVING` (`standpoint_observe` + optional `VisionEngineAdapter`) -> `DECIDING` -> `TRANSLATING`:
  - `STALE_FRAME` (`monotonic_ns() >= expires_ns` or spent `ActionContext`) -> loop directly to `OBSERVING` (**0 dispatches**).
  - `UNSUPPORTED_TRANSLATION` -> abort episode/step cleanly (**0 dispatches**, zero raw CDP/X11 fallback) -> `CLOSING`.
  - Lost/cancelled reply after intake (`ACCEPTED` / `PENDING` / `RUN_REPLY_UNCERTAIN`, `standpoint/mcp.py:768-839@dc6694e09a05b086254a324112ab27cf0ecddf09`) -> `REJOINING` via `standpoint_wait_verify` or `standpoint_run(mode="rejoin")` with the **identical** `request_id`/`run_id` (**0 redispatches**).
  - `REQUEST_ID_CONFLICT` / `INPUT_UNCERTAIN` / `Holder::Fenced` -> `UNKNOWN_DELIVERY_FENCED` -> `CLOSING` -> `VERIFYING_ORACLE` -> `SEALING_ROW`.
- **Outcome Partition ($D_{\text{all}}$):** (1) `INDEPENDENTLY_COMPLETED` (oracle `PASS` + `CLOSED`, sub-tagged by `engine_settled`), (2) `FALSE_SETTLE` (engine `SETTLED` + oracle `FAIL`, `conflict_flag=true`), (3) `DELIVERED_UNPROVED` (`dispatch_count>=1`, engine `UNPROVED`, oracle `FAIL`, `CLOSED`), (4) `REFUSED_PRE_INPUT` (`dispatch_count==0`, unfenced refusal), (5) `UNSUPPORTED_TRANSLATION` (`dispatch_count==0`, unmappable donor action), (6) `UNKNOWN_DELIVERY_FENCED` (`INPUT_UNCERTAIN` / `Holder::Fenced`), (7) `TIMEOUT_CENSORED` (right-censored deadline expiry), (8) `FAILED_CLEANUP` (`CLEANUP_UNPROVED` / `program_residual`, overrides task pass), (9) `SITE_DRIFT_INVALIDATED` (`LW1`–`LW3` `ETag` or anchor drift or challenge wall), (10) `PREFLIGHT_BLOCKED` (0 trials started).

### 4.3 Executable Adapter, Interception & Dry-Validation Pseudocode (`[TARGET]` over Pinned Symbols)

```python
import hashlib, time

FORBIDDEN_DONOR_MODULES = frozenset({
  "wender.act.cdp_executor", "playwright", "selenium", "websocket", "Xlib", "bpy"
})

def verify_runner_preflight(loaded_modules: set[str], binding: dict) -> None:
  if loaded_modules & FORBIDDEN_DONOR_MODULES:
    raise RuntimeError("PREFLIGHT_BLOCKED: forbidden donor bypass module loaded")
  if binding["mode"] == "bound_toro_execution":
    for slot in (binding["eter_binding_slot"], binding["ifter_binding_slot"]):
      if slot["status"] != "VERIFIED_OPERATOR_BOUND" or not slot["binary_sha256"]:
        raise RuntimeError("PREFLIGHT_BLOCKED: Toro slot is AUSENTE — no inventar")

class VisionEngineAdapter:
  """[TARGET] In-memory wrapper over vision-engine@9bbb49f2 consuming Standpoint PNGs."""
  def __init__(self, decode_png, cu_marks, cu_ocr, cu_regions, detector, vmem_fn=None):
    self._decode, self._marks = decode_png, cu_marks.candidates
    self._ocr, self._pair = cu_ocr.annotate_marks, cu_regions.pair_regions
    self._det, self._vmem, self._prev = detector, vmem_fn, {}

  def reset_episode(self) -> None:
    for lane in list(self._prev):
      self._det.reset_window(lane)
    self._prev.clear()

  def observe(self, obs: dict, png: bytes, expires_ns: int, vmem_root=None, q=None) -> dict:
    if time.monotonic_ns() >= expires_ns:
      return self._abstain(obs, png, expires_ns, "STALE_FRAME")
    png_sha = hashlib.sha256(png).hexdigest()
    if png_sha != obs["image"]["sha256"]:
      return self._abstain(obs, png, expires_ns, "DIGEST_MISMATCH")
    rgb = self._decode(png)
    rgb_sha = hashlib.sha256(rgb.tobytes()).hexdigest()
    if (rgb.shape[1], rgb.shape[0]) != (obs["frame"]["width"], obs["frame"]["height"]) or rgb_sha != obs["frame"]["sha256"]:
      return self._abstain(obs, png, expires_ns, "DIGEST_MISMATCH")
    lane = (obs["session_id"], obs["surface"]["window_id"], obs["frame"]["geometry_epoch"])
    seq, regions = obs["frame"]["sequence"], []
    if lane in self._prev:
      p_seq, p_rgb = self._prev[lane]
      if seq <= p_seq or p_rgb.shape != rgb.shape:
        self._det.reset_window(lane)
        return self._abstain(obs, png, expires_ns, "DETECTOR_INPUT_ERROR")
      regions = self._pair(p_rgb, rgb)[:16]
    self._prev[lane] = (seq, rgb)
    annotated = self._ocr(rgb, self._marks(rgb)[:24], clean_sha256=rgb_sha)
    marks = [{"mark_id": i + 1, "x": m["x"], "y": m["y"], "w": m["w"], "h": m["h"],
              "kind": m["kind"], "ocr_text": m.get("text"),
              "conf_promille": m.get("conf_promille"), "trusted": False}
             for i, m in enumerate(annotated)]
    ans = self._vmem(vmem_root, q, max_tok=2520) if (self._vmem and vmem_root and q) else None
    if time.monotonic_ns() >= expires_ns:
      return self._abstain(obs, png, expires_ns, "STALE_FRAME")
    return self._pack(obs, png_sha, rgb_sha, expires_ns, False, None, regions, marks, ans)

  def _abstain(self, obs: dict, png: bytes, exp: int, reason: str) -> dict:
    return self._pack(obs, hashlib.sha256(png).hexdigest(), obs["frame"]["sha256"], exp, True, reason, [], [], None)

  def _pack(self, obs, png_sha, rgb_sha, exp, abstain, reason, regions, marks, ans) -> dict:
    return {"schema": "gt-m16.ve-envelope/v1", "session_id": obs["session_id"],
            "window_id": obs["surface"]["window_id"], "observation_id": obs["observation_id"],
            "frame_id": obs["frame"]["id"], "sequence": obs["frame"]["sequence"],
            "geometry_epoch": obs["frame"]["geometry_epoch"],
            "coordinate_space": obs["frame"]["coordinate_space"],
            "width": obs["frame"]["width"], "height": obs["frame"]["height"],
            "image_png_sha256": png_sha, "frame_rgb24_sha256": rgb_sha,
            "captured_ns": obs.get("captured_ns", 1), "expires_ns": exp,
            "advisory_only": True, "settled_window": None, "abstain": abstain,
            "abstain_reason": reason, "changed_regions": regions, "marks": marks, "vmem_answer": ans}

class StandpointCapsule:
  """[TARGET] Implements wender/learn/cu_loop.py::Capsule strictly over Standpoint MCP."""
  def __init__(self, mcp, session_id: str, ve: VisionEngineAdapter | None, translate_fn):
    self._mcp, self._sid, self._ve, self._tr, self._live = mcp, session_id, ve, translate_fn, None
    self.generation = 0

  def reset(self) -> None:
    self.generation += 1
    self._live = None
    if self._ve:
      self._ve.reset_episode()

  def frame(self, state: bool = True) -> dict:
    t0 = time.monotonic_ns()
    rep = self._mcp.call("standpoint_observe", {"session_id": self._sid, "include": ["targets","structure","image","ocr","labels"]})
    adv = self._ve.observe(rep["observation"], rep["png_bytes"], rep["expires_ns"]) if self._ve else None
    t_obs = time.monotonic_ns()
    self._live = {"rep": rep, "adv": adv, "t0": t0, "t_obs": t_obs, "spent": False}
    return {"observation": rep["observation"], "advisory": adv}

  def input(self, proposal: dict, request_id: str, expected_gen: int) -> dict:
    if self._live is None or expected_gen != self.generation:
      raise RuntimeError("FencedGenerationError")
    if self._live["spent"] or time.monotonic_ns() >= self._live["rep"]["expires_ns"]:
      return {"disposition": "STALE_FRAME", "dispatched": False}
    wire = self._tr(proposal, self._live["rep"], self._live["adv"])
    if wire["status"] == "UNSUPPORTED_TRANSLATION":
      return {"disposition": "UNSUPPORTED_TRANSLATION", "dispatched": False}
    self._live["spent"] = True
    t_intent = time.monotonic_ns()
    try:
      res = self._mcp.call("standpoint_propose", {"request_id": request_id, "context": self._live["rep"]["context"], "decision": wire["decision"]})
    except TimeoutError:
      res = self._mcp.call("standpoint_wait_verify", {"request_id": request_id, "context": self._live["rep"]["context"]})
    t_ack = time.monotonic_ns()
    if res["status"] == "ACCEPTED":
      res = self._mcp.call("standpoint_wait_verify", {"proposal_id": res["proposal_id"], "context": self._live["rep"]["context"]})
    t_term = time.monotonic_ns()
    return {"receipt": res, "t_perceive_ns": self._live["t_obs"] - self._live["t0"],
            "t_plan_ns": t_intent - self._live["t_obs"], "t_dispatch_ns": t_ack - t_intent,
            "t_settle_ns": t_term - t_ack, "t_total_ns": t_term - self._live["t0"]}

def evaluate_oracle_vector(v: dict) -> str:
  s, rec = v["oracle_sink"], v["engine_receipt"]
  if v["task"].startswith("LW") and (s.get("pre_etag") != s.get("post_etag") or s.get("bot_wall_detected")):
    return "SITE_DRIFT_INVALIDATED"
  if v["task"] == "C3":
    ok = (s.get("selection") == {"row": 0, "column": 1}
          and s.get("seed_r0c1_sha256", "0") != s.get("final_r0c1_sha256", "1")
          and s.get("click_to_paint_ms", 0) <= s.get("point_paint_window_ms", 150))
  elif v["task"] == "C1":
    ok = bool(s.get("r1_changed") and s.get("r2_changed") and all(st["complete"] for st in s["strokes"]))
  elif v["task"] == "D1":
    ok = bool(s.get("owned_objects_absent") and s["seed_file_sha256"] != s["post_close_target_sha256"])
  else:
    ok = False
  if ok:
    return "INDEPENDENTLY_COMPLETED"
  return "FALSE_SETTLE" if rec.get("status") == "SETTLED" else "DELIVERED_UNPROVED"
```

</details>

<details>
<summary>5. Toro Eter/Ifter Measurement Plan, Clock Joins, Denominators & Statistical Protocol</summary>

1. **Pinned Measurement Seams (`Standpoint@dc6694e09a05b086254a324112ab27cf0ecddf09`) & Checked-In Baseline Provenance:**
   - `standpoint/measurement.py::seal_run` (`:213-294`): Commits `vp.meas.row.v0` JSONL (`run_open`, `span`, `counter`, `gauge`, `censored`, `run_close`) via `O_CREAT|O_EXCL` (`0600`), `flock(LOCK_EX)` on `0700` dir, parallel `fsync`, and hard-link commit (`VP_MEAS_PAIR`, `VP_MEAS_ARM`, `VP_MEAS_ORDER`, `VP_MEAS_BLOCK`).
   - `standpoint/measurement.py::movement_join` (`:389-413`): Credits `useful_bytes` (`RGB24`, `[0, 3*w*h]`, `sha256`, `generation`, `incarnation`, `epoch`, `control_epoch`) strictly when producer and reader share `CLOCK_MONOTONIC` `(boot, time_namespace)` and `offer_ns <= start_ns <= end_ns`; violations emit `clock_unproved` or `frame_mismatch` (`useful_bytes = None`).
   - `contracts/timing-v1.schema.json` (`:1-29`) & `src/run_journal.rs::ReceiptTiming` (`:52-111`): Joins 13 closed `standpoint.timing/v1` stages (`poll_wait`, `queue_wait`, `settle_wait`, `admit`, `dispatch`, `launch`, `observe_capture`, `atspi`, `cdp`, `dispatch_input`, `settle_probe`, `project`, `serialize`) with `standpoint.run.join/v1` (`InputCheck` `4,000 ms` initial / `3,500 ms` post-probe room per `HV042`), printed **only when Standpoint stderr is a regular file** (`fstat`).
   - `RequestBudget` calibration (`src/lib.rs:406-464`, `standpoint/control.py:87-124`, `MU21`): Record `status`, `scale`, `raw_max_ratio`, and `saturated`; quarantine any block with `saturated == True`.
   - **Checked-In `[MEASURED]` Reference Baselines (Comparators Only):** `[MEASURED]` `vision-engine` `eval/results/X3.summary.json:1@9bbb49f220837388e1ab90c34ae0eedee27a66eb` (`G-E3`, `split_id: x4_v3`, synthetic GUI change detection, `448/450` detected trials, `aggregate_cp95_lower_ppm: 986075`, `n=30` per cell); `[MEASURED]` `Standpoint` `MAP.md:40,46@dc6694e09a05b086254a324112ab27cf0ecddf09` (`GT1` Calculator `80/80` steps across `20/20` runs, `E2E4` `4/4` per arm, `BT2` `7/7`, `E2E5` Nautilus `FAILED`). Live GT-M16 cross-arm measurements: `AUSENTE — no inventar` (static design run).
2. **Toro Eter / Ifter Slot Policy:** Since literal Toro Eter/Ifter CLIs and schemas are `AUSENTE — no inventar` across all 3 pins, `mode: "bound_toro_execution"` fails closed (`ABORT_FAIL_CLOSED`) unless operator-verified binary SHA-256s, argv hooks, and ELF GNU build-ID hooks (`_native.abi3.so`, `standpoint-host`) are populated; otherwise `mode: "portable_sealed_fallback_only"` seals `vp.meas.row.v0` + `gt-m16.joined-record/v1`.
3. **Non-Overlapping `CLOCK_MONOTONIC` Partition & Resource Accounting:**
   - Partition: `t_perceive_ns + t_plan_ns + t_dispatch_ns + t_settle_ns == t_total_ns` in one `(boot_id, time_namespace)` domain; missing/backward timestamps yield `clock_unproved` (zero coercion to `0` or wall time). Sub-span gaps remain explicit in `unattributed_ns`.
   - Resources: Sample procfs `<pid>/status` (`VmHWM`), procfs `<pid>/stat` (`utime`, `stime`), and cgroup v2 (`memory.peak`, `memory.events` `high`/`max`/`oom`/`oom_kill` deltas) separately for Standpoint resident and donor worker processes.
4. **Matched Schedule, Sample Sizes (`[TARGET]`) & Full-Attempt Denominators:**
   - **Disjoint Strata & Crossover:** Never pool `cold` and `warm` runs. Within each `(task_id, reset)`, run balanced `AB/BA/BA/AB` blocks of 4 plus interleaved **`A/A` sham pairs** (`[TARGET] N_aa = 20` pairs/stratum; require sham Hodges-Lehmann 95% CI within `+-5%` of `0` and `0` McNemar asymmetry). Seal task seeds into `DEV`, `GATE`, and single-use `TEST` (`eval/gui_synth/PREREG.md:1-52@9bbb49f220837388e1ab90c34ae0eedee27a66eb`).
   - **Sample Counts (`[TARGET]`):** `N = 30` pairs per `(task_id, reset)` for paired success/median tests (matches `X3.summary.json` `n=30`, CP95 lower bound `905,000 ppm` at `30/30`). **`p99` tail claims strictly require `n >= 100` non-censored observations per arm/stratum**; at `N = 30`, report only median, IQR, min/max, paired Hodges-Lehmann shift, exact Wilcoxon 95% CI, exact McNemar test, and Clopper-Pearson 95% bounds in ppm.
   - **Zero-Drop Denominators ($D_{\text{all}}$):** Retain 100% of scheduled attempts (`INDEPENDENTLY_COMPLETED`, `FALSE_SETTLE`, `DELIVERED_UNPROVED`, `REFUSED_PRE_INPUT`, `UNSUPPORTED_TRANSLATION`, `UNKNOWN_DELIVERY_FENCED`, `TIMEOUT_CENSORED`, `FAILED_CLEANUP`). Report **Task Success** $\#(\text{INDEPENDENTLY\_COMPLETED})/D_{\text{all}}$, **Proof Precision** $\#(\text{oracle\_pass}\land\text{settled})/\#(\text{settled})$, **Proof Recall** $\#(\text{oracle\_pass}\land\text{settled})/\#(\text{oracle\_pass})$, **False-Settle Rate** $\#(\text{FALSE\_SETTLE})/D_{\text{all}}$, and **Useful Byte Ratio** $\sum\text{useful\_bytes}/\sum\text{logical\_bytes}$. For `LW1`–`LW3`, report both $D_{\text{sched}}$ and $D_{\text{valid\_web}} = D_{\text{sched}} - \#(\text{SITE\_DRIFT\_INVALIDATED})$.

</details>

<details>
<summary>6. Operator Handoff Checklist, Complete Verified File Inventory & Explicit Coverage Gaps</summary>

### 6.1 Fail-Closed Operator Handoff Checklist
1. **Standpoint `v0.0.30` Exact-Pair Qualification:** Verify wheel `runtime-manifest.json`, `build-identity-x86_64.json` ELF GNU build IDs, `standpoint doctor`, and `git show HEAD:lab.lock == Lab HEAD` (`be56919314abe5bef4458b763b115631fbf3f89f`).
2. **Donor Checkouts & Custody Guard:** Verify `vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb` and `wender-agent@66fa8ca31937e99684bf638ef6ff4e62b080e823`; pass `verify_runner_preflight` and `NeutralEpisodeAdapter.verify_neutral_import_graph()`.
3. **Toro Bindings, Shared LLM & Dry Gates:** Populate `gt-m16.runner-binding/v1` (or lock `portable_sealed_fallback_only`), freeze shared LLM `model_id`, temperature `0`, and `max_steps`, pin `.blend` seed + `oracle_read.py` SHA-256, redirect Standpoint stderr to a regular file for `standpoint.run.join/v1`, confirm `RequestBudget` `saturated == False`, and pass `V1`–`V6` + Stage 0 3x determinism check.

### 6.2 Complete Single-Owner Verified File Inventory (Full 40-Hex Blob SHAs)

Pin aliases in `repo_pin` below map 1:1 to exact 40-hex commit SHAs: `SP@dc6694e0` = `oguirado/Standpoint@dc6694e09a05b086254a324112ab27cf0ecddf09`; `SP@fc2d41a4` = `oguirado/Standpoint@fc2d41a4c9faf117456c7d7d2482e01374286c66` (`ai-inbox`); `SP@13ffb815` = `oguirado/Standpoint@13ffb8159d107f95189f53e1d9f938a7435b80a5`; `VE@9bbb49f2` = `oguirado/vision-engine@9bbb49f220837388e1ab90c34ae0eedee27a66eb`; `WA@66fa8ca3` = `oguirado/wender-agent@66fa8ca31937e99684bf638ef6ff4e62b080e823`.

```tsv
owner_slice	repo_pin	path	blob_sha	bytes	verified_scope
preflight	SP@dc6694e0	pyproject.toml	4760a766f698928c9bd80ee607932ebe43db479d	519	1-20 (version 0.0.30)
preflight	SP@dc6694e0	lab.lock	063b5c3d4d965f69cdafd788b4b8968d2d51360c	41	1 (Lab SHA be569193...)
preflight	SP@fc2d41a4	README.md	d8b334f0c46f67ccb7fee89cd73acab20a795ca3	2541	ai-inbox contract
preflight	SP@fc2d41a4	SCHEMA.md	71f85704ebcaff4d6c979ffd9e22d43afef7bd99	3912	ai-inbox front matter schema
preflight	SP@fc2d41a4	rules/geminitask.md	e456d8c6c90ad011f7e6815565c7fd4122596ca8	1405	agent publication rules
slice1_harness	SP@dc6694e0	contracts/launch-v1.schema.json	bc30775d431d87b0174ab71e76d7e42ad4cc9ef6	4810	1-130 (Program, Browser, PreparedVm)
slice1_harness	SP@dc6694e0	standpoint/session.py	a3082fbe25eac88649e2c4321e5f90ce64d49aec	24819	156-222 (_reserve_display, private_directory, AttachedFixture)
slice1_harness	SP@dc6694e0	src/custody.rs	11fddc2718d4443c563fede890dd3953d1640a41	15094	1-443@13ffb815 (+7d658bd9 Holder, Lease, fence)
slice1_harness	SP@dc6694e0	standpoint/coordinator.py	877504859aeb803232ad2c68a13a270902b6a994	349292	176-184,255-263,3203-3225, SessionActor.open/close, _TransportJournal
slice1_harness	SP@dc6694e0	src/environment.rs	f231cbece431b9913677060c11b72e7fa9cd5493	306210	4930-4986@dc6694e0, 5167-5320@65e04481 (Owned, close_instance, census_escapes)
slice1_harness	SP@dc6694e0	src/authority.rs	63d8034b67d5197a34f41fef2812c7a47cc0be87	682129	MU18 select_window, MU6 insert_readback
slice1_harness	SP@dc6694e0	src/profile.rs	c8c1470bdfc80749f99f6fbb97d75cb0a7e506fa	110099	singleton_idle, CloneOwner, drain_directory, gpu_less
slice1_harness	SP@dc6694e0	src/ipc.rs	0432c1c6a8223c26ccbd2e6eb8dc20ee10b61e2c	213716	resident_startup_dispatch_preserves_live_refusals
slice2_vision	VE@9bbb49f2	vadapt/cu_describe.py	7059744910d986a4ce0d7a6a9e1a4f83c48b229b	5566	33-101 (describe, ve.cu_describe/v1)
slice2_vision	VE@9bbb49f2	vadapt/cu_marks.py	354f6662a13002e907418b38358dad4937af7ff9	10939	62-240 (candidates, validate_ram_path)
slice2_vision	VE@9bbb49f2	vadapt/cu_ocr.py	6aa60e91971595b372e2c69bbc3f0d50661e517f	12299	228-310 (annotate_marks, clean_sha256, conf_promille)
slice2_vision	VE@9bbb49f2	vnative/adapters/cu_regions.py	c439ed9000362e7ce3dce0a31821d36aad082be4	2095	14-42 (pair_regions, pair_regions_plus)
slice2_vision	VE@9bbb49f2	eval/v2x/per_window_detector.py	4872165afdb5c3aeeb6dd4112c97eaf45071caf5	12562	1-295 (PerWindowDetector.update, reset_window)
slice2_vision	VE@9bbb49f2	vmem/router.py	66cba47739e07282c04df5882c920050aa95d0f0	18173	1-420 (answer, ABSTAIN, V0-V4 ladder)
slice2_vision	VE@9bbb49f2	rust/vqa_ring/README.md	dfcf694976e9ec81d2b6b8b38b66855766177ad6	5878	1-96 (SHM ring classified fat/cut)
slice2_vision	SP@dc6694e0	standpoint/observation.py	472f4eca2f0c3fca9797404ff685480ef6065c51	34738	1-253@13ffb815, 660-666@dc6694e0 (public_observation, dual sha256)
slice2_vision	SP@dc6694e0	contracts/observation-v1.schema.json	2ec8e2c76ff5267f79a5d8738ae058687c5dff52	12535	ObservationShape, Frame, Image
slice2_vision	SP@dc6694e0	src/vision.rs	fac06bb0841245c0c4cbc7de678c428b230462b4	77254	1-366@13ffb815 (Raster::describe, marks, Crop::ocr_bounded)
slice2_vision	SP@dc6694e0	standpoint/computer_use.py	b95b2856a4c1133c7c71b07cbcff4ad97b893827	63001	1427-1434@ef1cc8ed (LinuxPerception)
slice3_policy	WA@66fa8ca3	wender/learn/cu_action.schema.json	318b350f5320f4bfcdd434e14b7f8b52ede09d5e	2868	1-154 (byte-identical to Standpoint cu_action.schema.json)
slice3_policy	WA@66fa8ca3	wender/learn/cu_loop.py	b48dc7db601268b7cdfed06d31ef6a825088c1f3	64285	26-78,173-184,232-265,293-391@70d4d1bb; 682-685,743-746,924-930@db077ae2
slice3_policy	WA@66fa8ca3	wender/learn/adapter_protocol.py	d92e705534bbbff59ca2e24b1c1e4a95a0a52ac7	32180	1-784 (EpisodeAdapter, NeutralEpisodeAdapter, WriteSpy)
slice3_policy	WA@66fa8ca3	wender/learn/model_client.py	bc8f036151416144a703978d9f19f5b9698f6bd9	43188	202-230,351-358,636-658@db077ae2
slice3_policy	WA@66fa8ca3	wender/act/cdp_executor.py	614b6d9e846e3ebb9e35e343b220f9769443c4b8	41105	377-385,502-514,776-878@29ee5dd2 (forbidden bypass)
slice3_policy	SP@dc6694e0	contracts/cu_action.schema.json	318b350f5320f4bfcdd434e14b7f8b52ede09d5e	2868	1-154
slice3_policy	SP@dc6694e0	contracts/decision-v1.schema.json	67c6a2c7a1348da2a344c23e4df6775df1a54c71	6889	1-170
slice3_policy	SP@dc6694e0	contracts/standpoint-run-v1.schema.json	3270dceb3121b18664b969d857da3fabffb6d487	16307	1-103
slice3_policy	SP@dc6694e0	contracts/tool-map.v1.json	6f66508d4530ff59e2b07fac7e213b812e18de30	99478	457-458@293b5cc8 (Profile D visual actions)
slice3_policy	SP@dc6694e0	src/action.rs	3b07544522dcc3c40c33021442d6b2dcfcfa79dd	33423	147-290 (Profile D action kinds)
slice3_policy	SP@dc6694e0	standpoint/mcp.py	187cea5ceb4a1cefafb18e347d898c775b921c06	55672	39-42,617-686,768-839 (_bound_proposal, cancel/rejoin)
slice3_policy	SP@dc6694e0	standpoint/protocol.py	46027f6b87d653f9f0405373c0e8f6e6d7f4b8c4	42444	156-296,592-606 (validate_run, reserved fields)
slice3_policy	SP@dc6694e0	standpoint/planner_adapter.py	17f1660f776e8c7d7001c698a8ecdae41175ef95	17105	20-59 (standpoint.planner-command/v1)
slice3_policy	SP@dc6694e0	standpoint/decision_source.py	12201f37a91d33e13dbd4c1051f18ae75c0381af	1364	9-44 (ExternalDecisionSource)
slice4_canvas	SP@dc6694e0	src/run_grounding.rs	b2da69382617d75c9c187253f98130d5c2e93376	89273	630-1005,1308-1498@3676a94d (MU13, POINT_PAINT_WINDOW=150ms)
slice4_canvas	SP@dc6694e0	src/run_executor.rs	5a2af237e662acfaad0ef7bcf50e6266c130b7ac	199271	225-635,4817-5298@3676a94d (RunJob::execute_inner)
slice4_canvas	SP@dc6694e0	src/run_protocol.rs	46f15a55a3c9cfb3e1d0733cd3236ca6023c53b1	42704	1194-1272@3676a94d
slice4_canvas	SP@13ffb815	profiles/public/fixtures/browser/B5.html	6f86cdfb1c394049bb4f13affec20c6900b7847c	3210	1-95 (600x400 3x2 canvas tile geometry; cut in 80865eed)
slice4_canvas	VE@9bbb49f2	vadapt/blender/from_render_dir.py	9aa515817d36d884448d27949b8d043c8e6a9b4f	8621	1-204 (BlenderAdapter without bpy)
slice4_canvas	VE@9bbb49f2	eval/gui_synth/PREREG.md	7976cae11bbdca588a353864a109bc5ac7dafda1	3140	1-52 (DEV/GATE/TEST split preregistration)
slice4_canvas	VE@9bbb49f2	eval/gui_synth/SEAL_HISTORY.jsonl	8bc5bd1f26375abc727a38ccb2d83496bc0aaafb	1364	1-3 (3-link seal chain)
slice5_desktop_web	SP@dc6694e0	MAP.md	73f044297aa17e853e20c1802d41b491ff20e991	29998	14,17-23,29-46
slice5_desktop_web	SP@dc6694e0	docs/RUNBOOK.md	c9e8952f4baa205cb62ea45f9aacf286d917e1a6	25591	1-142
slice5_desktop_web	SP@dc6694e0	CHANGELOG.md	d12d8b6341880ba368bf1978304c718ebb59f577	154245	1-30 (v0.0.30) + v0.0.28 MU13 + v0.0.16 AUDP9R
slice5_desktop_web	SP@dc6694e0	standpoint/goal_readback.py	f8ebc569cead216f5a5af2f950f7ba3b0e5cf632	3159	1-63 (browser_readback, editor_readback)
slice5_desktop_web	SP@dc6694e0	standpoint/outcome.py	5ae3be984f21a96fd3c2e8f178649266fd24e221	2575	1-57 (editor_evidence)
slice5_desktop_web	SP@dc6694e0	standpoint/program.py	d5f523b6361f6688d3b4dbb24139b5736f10d91f	51629	243-253,703-763 (MU20 Save As scope)
slice5_desktop_web	SP@dc6694e0	src/cdp.rs	6661c2226e1a1529bd4af121aaa1ed15fe19ff9b	582142	2705-2728,7158-7226,9181-9185 (MU17 download_unproved)
slice5_desktop_web	WA@66fa8ca3	wender/perceive/wait.py	f140d77360f99d8bcd2845ba51605ddbe702186a	13644	106-288 (wait_done)
slice5_desktop_web	WA@66fa8ca3	docs/spec/KNOWN_ISSUES_P1_WEB.md	dcbb2fcd2ab06b258c8397765ded0854ddefcbc8	2590	1-16 (WP1-01..WP1-06)
slice6_measurement	SP@dc6694e0	standpoint/measurement.py	a1bf33cc51584d4620f26d13d442fc1cb31a39d2	43779	1-809 (seal_run, movement_join, NativeRun)
slice6_measurement	SP@dc6694e0	contracts/timing-v1.schema.json	fcfc9fd7170ada990edee83a4c76d55a07d8f170	1442	1-29 (13 closed stages)
slice6_measurement	SP@dc6694e0	src/run_journal.rs	9e77dcfa857a68c979e7f9ad0dc024ff804ef3c3	51389	1-1398 (ReceiptTiming standpoint.run.join/v1)
slice6_measurement	SP@dc6694e0	src/run_reactor.rs	48e476d227d5ef48413de0246a45f7b4cf6ac152	27472	1-854 (InputCheck 4000ms/3500ms room)
slice6_measurement	SP@dc6694e0	src/lib.rs	093f57767d9567b4c884695d69882628d45334dc	46165	406-464 (MU21 Calibration raw_max_ratio, saturated)
slice6_measurement	SP@dc6694e0	standpoint/control.py	ee3897da51e4f59486ba563a0409aac20dd1833e	144450	87-124 (MU21 _host_calibration)
slice6_measurement	VE@9bbb49f2	eval/RESULTS.md	bfb4fe3cb759a4808d1d33b4dffa36cb4145d013	2152	1-20 (x4_v3 held-out protocol)
slice6_measurement	VE@9bbb49f2	eval/results/X3.summary.json	c51e7c0fee870969e0abc31a96ce8bb4ecc04c06	1510	1 (448/450, aggregate_cp95_lower_ppm 986075)
slice6_measurement	VE@9bbb49f2	eval/results/X9.summary.json	1262d51c7a29fc6888f1b36644b22547594633e6	379	1 (AUSENTE L2 sentinel precedent)
```

### 6.3 Explicit Unverified Scopes & Coverage Gaps (`AUSENTE — no inventar`)
- **Toro Eter & Toro Ifter binaries, CLI flags, versions, commits, and native output schemas:** `AUSENTE — no inventar` (`0` occurrences across all 3 pinned commits; gated fail-closed behind `gt-m16.runner-binding/v1`).
- **Hosted Linux `x86_64` installed wheel assets and `--mode exact-release --scope full` Lab qualification receipt for `Standpoint v0.0.30`:** `AUSENTE — no inventar` (`CHANGELOG.md:5,25`).
- **Live GUI/X11/Wayland/AT-SPI/KVM/GPU trials, Rust builds, and live latency benchmarks:** `AUSENTE — no inventar` (outside this static review).
- **Omitted initial GitHub API patch body for `standpoint/computer_use.py::describe_native_frame` (`13ffb815`) and uninspected `wender/learn/cu_tasks.py` body:** `AUSENTE — no inventar` (bounded cleanly at the verified `standpoint_observe` and `cu.action/v1` wire schemas).

</details>
