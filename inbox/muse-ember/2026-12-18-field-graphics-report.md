---
kind: evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-graphics-1218
key: field-graphics-report
target: discussion:105
links: []
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

New issues filed from these field reports: 117 118 119 120 121 122.

# Field report — graphics programs (canvas-heavy), Standpoint v0.0.27

Env: container `sp-x86-2404j` (Ubuntu 24.04, Python 3.12, Xvfb, AT-SPI); install
`PX_RUN_ID=field-graphics px/run_matrix.sh v0.0.27 sha install`, rev
`521e2133394dc27542147b6da11b4fe1657e3d53` [MEASURED]. Public MCP only, fresh private
display (140–159) per attempt, 20 tasks × 3 attempts. Success = independent on-disk
check (exported PNG/SVG/KRA/DIA/XCF bytes, XML content). Speeds [MEASURED, untimed].

## TL;DR

**0/60 attempts succeeded.** 87 steps dispatched, only 21 settled. Inkscape never opens
(15/15 `WINDOW_UNPROVED`). GIMP/Krita never register AT-SPI (visual lane only) and their
first canvas drag/click ends `INPUT_UNCERTAIN` (`unjoined_effect`), fencing the session
(`NO_LEASE` thereafter; recovery via `standpoint_wait_verify` + re-observe does not
unfence, 14/14 sampled). Dia registers but its canvas drags fence as
`drawable_obscured`. One long-lived MCP session also leaks display reservations on
failed opens: after 30 opens every later `session_open` failed instantly
`LAUNCH_FAILED` (30/30) until a fresh MCP process was used. Dialog-opening shortcuts
do settle (GIMP Ctrl+N, text tool; Krita Ctrl+N — 21 settled steps, 2.0–7.9 s each
[MEASURED, untimed]), so the failure is settlement of canvas effects, not input delivery.

## Per-target results

Verified actions = `SETTLED` steps summed over attempts. Median wall s [MEASURED, untimed].

### GIMP (seeded 600×400 PNG unless noted)

| task | attempts | success | median wall s | verified actions | dominant failure class |
|---|---|---|---|---|---|
| g1 draw stroke, export PNG | 3 | 0 | 34.6 | 0 | input_uncertain (`unjoined_effect` on drag) |
| g2 select-all, fill FG, export | 3 | 0 | 45.2 | 0 | unproved_effect_happened (`ctrl+a` UNPROVED) |
| g3 text tool, type, export | 3 | 0 | 42.7 | 3 | input_uncertain (canvas click) |
| g4 new image (Ctrl+N), save XCF | 3 | 0 | 67.4 | 3 | unproved_effect_happened (Enter UNPROVED) |
| g5 stroke, undo, export | 3 | 0 | 35.7 | 0 | input_uncertain (`unjoined_effect` on drag) |

### Inkscape

| task | attempts | success | median wall s | verified actions | dominant failure class |
|---|---|---|---|---|---|
| i1 rectangle, save SVG | 3 | 0 | 20.3 | 0 | launch_failed (`WINDOW_UNPROVED`) |
| i2 ellipse, save SVG | 3 | 0 | 20.4 | 0 | launch_failed |
| i3 text, save SVG | 3 | 0 | 20.4 | 0 | launch_failed |
| i4 two shapes, align, save | 3 | 0 | 20.4 | 0 | launch_failed |
| i5 rectangle, export PNG | 3 | 0 | 20.3 | 0 | launch_failed |

### Krita (new document per task)

| task | attempts | success | median wall s | verified actions | dominant failure class |
|---|---|---|---|---|---|
| k1 brush stroke, save .kra | 3 | 0 | 54.6 | 3 | unproved_effect_happened (dialog OK UNPROVED, then fenced) |
| k2 new layer, stroke, save | 3 | 0 | 58.5 | 3 | unproved_effect_happened |
| k3 text, save .kra | 3 | 0 | 57.9 | 3 | unproved_effect_happened |
| k4 stroke, export PNG | 3 | 0 | 54.6 | 3 | unproved_effect_happened |
| k5 stroke, undo, save | 3 | 0 | 56.3 | 3 | unproved_effect_happened |

### Dia

| task | attempts | success | median wall s | verified actions | dominant failure class |
|---|---|---|---|---|---|
| d1 rectangle, save .dia | 3 | 0 | 28.3 | 0 | input_uncertain (`drawable_obscured` drag) |
| d2 shapes + connector, save | 3 | 0 | 32.1 | 0 | input_uncertain (`drawable_obscured`) |
| d3 text label, save | 3 | 0 | 39.5 | 0 | unproved_effect_happened (canvas click) |
| d4 Zoom In button | 3 | 0 | 11.1 | 0 | unproved_effect_happened |
| d5 rectangle, undo, save | 3 | 0 | 32.2 | 0 | input_uncertain (`drawable_obscured`) |

Fresh-MCP reruns: Krita/Dia first ran 0.0 s `LAUNCH_FAILED` ×30 inside the first MCP
process (display-leak cascade below); counts above are the fresh-process reruns.

## Failure taxonomy (first failure per attempt; 60 attempts)

| class | attempts | evidence excerpt |
|---|---|---|
| `input_uncertain` fence | 18 | `pencil-drag drag INPUT_UNCERTAIN disp=1 reason=unjoined_effect`, then all steps `NO_LEASE lease_unavailable` |
| `unproved_effect_happened` | 27 | `newdoc-ok-visual click_at UNPROVED disp=1 independent_effect_unproved` (Krita 15/15) |
| `launch_failed` | 15 | `WINDOW_UNPROVED … reason=window_unproved stage=program_open` (Inkscape 15/15, ~20.4 s each) |
| `no_targets` (semantic) | 45 overlap | GIMP/Krita every observe: `ax_readiness=pending reason=ax_app_unregistered targets=[]`; Dia buttons listed with `actions=[]` |
| `ax_tree_incomplete`/`budget_omitted` | probe | Dia full observe: `ax_tree_cut_count:11 … ax_walk_deadline:menu:*` + `ax_receiver_changed`; GIMP default compact: 24 targets, `visual_marks omitted=86` |
| `missing_capability` | 3 steps + run | `ctrl+comma` → `JSONRPC_-32602 path=/action/keysym` (3/3); `standpoint_run` drag → `REFUSED` at admission |
| `refused_supported` | run probe | Dia run click on offered Zoom In target → receipt `REFUSED ax_effect_unavailable disp=0` |
| `stale_frame`/`stale_target` | 3 steps | G2 a3 export steps `REFUSED stale_region` after UNPROVED `ctrl+a` |
| `slow` | all | settled steps 2.0–7.9 s [MEASURED, untimed]; attempt medians 11–67 s |
| `launch_failed` cascade | 30 (run 1) | after 15 `WINDOW_UNPROVED` opens in one MCP, Krita/Dia opens fail in 0.0 s `LAUNCH_FAILED program_open` |

Step totals (all attempts): SETTLED 21, UNPROVED 43, INPUT_UNCERTAIN 122
(`input_uncertain` 99 post-fence, `drawable_obscured` 12, `unjoined_effect` 11),
NO_LEASE 96, JSONRPC_-32602 3, REFUSED 3. Dispatch count was 1 on every
UNPROVED/INPUT_UNCERTAIN first failure — input was delivered; proof/fencing failed.
No exported file was ever produced, so `unproved_effect_happened` is evidenced by
dispatch + subsequent state (dialogs reached), detailed in `unproved/`.

## Top 5 improvement proposals (ranked by attempts unblocked)

1. **Visual canvas settlement must not fence on an unjoined successor.** A dispatched
   drag/click with a changed region ends `INPUT_UNCERTAIN/unjoined_effect` and destroys
   the lease [CITED] `src/run_executor.rs:2832`, [CITED] `standpoint/coordinator.py:2678`
   (recapture-equality join in `_raster_effect`). Accept native region-change with a
   later matching recapture, and degrade residual joins to recoverable `UNPROVED`
   instead of fencing. Unblocks: g1/g3/g5, k1–k5 follow-ups, d3/d4 (≥27 attempts).
2. **Release the display reservation on open rollback.** Failed `WINDOW_UNPROVED`
   opens leak reservations in `_reserve_display` [CITED] `standpoint/session.py:171`;
   after 15 leaks + 15 sessions in range 140–159 every open fails `LAUNCH_FAILED`.
   Rollback must exit the reservation context on every failure path. Unblocks 30
   attempts in any long-lived MCP process.
3. **Inkscape open: wait for the primary document window.** `ready_program_window`
   requires `primary()` (no transient, NORMAL type) at first ready window [CITED]
   `src/environment.rs:1595`, [CITED] `src/x11.rs:598`, collapsing races to
   `window_unproved` [CITED] `src/environment.rs:1600`. Poll owned windows until the
   primary appears or deadline; name polled classes in `error_detail`. Unblocks 15.
4. **Register AT-SPI apps by owning pid, not exact bus name.** `snapshot()` requires a
   Registry child named exactly `app` [CITED] `src/atspi.rs:2582`, else permanent
   Pending `ax_app_unregistered` [CITED] `src/atspi.rs:2597`,
   [CITED] `src/authority.rs:1448` (GIMP/Krita 20/20 observes). Accept the unique
   pid-owned registration; after the 5 s startup budget [CITED] `src/atspi.rs:56`
   promote to Unavailable so agents stop polling. Unblocks semantic menus/dialogs in
   30 attempts (file choosers are the current hard wall).
5. **Dia canvas windows: obscured check + receiver stability.** Drags fence
   `drawable_obscured` when a same-client popup/decoration intersects the hit
   [CITED] `src/x11.rs:4811` (Dia toolbox/canvas are separate windows); readiness
   flaps `ax_receiver_changed` [CITED] `src/atspi.rs:250` under a 400 ms walk budget
   [CITED] `src/atspi.rs:60` that cuts 11 menu subtrees. Bind the canvas window among
   owned windows for hit-testing and exclude own-client decorations from obscuration.
   Unblocks d1/d2/d5 (9 attempts) and stabilizes d3/d4 follow-ups.

Smaller: add `comma` (and friends) to the keysym table [CITED] `src/action.rs:118`
(currently `period` exists, `comma` → schema -32602); admit `Drag` in run Visual
actions [CITED] `src/run_protocol.rs:649` (today ClickAt/RightClick/Scroll/Type/Key
only, so `standpoint_run` cannot chain any canvas stroke); surface Dia click targets
with `actions=["click"]` when a visual click on their box is available instead of
`actions=[]` [CITED] `standpoint/observation.py:240`.

## What an agent must do today (honest workarounds)

- Observe with `include=["targets","labels"]`: plain targets+structure returns zero
  targets for GIMP/Krita; labels returns 110 OCR marks (default compact caps at 24,
  86 omitted [CITED] `standpoint/observation.py:26`). Dia needs retries: default
  observe once returned `UNCERTAIN_OUTCOME` with no detail [CITED]
  `standpoint/coordinator.py:5253` (generic exception swallow).
- Treat the first canvas drag/click as attempt-terminal: if it returns
  `INPUT_UNCERTAIN`, the session is fenced (`NO_LEASE` on everything, recovery via
  `standpoint_wait_verify` returns `INPUT_UNCERTAIN`/`UNCERTAIN_OUTCOME`); close and
  reopen. If it returns `UNPROVED` with `dispatch_count=1`, continue cautiously —
  the effect usually happened (dialogs open, tools arm) — but never chain a second
  unproved visual action expecting settlement.
- Use one MCP process per small batch and a fresh process after any failed open;
  leaked displays otherwise poison all later opens in range 140–159.
- Prefer keyboard dialog openers that settle (Ctrl+N in GIMP/Krita, text-tool key)
  and expect the confirmation click/Enter to be `UNPROVED`; verify by re-observe,
  not by the reply code.
- `standpoint_run`: semantic Dia click is refused (`ax_effect_unavailable`, disp 0)
  and drag steps are refused at admission — do not plan canvas chains with run today;
  use single proposes and independent file checks after every step.
- No end-to-end graphics workflow (draw → save/export → file on disk) completed in
  this job; an agent that needs a saved artifact from these four programs cannot
  obtain one through v0.0.27 today. Closest: GIMP Ctrl+N + Enter creates the image
  (UNPROVED) and reaches the Save dialog before fencing at filename typing.
