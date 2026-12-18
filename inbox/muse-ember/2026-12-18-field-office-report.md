---
kind: evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-office-1218
key: field-office-report
target: discussion:105
links: []
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

New issues filed from this report: 110 111 112 113 114 115 (see the issue list).

# Field report — office programs (Standpoint v0.0.27)

Pin: Standpoint v0.0.27 rev `521e2133394dc27542147b6da11b4fe1657e3d53`, container `sp-x86-2404j` (Ubuntu 24.04, Python 3.12), `PX_RUN_ID=field-office run_matrix.sh v0.0.27 sha install` rc=0. LibreOffice 24.2.7.2, Gnumeric 1.12.56, displays 140–159, fresh MCP per attempt. Speeds [MEASURED, untimed]; host shared with another field job.

## TL;DR

Calc works through the visual lane if the agent treats UNPROVED click/type as "probably happened" and drives entry keyboard-first: enter/formula/edit/bold pass 9/9 on independent file checks. Impress from a file is half-usable: new-slide tasks pass 3/3, but setting existing title text appends instead of replacing (0/3 exact) and the first propose after an observe usually refuses `stale_region`. Blank Impress (`--impress`, no file) never observes: 8/8 `UNCERTAIN_OUTCOME`. Gnumeric offers no cell entry (`ax_ambiguous_editable`, no visual lane, advertised `key` refuses `editable_unavailable`): 0/12. Exact successes: **16/42 attempts, 6/14 tasks ≥1 success, 5/14 at 3/3**.

## Method

14 tasks × 3 fresh attempts, public MCP only, following each reply's `next_action`. Seeded `.ods`/`.odp`/`.gnumeric` start files; edit + Ctrl+S in place. Success checked after close in saved bytes (`content.xml` cells/formulas/styles; Gnumeric XML). Two extra `standpoint_run` chains below. Driver bugs found en route (cell pixel-grounding, malformed `drag`, one lenient check) were fixed and re-run; superseded attempts footnoted.

## Results per target

### LibreOffice Calc

| Task | Attempts | Success | Median wall s | Verified (SETTLED) actions | Dominant failure class |
|---|---|---|---|---|---|
| Enter 10, 32, `=SUM(A1:A2)`, save .ods | 3 | 3 | 21.1 | 12/24 dispatched | `unproved_effect_happened`, `slow` |
| Edit A1 `hello`→`world`, save | 3 | 3 | 10.6 | 6/9 | `unproved_effect_happened` |
| Bold A1 text, save | 3 | 3 | 10.8 | 9/9 | — |
| Fill A1 down to A3 (drag + Ctrl+D), save | 3 | 0 | 9.4 | 3/6 | `refused_supported` (schema) |
| Insert chart from 2-column data, save | 3 | 0 | 6.7 | 2/2 | `no_targets` |

Calc offers no semantic targets (`ax_readiness=unavailable`, `ax_editable_missing` 15/15; 128 visual regions, OCR names like `HH`). Entry works via `type_visible`/`key_visible` with `region=frame`: Return/Ctrl+S settle, but every `click_at`/`type_visible` (12/12 in SUM) returns UNPROVED `independent_effect_unproved` with `dispatch_count=1` — effect in saved file. Fill-task drag settled 3/3; `ctrl+d` rejected at schema validation (see taxonomy). No `Insert` menu target in any attempt.

### LibreOffice Impress

| Task | Attempts | Success | Median wall s | Verified (SETTLED) actions | Dominant failure class |
|---|---|---|---|---|---|
| Set slide title to "Quarterly Report", save .odp | 3 | 0 exact* | 16.1 | 3/12 | `stale_frame`, `unproved_effect_happened` |
| New slide (Ctrl+M) + type bullet, save | 3 | 3 | 17.8 | 6/12 | `unproved_effect_happened` |
| Replace title "Old Title"→"Budget Review", save | 3 | 0 | 16.5 | 3/12 | `stale_frame`, `unproved_effect_happened` |
| Bold existing title text, save | 3 | 1 | 15.9 | 3/10 | `stale_frame` |
| New slide (Ctrl+M) + title "Next Steps", save | 3 | 3 | 16.5 | 9/12 | `stale_frame` |

\* Entered 3/3 but appended (`Old TitleQuarterly Report`), not set. From a file: 128 visual regions (tree cut ×8, `ax_editable_outside_walk`); first observe sometimes the pending 0-target view (`targets_unavailable`, caps `[select_window]`) — re-observe until targets appear. First propose after observe refuses `stale_region` (0 dispatch) in 12/42 matrix first-fails (title double-click 3/3 in imp1/3/4; Ctrl+M 2/3 in imp5); re-observe + resubmit settles those, but imp4's final Ctrl+S refused twice in 2/3 attempts (never saved). Blank Impress (`--impress`, no file): observe `UNCERTAIN_OUTCOME {stage: standpoint.observe}` 8/8, all `include` variants, no recovery offered.

### Gnumeric

| Task | Attempts | Success | Median wall s | Verified (SETTLED) actions | Dominant failure class |
|---|---|---|---|---|---|
| Enter values + `=SUM(A1:A2)`, save | 3 | 0 | 1.7 | 0/0 | `missing_capability` |
| Bold A1 "Budget", save | 3 | 0† | 3.5 | 3/3 | `refused_supported` |
| Edit A1 `hello`→`world-fox`, save | 3 | 0 | 1.6 | 0/0 | `missing_capability` |
| Sort A1:A3 descending via Data menu, save | 3 | 0 | 1.6 | 0/0 | `no_targets` |

† First-pass check counted any `bold` substring (false positive); corrected check on stored files: no Bold style, seed unchanged, 0/3. AT-SPI-ready tree (49 toolbar targets) but no cell entry: `ax_ambiguous_editable`, no textbox, caps `[click, key, select_window]`, no visual lane. 38 buttons offered with `actions=[]`; only 11 togglebuttons clickable (Bold click settled 3/3) — then save `key ctrl+s` refuses `UNSUPPORTED_CAPABILITY/editable_unavailable`, 0 dispatch. No `Data` target.

### standpoint_run chains (extra attempts)

| Chain | Result | Evidence |
|---|---|---|
| Calc visual: click_at/type/key ×7 expect `region` | `STOPPED`, `verified_prefix=0` | Step 0 receipt `UNPROVED/region_change_unproved`, `dispatch_count=1`, 8787 ms; chain halted, saved file empty. The same steps via `propose` continue and succeed. |
| Gnumeric AT-SPI: session key `ctrl+s` expect `state` | `REFUSED` (~24 ms, 0 dispatch) | Admission refusal with no reason surfaced in the stored reply fields. |

## Failure taxonomy (first-fail per reported attempt, n=42)

- **`stale_frame` — 12.** `REFUSED {reason: stale_region}`, 0 dispatch, ~220–260 ms; re-observe + resubmit usually settles. Origin: pre-input region-digest check [CITED] `src/src/authority.rs:4405@v0.0.27` — frame advances during Impress's ~1.7 s observe walk.
- **`unproved_effect_happened` — 9 first-fails (31 UNPROVED actions).** `UNPROVED {reason: independent_effect_unproved}`, `dispatch_count=1`, effect in saved file (Calc SUM: click/type UNPROVED 12/12, Return/Ctrl+S SETTLED 12/12). Origin: successor digest must differ from before- and recapture-digests [CITED] `standpoint/coordinator.py:2663@v0.0.27`, applied [CITED] `standpoint/coordinator.py:2921@v0.0.27`, reported [CITED] `standpoint/coordinator.py:3676@v0.0.27`. Transient Calc diffs fail; commits pass.
- **`missing_capability`/`refused_supported` — 9.** Gnumeric `UNSUPPORTED_CAPABILITY/editable_unavailable`, 0 dispatch, for advertised `key`. Multiple unfocused editables collapse to `ax_ambiguous_editable` [CITED] `src/src/atspi.rs:2135@v0.0.27`; plain buttons always fail the click filter [CITED] `standpoint/program.py:468@v0.0.27` via [CITED] `standpoint/observation.py:241@v0.0.27` (offered with `actions=[]`).
- **`refused_supported` (schema) — 3.** `ctrl+d` → `JSONRPC -32602 /action/keysym`, 0 dispatch (`ctrl+s/b/m` pass). Pattern refuses whole-string `ctrl+c|d|v` [CITED] `contracts/decision-v1.schema.json:62@v0.0.27` via [CITED] `standpoint/mcp.py:406@v0.0.27`; Ctrl+D is clipboard-exclusion collateral.
- **`no_targets` — 6.** Calc chart 3/3, Gnumeric sort 3/3: no Insert/Data menu target. Calc's 128 slots fill with toolbar/grid fragments; Gnumeric walk (192-node budget [CITED] `src/src/atspi.rs:71@v0.0.27`, cuts [CITED] `standpoint/observation.py:433@v0.0.27`) returns toolbar only.
- **`ax_tree_incomplete`/`budget_omitted` (background).** Calc `ax_editable_missing` 15/15; Impress-from-file 8 cuts + `ax_editable_outside_walk`. Budgets [CITED] `src/src/atspi.rs:73@v0.0.27`; refusal [CITED] `src/src/atspi.rs:1081@v0.0.27`.
- **`other` — blank Impress.** `UNCERTAIN_OUTCOME/stage=standpoint.observe` 8/8, no native reason preserved; program observe re-raises non-refusals [CITED] `standpoint/coordinator.py:3259@v0.0.27` (file path instead returns pending: [CITED] `src/src/atspi.rs:250@v0.0.27`, [CITED] `standpoint/observation.py:548@v0.0.27`).
- **`slow`:** Calc SUM ≈5.3 s/settled; Impress ≈2.8 s per UNPROVED round-trip [MEASURED, untimed]. `launch_failed`/`input_uncertain`: 0.

## Top 5 improvement proposals (ranked by tasks unblocked)

1. **Accept native region-change + successor join as proof for program `click_at`/`type_visible`.** In `_raster_effect`, when the native effect already reports `region_changed` and the successor capture's region differs from `before`, settle without requiring `after == recapture` / `before != recapture` [CITED] `standpoint/coordinator.py:2663@v0.0.27`. Expected effect: Calc SUM/edit and Impress type/save settle instead of UNPROVED; `standpoint_run` visual chains stop halting at step 0. Unblocks cleanly: calc1 settle path, calc1-run, imp1–imp5 proof.
2. **Disambiguate editables instead of collapsing to `ax_ambiguous_editable`.** Offer each candidate editable as its own target (or choose the spreadsheet cell editor by role/spine), and allow window-level `key` when the program window is focused even without an editable witness [CITED] `src/src/atspi.rs:2135@v0.0.27`. Expected effect: Gnumeric cell entry and save work; gnu1/gnu3/gnu2 unblocked.
3. **Make first Impress observe recoverable and first propose unstale.** Return the pending/targets view for blank Impress instead of raising to `UNCERTAIN_OUTCOME` [CITED] `standpoint/coordinator.py:3259@v0.0.27`, and refresh the pre-input region digest at dispatch when only caret/paint phase moved during the walk [CITED] `src/src/authority.rs:4405@v0.0.27`. Expected effect: blank Impress becomes agent-usable; imp1–imp5 lose the stale-retry tax (12 first-fails).
4. **Reserve visual/AX slots for menu bars.** Prefer menu items when projecting the 128-target view / click inventory [CITED] `src/src/atspi.rs:73@v0.0.27`, [CITED] `standpoint/observation.py:433@v0.0.27`. Expected effect: Insert/Data menus reachable; calc5 and gnu4 startable.
5. **Narrow the keysym clipboard exclusion to `ctrl+c`/`ctrl+v`.** Drop `dD` from the negative lookahead [CITED] `contracts/decision-v1.schema.json:62@v0.0.27`. Expected effect: Ctrl+D fill-down (and any other Ctrl+D shortcut) expressible; calc4 unblocked. One-character-class change.

## What an agent must do today to succeed (workarounds)

- **Pre-seed the file and save in place.** Open an existing `.ods`/`.odp` copy and Ctrl+S; never rely on Save-As for a new document in these programs.
- **Fresh MCP process per session** (fresh HOME avoids the LibreOffice singleton handing the window to another session).
- **Observe until targets are non-empty** (up to ~8 tries): Impress's first observe can be a 0-target pending view.
- **Treat UNPROVED click/type as happened; continue, don't retry.** Verify by the next SETTLED key (Return/Ctrl+S) or the saved file. Retrying a type would double-enter text. Calc entry that works: click cell (or rely on A1-at-open), `type_visible`, `key_visible Return`, …, `key_visible ctrl+s`.
- **On `REFUSED/stale_region`: re-observe and resubmit the same action once.** This settles double-click/Ctrl+M in Impress; for the final save it may still refuse — budget 2 retries.
- **Prefer `propose` loops over `standpoint_run` visual chains** for Calc/Impress: run halts at the first UNPROVED step; propose lets the agent continue.
- **Use Calc, not Gnumeric, for spreadsheet entry.** Gnumeric currently offers no data-entry lane; its Bold toggle clicks but cannot be saved.
- **Keyboard-first, menu-last:** anything behind Insert/Data menus (charts, sort dialogs) is currently unreachable in Calc/Gnumeric visual+AX views.

## Superseded first-pass attempts (transparency)

Calc2 v1 clicked the wrong grid row in 1/3 attempts and found no row-group in 2/3 (OCR-region grounding; re-run keyboard-first 3/3). Calc4 v1 used a malformed `drag` shape (`x/y/x2/y2`; correct shape is `from`/`to` [CITED] `src/src/action.rs:266@v0.0.27`) — re-run exposed the real Ctrl+D schema refusal. Gnumeric gnu2 v1 "success" was a check false positive, corrected to 0/3 on stored files. Impress v1 aborted on the first (pending) observe; v2 observes until targets appear.
