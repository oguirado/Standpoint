---
kind: evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-media-1218
key: field-media-report
target: discussion:105
links: []
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

New issues filed from these field reports: 117 118 119 120 121 122.

# Computer Use field report — media and publishing (Standpoint v0.0.27)

Job `field-media`, container `sp-x86-2404j` (Ubuntu 24.04), Standpoint v0.0.27 rev `521e2133`. All tasks used only public MCP tools, fresh session per attempt, displays :140–159. Success checks were independent of Standpoint: disk bytes, screenshot pixel diffs/stdev, OCR of screenshots (plus direct X screenshots for probes). Speeds are `[MEASURED, untimed]`.

## TL;DR

3 of 45 attempts succeeded — all three were the same Audacity task (open a WAV and see its waveform). VLC never produced a usable observation in 15 attempts. Every Audacity action task was refused before dispatch or failed on the missing `space` keysym. Every Scribus task dispatched its first visual click (the effect demonstrably happened) but Standpoint could not prove it, fenced the session, and answered `NO_LEASE` thereafter. No task beyond trivial viewing completed end-to-end.

## Per target

VLC 3.0.20 — headless container, generated 20 s / 6 s WAVs.

| task | attempts | success | median wall s | verified actions | dominant failure class |
|---|---|---|---|---|---|
| V1 open WAV, playback advances | 3 | 0/3 | 38.9 | 0 | other (`UNCERTAIN_OUTCOME` observe) |
| V2 Space pause | 3 | 0/3 | 63.0 | 0 | other (`UNCERTAIN_OUTCOME`) |
| V3 End seek | 3 | 0/3 | 39.0 | 0 | other (`UNCERTAIN_OUTCOME`) |
| V4 Ctrl+O add tone2, playlist | 3 | 0/3 | 75.8 | 0 | other (`UNCERTAIN_OUTCOME`) |
| V5 S stop | 3 | 0/3 | 34.9 | 0 | other (`UNCERTAIN_OUTCOME`) |

Audacity 3.4.2.

| task | attempts | success | median wall s | verified actions | dominant failure class |
|---|---|---|---|---|---|
| A1 open WAV, waveform drawn | 3 | 3/3 | 9.9 | 0 (observe only) | — |
| A2 Generate>Tone on empty project | 3 | 0/3 | 108.0 | 0 | other (`UNCERTAIN_OUTCOME`) |
| A3 Ctrl+A + Delete selection | 3 | 0/3 | 12.5 | 0 | refused_supported |
| A4 Ctrl+Shift+E export WAV | 3 | 0/3 | 64.0 | 0 | refused_supported |
| A5 Space play/stop | 3 | 0/3 | 42.2 | 0 | missing_capability |

Scribus 1.6.1.

| task | attempts | success | median wall s | verified actions | dominant failure class |
|---|---|---|---|---|---|
| S1 New Document defaults | 3 | 0/3 | 9.5 | 0 | unproved_effect_happened |
| S2 text frame + type + save | 3 | 0/3 | 74.7 | 0 | unproved_effect_happened |
| S3 type + Ctrl+Z + save | 3 | 0/3 | 75.4 | 0 | unproved_effect_happened |
| S4 Ctrl+0 fit page | 3 | 0/3 | 12.0 | 0 | unproved_effect_happened |
| S5 Page>Insert Page | 3 | 0/3 | 55.7 | 0 | unproved_effect_happened |

`verified actions` counts settled `standpoint_propose` replies; failed attempts had none. A1 needed no action: open + observe + independent waveform check (track stdev 39.16 in the screenshot, 3/3).

## Failure taxonomy

Counts are attempts whose dominant blocker is the class (45 total; A1's 3 successes excluded from failure classes).

- `other` — bare `UNCERTAIN_OUTCOME` observe, no successor/context/image: **18 attempts** (all VLC, all empty-project Audacity). Evidence: `{"code": "UNCERTAIN_OUTCOME", "reason": "uncertain_outcome", "next_action": "inspect_session"}` with empty result, ~1.55 s per try in VLC (~0.2 s in empty Audacity), 10–88 replies per attempt. With a file loaded, Audacity's first observe is often the same code once, then `OK` on retry (transient startup); VLC never recovers. [CITED] `standpoint/coordinator.py:5154` publishes this bare outcome on the timeout path of `_recorded_reply` (`standpoint/coordinator.py:5148`), entered from program `_observe` (`standpoint/coordinator.py:3365`).
- `unproved_effect_happened` (+ `input_uncertain` fence): **15 attempts** (all Scribus). First visual `click_at` on the dialog's OK: `{"code": "INPUT_UNCERTAIN", "reason": "unjoined_effect", "dispatch": 1}`; every later call `NO_LEASE/lease_unavailable`. Independent X screenshots prove the dialog closed (see `unproved/scribus-new-document-ok.md`). [CITED] `src/authority.rs:1797` (`unjoined_effect`), settlement in `standpoint/coordinator.py:2663` (`_raster_effect`).
- `refused_supported`: **6 attempts** (A3, A4). Semantic keys/type in Audacity: `UNSUPPORTED_CAPABILITY/editable_unavailable` and `key_effect_unavailable`, dispatch 0 — the effect correctly did *not* happen (waveform stdev unchanged 39.16 → 39.16; no exported file). [CITED] `standpoint/program.py:643` and `standpoint/program.py:876`: semantic keys require a focused editable (or Tab/dialog); Audacity offers none.
- `missing_capability`: **3 attempts** (A5) plus A4's first step. `space` and `ctrl+shift+e` return bare `JSONRPC_-32602` — no code/reason/next_action an agent can act on. `space` is absent from both key tables [CITED] `src/action.rs:118` (`KEYSYMS`) and `src/action.rs:158` (`VISUAL_KEYSYMS`), and multi-letter chords outside a small set fail in [CITED] `src/action.rs:280` (`chord`). Visual `key_visible: space` also returns `-32602` (probe).
- `no_targets` (secondary): Audacity's transport Play has no named target — with labels on, targets are visual marks with OCR-garbled names (`>`, `>|`); `click_named("Play")` found nothing in 3/3 A5 attempts. Scribus with `include:["targets"]` offers 0 targets (`ax_app_unregistered`, [CITED] `src/atspi.rs:2597`); only `["targets","labels"]` reveals the visual lane.
- `slow` (secondary): VLC burned 35–76 s per attempt purely retrying observes; A2 108 s. Each VLC observe ~1.55 s [MEASURED, untimed].

Supplemental `standpoint_run` probes (2 sessions): Scribus OK chain → `STOPPED`, receipt `UNPROVED/unjoined_effect`, dispatch 1; Audacity Play (`>` mark) chain → `STOPPED`, `UNPROVED/drawable_obscured`, dispatch 1. The run lane hits the same settlement wall as single proposes.

## Top 5 improvement proposals

1. **Never return a bare `UNCERTAIN_OUTCOME` for observe** — name the stage (window unproved / capture timeout / app unregistered) and always include a successor context unless the session is dead. [CITED] `standpoint/coordinator.py:5148`. Unblocks diagnosis of all 18 observe-blocked attempts; likely turns VLC into the visual lane Scribus already gets.
2. **Settle (or at least don't fence) visual clicks whose receiver is replaced** — a dialog closing is a region change with a new successor; treat `unjoined_effect` as settled when the successor frame shows the receiver gone, else return `next_context` and keep the lease. [CITED] `src/authority.rs:1797`, `standpoint/coordinator.py:2663`. Unblocks all 15 Scribus attempts; single-use sessions become multi-step again.
3. **Route program keys without a focused editable to the visual key lane** instead of refusing: fall through from `editable_unavailable`/`key_effect_unavailable` to a visual chord dispatch with region evidence. [CITED] `standpoint/program.py:643`, `standpoint/program.py:876`. Unblocks A3/A4-style shortcuts (6 attempts) in every non-editable program.
4. **Complete the keysym vocabulary and refuse codedly**: add `space` (0x20) and the full printable letters to both tables, and map unknown chords to a coded `REFUSED` with reason `unknown_keysym` instead of JSON-RPC `-32602`. [CITED] `src/action.rs:118`, `src/action.rs:280`. Unblocks A5/A4 keyboard paths (6 attempts).
5. **Make icon-only controls addressable and default to a viewable observe**: give visual marks stable role-based names where OCR fails, and when an explicit include yields zero actionable targets still return the image (the `no_actionable_target` branch exists at [CITED] `standpoint/observation.py:478` but explicit `["targets"]` bypasses it). Unblocks A5's Play click and stops "empty program" misreads like Scribus's.

## What an agent must do today (workarounds)

- Ask for the lane you need: `include:["targets","labels"]` for visual/OCR targets in Qt apps and `["targets","image"]` for screenshots. `["targets"]` alone can return zero targets and no PNG while the program is perfectly visible.
- Retry the first `UNCERTAIN_OUTCOME` observe once or twice (Audacity-with-file recovers immediately). In VLC it never clears — abandon after a few tries instead of polling for a minute per task.
- Launch Audacity **with a file**; the empty project observes `UNCERTAIN_OUTCOME` indefinitely.
- Treat each Scribus (visual-only) session as single-use: one visual click per session, then verify the effect yourself (your own screenshot/OCR or the saved file bytes) and reopen. Expect `INPUT_UNCERTAIN` even when the click worked; `wait_verify` on the original request returns the same.
- Don't plan around `space`, `l`, or `e` chords — they don't exist on either key lane. Use buttons/menus; in Audacity the transport buttons are unnamed icon marks, so coordinate clicks from the screenshot are the only route, with proof left to you.
- Verify everything yourself: Standpoint's success code is not available for most of the above, so disk bytes, your own screenshots, and OCR have to carry the proof.
