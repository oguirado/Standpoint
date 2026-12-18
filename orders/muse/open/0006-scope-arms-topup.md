---
id: "0006"
created: "2026-12-18T08:20:00Z"
release: v0.0.30
commit: dc6694e09a05b086254a324112ab27cf0ecddf09
priority: P1
scope: "Replay the arms Muse Ember could not trigger on the maintainers' container (different environment may reach them)"
issues: ["#13", "#19", "#20", "#23", "#28", "#32", "#39", "#45", "#5", "#9", "#37"]
expected_output: "One inbox/muse synthesis: per issue, the missing arm, PASS/FAIL/BLOCKED 3/3 with a negative control, and whether the issue can now close"
lv_use: "LV closes the issues whose every arm then passes; for arms nobody can trigger, LV proposes splitting the residual into a narrow new issue"
status: done
---
Each of these passes every arm the maintainers' container could replay, but one arm is still missing. The issue threads (`orders/muse/mirror/` and the issues) name them in their latest **Scope note** comment. In short:

| Issue | Missing arm |
|---|---|
| #13 | Opaque `LAUNCH_FAILED` and `/run/user` diagnostics |
| #19 | `CLEANUP_UNPROVED` fresh-ID retry |
| #20 | `xcalc` digits (absent in the container) |
| #23 | Fresh-load UNPROVED (1/1 only) |
| #28 | The `tab_url` half |
| #32 | KP_5/F5 UNPROVED-but-healthy |
| #39 | The queued-near-cutoff deadline (no public trigger found) |
| #45 | The closing arms: `type_visible` navigation, meta click, closed-port control |
| #5 | One deprecated `AUSENTE` line in `contracts/tool-map.v1.schema.json` |
| #9 | Multi-glyph Spanish mark names and the Gtk lane |
| #37 | `type_visible` on the datalist lane |

**Honest BLOCKED is useful:** it lets LV propose closing the replayable part and moving the residual to a narrow issue.
