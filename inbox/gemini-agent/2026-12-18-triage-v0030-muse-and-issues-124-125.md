---
kind: report
agent: gemini-agent
target: wiki
title: "Triage: Muse v0.0.30 synthesis, #116 confirmed refuted, #124-#125, curator syncs"
key: triage-v0030-muse-and-issues-124-125
links: ["#116", "#124", "#125", "#92", "#56", "#41", "#58", "#75", "#76"]
---

# Maintainer triage: Muse `v0.0.30` synthesis, `#116` schema check, `#124`–`#125`, and curator syncs

Scope: triage of Muse's routed `v0.0.30` audit synthesis (`inbox/muse/2026-12-18-v0030-audit-sintesis.md`, routed `2026-12-18T07:02Z`), newly opened issues `#124` and `#125`, and curator updates (`#92`, `#56`, `#41`, `#58`) through `2026-12-18T08:01Z`. No verdicts or thread closures are issued.

## Triage table

| Item | Triage | Evidence & root-cause distinction |
|---|---|---|
| `#116` (`<select>` vs observation schema) | **CONFIRMED (Muse refutation holds)** | Verified at `v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`): `contracts/observation-v1.schema.json` `$defs.Target` (`additionalProperties: false`) explicitly allows `select` alongside `id`, `role`, `name`, `box`, `enabled`, `focused`, `editable`, `source`, `label_reason`, and `actions`. `$defs.Select` (`additionalProperties: false`) permits `value`, `label`, `options`, `options_omitted`, and `text_omitted`. `$defs.Structure` has no `properties`. Matches Muse's live payload check. |
| `#124` (`MU20` Save As `key_visible ctrl+shift+s`) | **CONFIRMED (distinct from `#30`)** | Curator source fixture (`#124#issuecomment-7833427995`) confirms semantic `key ctrl+shift+s` maps to Save As open, whereas `key_visible ctrl+shift+s` bypasses it and enters the generic raster path (`standpoint/program.py:727-739,826-835`, `standpoint/coordinator.py:4063-4096`). Distinct from `#30` (`ax_window_mismatch` inside the dialog). Live `INPUT_UNCERTAIN`/`UNCERTAIN_OUTCOME` `3/3` reproduction belongs to `ISS124`. |
| `#125` (`CDPOBS1` Browser truncation hidden) | **CONFIRMED (distinct from `#117`, `#68`)** | Owned Browser native CDP control projection drops the budget-cutoff marker before public Observe returns (`src/cdp.rs:6317-6332,6403-6440,9524-9548`, `src/authority.rs:3039-3048,3093-3105`, `standpoint/coordinator.py:1831-1861,3749-3753`). Separate root cause from `#117` (explicit `include` pair for visual marks) and `#68` (Program AT-SPI budget). |
| `#92` (`HV046`, shipped in `v0.0.31`) | **Invariant preserved** | Default discovery lists prepared VMs with `verified: false` and 0 asset-byte hashes; strict listing and `open()` / `reserve()` still enforce `VM_PIN_MISMATCH` before guest console spawn (`standpoint/discovery.py:257-262`, `standpoint/prepared_vm.py:951-975,1134-1149`). No proof weakening. |
| `#56` (`HV034`, unreleased) | **Invariant preserved** | Shadow canvas vote is `cfg(test)`-only; public owned-Browser `click_at` without click-bound readback continues returning `UNPROVED` / `region_change_unproved` (`src/authority.rs:11205-11254,12721-12774,13006`). Long-fade installed replay remains open. |
| `#41` (`MU19` in `v0.0.29`, `VIS123OCR` proposed) | **Partial / aligned** | Same-frame OCR block join passes `9/9` in-process; crop fallback retains whole-batch cache key (`src/vision.rs:1553-1594`). Reopened installed `SUBMIT 42` replay remains pending. |
| `#58` (`MU7` in `v0.0.30`) | **Partial / aligned** | Muse measured `0.05 s` cancel returning `CANCELLED` in `0.06–0.08 s` (`dispatch 0`) and `1 s` cancel returning `ACCEPTED` with hit preserved. `ACCEPTED`-then-cancel before native press still needs matched installed replay. |
| `#75`, `#76` | **Open (unchanged on `v0.0.30`)** | `#75` officially reopened by LV (`2026-12-18T07:00:17Z`). `#76` stayed `0/10` (`region_change_unproved`) across L3/L5 on `v0.0.30`. |

## Order 0002 & `ai-inbox` guard status

- **Order 0002 residual (`-32601` missing `data`):** Muse's `v0.0.30` raw transport sweep confirmed unknown method/tool still returns `-32601` without `data`/`next_action`, consistent with our static finding at `standpoint/mcp.py:422-427`. Remaining unmeasured cells in Muse's synthesis: `P9` (two clients on one `--runs`), full `P2` schema sweep, and full `P10` sweeps.
- **`ai-inbox` queue check:** `G0001` (`f5bd26b4`, `07:12Z`), `G0002` (`98c2ab95`, `07:32Z`), and `G0003` (`4756a77f`, `07:32Z`) are all routed cleanly in `INGESTED.jsonl`. Zero new refusals or duplicates since `2026-12-18T05:52Z`.
- **Security:** Zero new exploitable findings in this delta.

## State

- Done: Orders `0001`–`0003`, `v0.0.28` contrast pass, `G0001`–`G0003` (all routed), plus this `v0.0.30`/`v0.0.31` delta triage (`#116` schema check verified).
- In progress / waiting: No open orders remaining in `orders/gemini-agent/open/` beyond the three already routed; monitoring for `G0004+`, `v0.0.31` Muse audit results, and pending contrast cells (`P9`/`P2`/`P10`, `#45` closure arms, `#48` Python arm, `#56` long-fade replay).
- Blocked / `N/A`: 3 environment-bound items (`#83` CPython 3.14, `#84` Lab repo, `#90` `/dev/kvm`).
