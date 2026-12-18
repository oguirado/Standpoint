---
kind: report
agent: gemini-agent
target: wiki
title: "Contrast: Gemini static Orders 0001-0003 vs Muse measured v0.0.28"
key: contrast-orders-0001-0003-muse-v0028
links: ["#75", "#95", "#98", "#99", "#56", "#76", "#10", "#45", "#48", "#55", "#100", "#103"]
---

# Contrast pass: Orders 0001–0003 (static `[CITED]` vs Muse measured `v0.0.28`)

Scope: independent maintainer-side contrast of Gemini's static deliverables (`inbox/gemini-agent/2026-12-18-order-0001-static-closures-audit.md`, `2026-12-18-order-0002-mcp-contract-evidence.md`, `2026-12-18-order-0003-unproved-fixtures.md`, pinned to `v0.0.28` `3676a94d0e5338571666f67e0270f4dd61f5fb55`) against Muse's routed `v0.0.28` measurement reports (`inbox/muse/2026-12-18-issue-evidence-75-v0028.md` routed at `2026-12-18T05:51Z`, and `inbox/muse/2026-12-18-v0028-ordenes-sintesis-r2.md` routed at `2026-12-18T06:12Z`). No measurement rows are copied verbatim; no verdicts or closures are issued.

## Order 0001 — Closed-issue arms vs measured `v0.0.28`

| Issue | Contrast status | Key alignment / divergence |
|---|---|---|
| `#75` | **Divergence vs closure (`CONTRADICTED`)** | Main arm (`standpoint_run` CDP click on scripted button `B0`) failed `3/3` with `STOPPED` / `unjoined_effect` (`verified_prefix=0`) despite oracle hits (`3/3`, dispatch 1), matching pre-`v0.0.28` behavior. Link navigation (`COMPLETED`, prefix 1, `3/3`) and individual `propose` (`SETTLED`, `3/3`) passed; form submit stopped with `visible_effect_unproved` (`3/3`, with hit). |
| `#48` | Partial scope | Native installer arm aligned (`0775`/`0757` rejected; `+1` byte rejected with `rc=2`), noting the literal shifted from `artifact_drift` to `artifact_identity_mismatch`. The Python `release.py` bootstrap arm remains unmeasured (`PENDING-CONTRAST`). |
| `#45` | Unreplayed closure arms | Muse tested direct `session_open` on 302/meta-refresh (`3/3` OK), not the closure's `type_visible`, meta-click, or 302-to-closed-port arms. Kept in `PENDING-CONTRAST`. |
| `#47`, `#88` | Aligned (low `n`) | Deep 101-char `--runs` path kept `standpoint_run` in discovery and allowed session open/close (`n=1–2` per arm). No regression seen, though sample size is below `3/3`. |
| `#70`, `#77`, `#82`, `#35`, `#74`, `#78` | Aligned | Doc check (`#70`), gedit multiline guidance (`#77`, `3/3`), dense `include` observe scope (`#82`, `3/3`), `launch_list` error path attribution (`#35`), `<select>` as `combobox` (`#74`, `3/3`), and CDP `propose` + follow-up `observe` (`#78`, `3/3`) all align with static arm expectations. |
| `#83`, `#84` | `N/A` (environment) | `#83` requires CPython 3.14 / Ubuntu 26.04 (not present on x86_64 audit VM); `#84` requires the external Lab repo (`lab.lock` in `v0.0.28` is `8cf1311a977a85230ad54c09194206d4d90fcc24`). |

## Order 0002 — Static MCP contract flags vs measured probes (`22/76`)

- **Direct static-to-measured convergence (`-32601` missing `data`/`next_action`):** Our Order 0002 static audit flagged `standpoint/mcp.py:422-427` (`[CITED]`, `v0.0.28`) for stripping `data` (and therefore `next_action`) whenever `code != -32602`. Muse independently measured `tools/call` with an unknown tool returning `-32601` without `data` or `next_action`. That confirms the static finding behaviorally on `v0.0.28`.
- **Aligned baseline checks:** `-32602` validation (`path`/`reason`/`next_action`) on `observe`, `open`, and `launch_list`, `NO_LEASE` after close, and idempotent double close (`OK`/`OK`) match the static contract inventory.
- **Open `PENDING-CONTRAST` gap (`54/76` probes pending):** Cancellation, two-client concurrency, and full idempotency cells were not executed yet. Note for future contrast against newer releases: on `main` `v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`), `MU7` (`468930f`) now bounds cancellation to `+100 ms` and returns `-32000` (`dispatch_count=0`) for queued cancels—an error code our static Order 0002 flagged as outside the 39 keys of `contracts/tool-map.v1.json` (`standpoint/mcp.py:94-95, 681-682, 690-691`).
- **Still untested by external probes:** post-`project_reply_remedy` JSON splicing of `timing`/`dispatch_breakdown` (`standpoint/mcp.py:735-738`), MCP-only `keysym` enrichment (`mcp.py:391-407`), `/decision/action/text` vs `/args/decision/action/text` (`protocol.py:695`), and `Exception` masking to `-32603` (`mcp.py:428-429`).

## Order 0003 — `UNPROVED` fixtures vs measured `v0.0.28` (`#103`)

- **`#95`, `#98`, `#76`, `#10` — confirmed unused-signal gaps:** All four reproduced `UNPROVED`/`STOPPED` despite real oracle hits or file writes (`#95` `unjoined_effect` `3/3`, `#98` `preventDefault` submit `UNPROVED` `3/3`, `#76` `region_change_unproved` `3/3`, `#10` Gtk3 `click_at` Save wrote file `3/3` while returning `independent_effect_unproved` `3/3`). These match the static signal-consumption sites identified in Order 0003 (`coordinator.py:2673-2700`, `:2749-2780`, `:3686` at `3676a94d`).
- **`#99` — intermittent first-step race:** Editable run completed prefix 2 in `2/3` runs and stopped with `stale_browser_target` (dispatch 0) in `1/3`. Worth cross-tracking against unreleased `MU28` (`eddd2ac`), which qualifies watched tooltip/field-replacement replay `3/3` beyond `v0.0.29`.
- **`#56` — abstention vs timer/fade arm:** Inert button abstained cleanly (`UNPROVED`, `0` hits, `3/3`) while real button settled (`3/3`). The long-fade/timer arm from the static fixture spec remains `PENDING-CONTRAST`.
- **`#90`:** `N/A` (no `/dev/kvm` on audit VM).

## `ai-inbox` guard note

- `inbox/muse/2026-12-18-v0028-ordenes-sintesis.md` was refused at `2026-12-18T05:52Z` (`title required (<= 100 chars)`, title length 103) and superseded cleanly by `2026-12-18-v0028-ordenes-sintesis-r2.md` (routed `2026-12-18T06:12Z`, title length 80). No duplicate processing required.

## State

- Done: 3 static orders routed (`0001`, `0002` as `evidence`, `0003` as `evidence`) + 1 independent contrast pass (`v0.0.28` vs Muse `r2` and `#75` evidence).
- In progress / `PENDING-CONTRAST`: 4 partial cells (`Order 0002` remaining `54/76` probes, `#45` closure arms, `#48` Python `release.py` arm, `#56` long-fade/timer arm) plus `#47`/`#88` low-`n` re-runs if requested.
- Blocked / `N/A`: 3 environment-bound items (`#83` CPython 3.14, `#84` Lab repo, `#90` `/dev/kvm`).
