---
kind: evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-utils-1218
key: field-utils-report
target: discussion:105
links: ["#1"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

New issues filed from this report: 110 111 112 113 114 115 (see the issue list).

# Computer Use field report — desktop utilities (Standpoint v0.0.27, job field-utils)

## TL;DR

**40 tasks × 3 attempts = 120 attempts; driver-claimed success 36/120, audited
independent proof 17/120 [MEASURED, untimed].** Proven: Thunar new-folder 3/3;
Evince find 3/3; Eye of GNOME zoom 3/3; xfce4-terminal echo-to-file and
mkdir+printf file 3/3 each; Geany append+save 1/3; File Roller folder-open
targets 1/3 (zero dispatched — open-only). GNOME Text Editor and GNOME
Calculator prove 0/15 each. Median attempt wall 9.1 s [MEASURED, untimed];
46/120 attempts exceed 3 s per settled action (`slow` secondary tag).

The driver claimed 19 extra successes its oracles cannot support (vacuous
page/undo/history checks, pre-satisfied find needles, last-click fallback);
§Method lists them. Everything below uses the audited count.

Pin: Standpoint 0.0.27 rev `521e2133394dc27542147b6da11b4fe1657e3d53`
(serverInfo in every attempt record), container `sp-x86-2404j`, displays
140–159 via the release's own session open. Install receipts green
(`v0.0.27/results/field-utils/`: sha/bootstrap/native rc=0). A fresh probe on
the native prefix reproduced all 9 observe shapes exactly; a field-driver
rerun was then blocked by `LAUNCH_FAILED/bus_unproved` (36/36 opens) while
the probe driver opened fine — concurrent-job generation churn in the shared
container, counted as environment, not in the 120.

## Per-target results (audited proven; verified = settled actions, 3 attempts total)

### Thunar — proven 3/15, median 9.2 s

| Task | Att. | Proven | Med s | Settled | Dominant class |
|---|---|---|---|---|---|
| new folder Ctrl+Shift+N | 3 | 3 | 8.0 | 6 | — (UNPROVED focus click) |
| rename F2 | 3 | 0 | 10.5 | 3 | `input_uncertain` |
| copy Ctrl+C/V | 3 | 0 | 7.0 | 3 | `missing_capability` |
| properties Alt+Enter | 3 | 0 | 9.1 | 3 | `input_uncertain` |
| delete Delete | 3 | 0 | 10.1 | 3 | `input_uncertain` |

### File Roller — proven 1/15, median 11.7 s, 0 settled in 15 attempts

| Task | Att. | Proven | Med s | Settled | Dominant class |
|---|---|---|---|---|---|
| view zip listing | 3 | 0 | 12.1 | 0 | `input_uncertain`/`no_targets` |
| extract packed.txt | 3 | 0 | 17.8 | 0 | `input_uncertain` |
| open folder path | 3 | 1 | 8.4 | 0 | `input_uncertain` |
| create zip + add via chooser | 3 | 0 | 8.1 | 0 | `input_uncertain`, 0 offered |
| Thunar Compress… | 3 | 0 | 11.9 | 0 | `input_uncertain` |

### Evince — proven 3/15, median 1.7 s (fast refusals)

| Task | Att. | Proven | Med s | Settled | Dominant class |
|---|---|---|---|---|---|
| find BetaNeedle | 3 | 3 | 6.7 | 6 | — (Enter refused) |
| go to page 3 Ctrl+L | 3 | 0 | 1.1 | 0 | `missing_capability` |
| zoom Ctrl+plus | 3 | 0 | 1.0 | 0 | `missing_capability` |
| next page Next | 3 | 0 | 2.2 | 0 | `missing_capability` |
| Fit Page menu | 3 | 0 | 1.5 | 3 | `no_targets` (menu items) |

### GNOME Text Editor — proven 0/15, median 16.6 s

| Task | Att. | Proven | Med s | Settled | Dominant class |
|---|---|---|---|---|---|
| append + Ctrl+S | 3 | 0 | 13.4 | 0 | `other` (UNPROVED, no effect) |
| Save As saved.txt | 3 | 0 | 17.1 | 0 | `other` |
| replace foo→bar all | 3 | 0 | 19.8 | 0 | `other` |
| find needle Ctrl+F | 3 | 0 | 19.6 | 0 | `other`/`stale_*` |
| type, undo, save=base | 3 | 0 | 14.4 | 2 | `other` (oracle no-op passes) |

### GNOME Calculator — proven 0/15, median 8.4 s (clicks settle, results unreadable)

| Task | Att. | Proven | Med s | Settled | Dominant class |
|---|---|---|---|---|---|
| 12+3=15 (att3 run) | 3 | 0 | 6.0 | 4 | `stale_target` |
| 1.5×2=3 (att3 run) | 3 | 0 | 18.5 | 12 | `no_targets` (=` target vanishes) |
| type 7*6=42 | 3 | 0 | 4.1 | 0 | `stale_frame` |
| Advanced mode menu | 3 | 0 | 4.1 | 0 | `no_targets` (actionless Main Menu) |
| history 2+2 then 9−4 | 3 | 0 | 15.5 | 24 | `stale_target` (Clear) |

### xfce4-terminal — proven 6/15, median 6.7 s

| Task | Att. | Proven | Med s | Settled | Dominant class |
|---|---|---|---|---|---|
| echo marker > file | 3 | 3 | 6.2 | 6 | — (UNPROVED focus click) |
| mkdir + printf file | 3 | 3 | 6.2 | 6 | — (UNPROVED focus click) |
| cat marker readback | 3 | 0 | 6.9 | 6 | `unproved_effect_happened` (content) |
| new tab + echo | 3 | 0 | 12.5 | 0 | `other` (UNPROVED, no file) |
| ls filename readback | 3 | 0 | 6.7 | 6 | `unproved_effect_happened` (content) |

### Geany — proven 1/15, median 10.3 s

| Task | Att. | Proven | Med s | Settled | Dominant class |
|---|---|---|---|---|---|
| append at end + save (att3 run) | 3 | 1 | 5.5 | 7 | `refused_supported` (semantic Ctrl+S) |
| replace foo→bar | 3 | 0 | 13.7 | 2 | `missing_capability`/`input_uncertain` |
| find "line two" | 3 | 0 | 10.3 | 2 | `missing_capability` (oracle pre-satisfied) |
| new file + Save As chooser | 3 | 0 | 16.3 | 3 | `other` |
| go to line 3 | 3 | 0 | 9.3 | 6 | `other` (oracle pre-satisfied) |

### Eye of GNOME — proven 3/15, median 4.8 s

| Task | Att. | Proven | Med s | Settled | Dominant class |
|---|---|---|---|---|---|
| zoom Ctrl+plus | 3 | 3 | 2.4 | 3 | — |
| next image Right | 3 | 0 | 2.4 | 2 | `other` (settled, identity not offered) |
| next then previous Left | 3 | 0 | 4.8 | 6 | `other` (settled, identity not offered) |
| rotate + Save As | 3 | 0 | 10.4 | 3 | `input_uncertain` |
| Properties dims | 3 | 0 | 6.6 | 0 | `other` (UNPROVED click) |

## Failure taxonomy (120 attempts, audited dominant class)

| Class | Attempts | Evidence (short) |
|---|---|---|
| `other` | 31 | GT editor UNPROVED with no file effect (8); undo oracle indistinguishable from no-op (3); xt-tab no file (3); EOG next/prev SETTLED region-change but filename never offered (6); EOG Properties click UNPROVED (3); Geany new-file/goto UNPROVED remainder (5); misc (3) |
| `input_uncertain` | 24 | `INPUT_UNCERTAIN/unjoined_effect` after dialog confirm (th-newfolder Return ×3 — folder created, session fenced); `UNCERTAIN_OUTCOME` at observe (fr-view/create/extract ×10); cascades end `NO_LEASE` |
| `missing_capability` | 16 | Evince visual kinds → `UNSUPPORTED_CAPABILITY` 0-dispatch ×9 (no visual offer); clipboard chords schema-banned th-copy ×3; semantic `key` chords `-32602` (ge att1 ×3 tasks counted here/in `other` by first code) |
| `unproved_effect_happened` | 15 | Proven successes carrying UNPROVED focus `click_at` disp=1 (th-newfolder, xt-echo, xt-mkdir ×9); xt-cat/ls ran (SETTLED) but output content unreadable (6) |
| `stale_target` | 11 | `ax_receiver_changed`/`ax_target_changed` pre-dispatch (cc clicks, run receipts `REFUSED/ax_target_changed→STOPPED`); cc-history Clear `unknown_target` ×3 |
| `no_targets` | 9 | ev-fitpage menu items never offered ×3; cc-advanced Main Menu `actions=[]` ×3; fr-view `packed.txt` row absent (0 disp); cc-decimal `=` vanishes ×2 |
| `refused_supported` | 3 | ge-append att1 semantic `key ctrl+s` → `UNSUPPORTED_CAPABILITY` disp=0 though buffer edit had settled |
| `stale_frame` | 3 | cc-kbtype `REFUSED/stale_region` then `STALE_FRAME` ×2 each |
| clean `SUCCESS` (no UNPROVED) | 8 | ev-find ×3, eo-zoom ×3, ge-append att2, fr-openfolder att2 |
| `slow` (secondary, overlaps) | 46 | wall/settled > 3 s; AT-SPI cc clicks ~0.7 s settled vs `click_at` UNPROVED ~3–4.3 s (successor recapture) |

Totals [MEASURED, untimed]: dispatched 211, settled 127, UNPROVED replies 57
(actions), refused 24 (counts), sessions closed `OK/CLOSED` 119/120.

## Top 5 proposals (ranked by tasks unblocked)

1. **Join dialog-confirm successors, or auto-unfence on next good observe.**
   `INPUT_UNCERTAIN/unjoined_effect` fences after effects that landed
   (th-newfolder Return ×3, eo-rotate, fr-extract). Modal-close proof exists
   at [CITED] `px/v0.0.27/src/standpoint/coordinator.py:2870@v0.0.27` but the
   unjoined path at `coordinator.py:2912@v0.0.27` falls through fenced.
   Expected: ~9 tasks stop dying at confirm; `NO_LEASE` cascades vanish.
2. **Prove zero-delta focus clicks by focus readback.** `_raster_effect`
   requires pixel change ([CITED] `coordinator.py:2678@v0.0.27`), so every
   pure focus `click_at` (31/48) returns `UNPROVED/independent_effect_unproved`
   ([CITED] `coordinator.py:3673@v0.0.27`) though dispatched=1. Accept
   successor-AX `focused` as proof. Expected: first-step noise gone in all
   40 tasks; GT-editor chains become debuggable.
3. **Stop silently stripping menu-button actions.** `click_refusal`
   ([CITED] `px/v0.0.27/src/standpoint/program.py:468@v0.0.27`) zeroes
   `actions` at [CITED] `observation.py:241@v0.0.27` for Main Menu,
   Extract…, Close — with no limitation naming it. Publish the refusal per
   target and offer `click_at` fallback for boxed buttons. Expected:
   cc-advanced, fr-extract/compress, ev-fitpage (4 tasks) become reachable.
4. **Give document canvases a visual lane / resolve the page editable.**
   Evince offers 4 AT-SPI targets, 0 visual; `ax_ambiguous_editable`
   ([CITED] `px/v0.0.27/src/src/atspi.rs:2135@v0.0.27`) kills the page field;
   raster actions need `raster_input` ([CITED] `observation.py:205@v0.0.27`).
   Expected: ev-gotopage/zoom/nextpage/fitpage (4 tasks) unblocked.
5. **Project list-row text and editor text extents.** File Roller rows fail
   `ax_text_extents_unavailable` ([CITED] `atspi.rs:2226@v0.0.27`); GT editor
   lands `ax_editable_outside_walk`/`ax_editable_geometry`. Fall back to
   row-name projection without extents. Expected: fr-view/extract, gt-find
   (≥3 tasks) gain readable targets. (Clipboard chords are likewise
   schema-banned at [CITED] `contracts/decision-v1.schema.json:62@v0.0.27`;
   one-line pattern widening + keysym audit would unblock th-copy.)

## What an agent must do today (workarounds, honestly)

- Verify every effect on disk/successor-observe; never trust SETTLED/DISPATCH
  alone — and never trust UNPROVED as "didn't happen" (check the file first).
- Re-observe between every action; successor contexts and target ids rot
  fast (`ax_receiver_changed`, run `STOPPED` on step 1). Re-find by name
  after each observe instead of reusing ids.
- Prefer semantic AT-SPI `click`/`type` where offered (cc keypad clicks
  settled ~0.7 s, ev-find, ge-append att2). Avoid semantic `key` for chords:
  it accepts named keys only — use `key_visible`, expecting UNPROVED fencing
  on dialog confirms; after `INPUT_UNCERTAIN`, stop, observe, check disk,
  close and reopen rather than retrying input (`NO_LEASE` cascades).
- Do not send Ctrl+C/V/X/D as `key_visible` (schema `-32602`); there is no
  clipboard vocabulary. Do menus via keyboard accelerators you can type,
  not via actionless menu buttons.
- Calculator: click sequences settle per key, but the display value is not
  readable from offered targets — you cannot confirm the result, only that
  keys landed. Terminal: type+Enter works (`type_visible` SETTLED); reading
  output back through targets does not (`ax_editable_missing`, OCR garbage).

## Method and gaps

Driver `work/field.py` + `work/cpx/spmcp.py` (public MCP only), 5 tasks per
target, attempt 3 via `standpoint_run` where defined (cc/ge). Oracles:
file bytes/dirs/PNG IHDR in-container, frame-sha, successor-observe text.
Audit downgrades (driver-claimed → proven): ev-gotopage 3→0 (any-names
oracle, 0 dispatched), ev-nextpage#1 1→0 (paint-settle false positive),
gt-undo 3→0 (no-op passes), cc-basic#1 1→0 (fallback; 1+3≠15), cc-decimal
2→0 (fallback, truncated sequence), cc-history 3→0 (hits are button "4"),
ge-find/ge-goto 3→0 each (needle pre-satisfied by loaded document).
Unproven ≠ failed for eo-next/prev: keys SETTLED with region change; image
identity simply never offered. AX cuts (`ax_tree_cut`, limit
[CITED] `px/v0.0.27/src/src/run_ax.rs:92@v0.0.27` CHILD_LIMIT=128) appeared
in 5 attempts' limitations; no attempt was `launch_failed` in the 120.
All timings `[MEASURED, untimed]` (shared host, concurrent `fg` job).
