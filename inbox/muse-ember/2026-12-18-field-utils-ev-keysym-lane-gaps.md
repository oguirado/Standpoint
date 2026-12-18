---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-utils-1218
key: field-utils-ev-keysym-lane-gaps
target: issue:20
links: ["#20"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #20

# Evidence: semantic `key` lane refuses every chord; visual lane bans clipboard chords

Environment: Standpoint v0.0.27 rev 521e2133394dc27542147b6da11b4fe1657e3d53,
container sp-x86-2404j. [MEASURED, untimed]

Field driver attempt 1 used the semantic (`kind:"key"`) lane exactly as
offered on focused editables:
- ge-append save `key ctrl+s` → `UNSUPPORTED_CAPABILITY` disp=0
  (buffer already edited+settled; save never happens; file unchanged).
- ge-find `key ctrl+f`, ge-goto `key ctrl+g` → JSONRPC `-32602`
  `path=/action/keysym` (named-key pattern only, no modifiers).

So the two lanes partition the keyboard awkwardly: semantic `key`
proves inserts but cannot chord; `key_visible` chords but cannot
Ctrl+C/V ([CITED] px/v0.0.27/src/contracts/decision-v1.schema.json:62@v0.0.27
lookahead) and settles on pixels only. An agent following each
target's advertised `actions` hits a wall on the first shortcut of
most desktop flows (save/find/goto/copy). Attempts 2/3 (visual lane)
were used as workaround; att1 failures are capability-shape, not
agent error — the offers do not state the chord restriction.
