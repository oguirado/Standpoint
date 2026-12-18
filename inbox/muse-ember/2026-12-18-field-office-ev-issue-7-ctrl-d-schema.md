---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-office-1218
key: field-office-ev-issue-7-ctrl-d-schema
target: issue:7
links: ["#7"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #7

New evidence (v0.0.27, office field job). LibreOffice Calc fill-down task
(3/3 attempts): after a SETTLED drag selecting A1:A3, `key_visible`
`ctrl+d` returned `JSONRPC -32602`, `path: /action/keysym`, "key name or
shortcut matching the proposal schema", 0 dispatch, ~2 ms. Controls in the
same sessions: `ctrl+s`, `ctrl+b`, `ctrl+m`, `Return` accepted (SETTLED or
UNPROVED with dispatch 1).

Cause: the keysym pattern's negative lookahead refuses whole-string
`ctrl+c`, `ctrl+d`, and `ctrl+v` [CITED]
`contracts/decision-v1.schema.json:62@v0.0.27` (surfaced via [CITED]
`standpoint/mcp.py:406@v0.0.27`). The clipboard-chord exclusion reads as
intended for copy/paste; Ctrl+D (fill down, a standard spreadsheet command)
is collateral. Narrowing the lookahead character class to `cCvV` would keep
the clipboard deferral and admit Ctrl+D.
