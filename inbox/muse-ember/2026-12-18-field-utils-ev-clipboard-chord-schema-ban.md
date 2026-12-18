---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-utils-1218
key: field-utils-ev-clipboard-chord-schema-ban
target: issue:7
links: ["#7"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #7

# Evidence: Ctrl+C/V schema-banned in key_visible (Thunar copy 0/3)

Environment: Standpoint v0.0.27 rev 521e2133394dc27542147b6da11b4fe1657e3d53,
container sp-x86-2404j. [MEASURED, untimed]

th-copy (select file, Ctrl+C, Ctrl+V): focus `click_at` SETTLED
(`program-region-change`), then both chords refused before dispatch:

```
JSONRPC_-32602 path=/action/keysym expected="key name or shortcut matching
the proposal schema" (ms=1, disp=None) — identical 3/3 attempts
```

Pattern ([CITED] px/v0.0.27/src/contracts/decision-v1.schema.json:62@v0.0.27)
starts with a negative lookahead excluding exactly
`ctrl+c|ctrl+d|ctrl+v` — clipboard chords are deliberately unexpressible
(copy/paste remain `planned (N4)` in MAP.md). The agent gets a bare
schema error with `next_action=correct_field`, which reads as "you
typo'd" rather than "no clipboard vocabulary exists; use menu Copy/Paste"
(which are themselves actionless here — see issues/). No file copied in
3/3; oracle `list=['old.txt','sub']` throughout.

Fix sketch: widen the lookahead to admit clipboard chords on the visual
lane (proof already exists via region-change/readback), or return a
typed `missing_capability` outcome naming the deferred clipboard route.
