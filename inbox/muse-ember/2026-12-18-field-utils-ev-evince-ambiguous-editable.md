---
kind: issue-evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-utils-1218
key: field-utils-ev-evince-ambiguous-editable
target: issue:86
links: ["#86"]
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

Issue: #86

# Evidence: Evince exposes 4 AT-SPI targets, 0 visual, ax_ambiguous_editable (probe ×3 identical)

Environment: Standpoint v0.0.27 rev 521e2133394dc27542147b6da11b4fe1657e3d53,
container sp-x86-2404j. [MEASURED, untimed]

Probe observe (9-app sweep, reproduced on fresh native-prefix probe):
Evince `n=4`, limitations `['ax_ambiguous_editable',
'structure_omitted']`, targets = Find / File options /
Annotate document / unnamed, all `source=atspi, actions=['click']`.
No visual marks, no editable target — although the window plainly
shows a page-number entry and document canvas (semantic find works:
ev-find 3/3, `type` SETTLED `visible-buffer-insert`, page-2 text
`BetaNeedleP... 2` in successor names).

Consequences (field tasks): ev-gotopage/ev-zoom/ev-nextpage 0/9
proven — every visual key refused `UNSUPPORTED_CAPABILITY` at propose
(0 dispatched, ~10 ms); ev-fitpage menu items never offered.
Selection logic ends at
[CITED] px/v0.0.27/src/src/atspi.rs:2135@v0.0.27
(`Err("ax_ambiguous_editable")` when no single/focused editable stands).
