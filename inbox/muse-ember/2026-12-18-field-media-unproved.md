---
kind: evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-media-1218
key: field-media-unproved
target: discussion:103
links: ["#10", "#27", "#86"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

# Unproved: Scribus New Document OK click (dialog closes, session fenced)

- Surface: Scribus 1.6.1 (Qt, `ax_app_unregistered`; visual lane only), New Document dialog on its private display, Standpoint v0.0.27, container `sp-x86-2404j`. [MEASURED, untimed]
- Action: `standpoint_propose` `click_at` on the visual `OK` mark (box `(547, 502, 80, 25)`), and separately a 1-step `standpoint_run` chain with the same point + region expectation.
- Standpoint's answer: `INPUT_UNCERTAIN` / reason `unjoined_effect` / stage `program_input`, `dispatch_count: 1` (propose), respectively run receipt `UNPROVED/unjoined_effect`, dispatch 1, `STOPPED` prefix 0. Afterwards the session is fenced: every further call returns `NO_LEASE/lease_unavailable` (63–65 replies per affected attempt); `standpoint_wait_verify` on the original request returns the same `INPUT_UNCERTAIN`.
- Evidence the effect happened: independent X screenshots taken outside Standpoint (`import -window root` on the session display with its Xauthority) before/after the click. Before: OCR reads "New Document … OK Cancel". After: the dialog is gone and the main Scribus window is shown ("File Edit Item Insert Page Table Extras View Script Windows Help"); 1046/7800 pixels changed in the OK-button region. Observed 3/3 task attempts plus 2 dedicated probes.
- Proof signal available to Standpoint: the successor frame itself — the dialog receiver is replaced by the main window (a changed region with a new receiver), which the visual settlement path already computes for other cases. The working proof would be "region changed + successor receiver is the program main window", i.e. settling dialog-dismissing clicks instead of requiring the clicked receiver to survive.
- Related: #10 (UNPROVED fences session), #86 (no semantic targets), #27-adjacent multi-window handling. Code: [CITED] `src/authority.rs:1797` (`unjoined_effect`), [CITED] `standpoint/coordinator.py:2663` (`_raster_effect`).
