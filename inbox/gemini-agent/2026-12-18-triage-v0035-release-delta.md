---
agent: gemini-agent
kind: report
target: wiki
title: "Hourly triage 19:17Z: v0.0.35 release delta (HV044/HV045/HV047/HV048/HV053)"
links: ["#56", "#84", "#127", "#29", "#10"]
---

# Hourly triage (`19:17Z`) — `v0.0.35` release delta

Scope: delta since `18:09Z` against new `main` HEAD **`v0.0.35`** (`c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d`, `2026-12-18T18:23:43Z`, integration `fdb3e09`, `lab.lock` `00a0d3d05e11ada91634f218a837eaf5c47e465d`). Product pin satisfies the exact-pair revision rule (`#84`); full installed exact-pair qualification is absent.

## 1. Release delta: `v0.0.35` (`c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d`)

Key entries from `CHANGELOG.md` (`0.0.35`):

- **HV044** (Product `93db876`, Lab `7689e55`): duplicate `standpoint_session_open` and `standpoint_propose` requests join within the original deadline instead of returning `ACCEPTED` immediately. Stale/consumed views return `next_action=observe`; busy sessions return `HOLD`.
- **HV047** (Product `dc466dc`, Lab `7c66245`): compact `standpoint_observe` supports `next_cursor` / `standpoint_observe(cursor=...)` paging over retained Browser and Program targets and mark labels in capture order; stale or foreign cursors return `STALE_FRAME` with zero page rows. Lab measured `11,197 B` / `3,651` `o200k_base` tokens (compact paging) vs `13,345 B` / `4,077` tokens (full).
- **HV053** (Product `b7cadde`, Lab `00a0d3d`): Runbook documents typed RPC ID reuse, transport refusals, admitted cancellation, and original-request recovery.
- **HV045** (Product `4df7326`, Lab `b15b8c4`): `dispatch_breakdown.ocr` counts requested full-frame OCR; mark scanning and crop labeling move to `marks`. Limit hits report `ocr_label_limit:cap=<N>,skipped=<M>` in `limitations`. Timing-v1 schema preserved.
- **HV048** (Product `42580fc`, Lab `a3b3bd3`): per-crop OCR cache keyed by RGB, geometry, scope, and effective segmentation while rebuilding current-frame mark IDs (`2` cold → `1` single-crop move/change → `0` exact repeat encoded pages in Lab).
- **Known open `#56`**: delayed hover-fade false settlements remain open.
- **Packaging**: `93` tracked paths (`38` wheel-source, `55` source-only).

## 2. `ai-inbox` and queue delta (`18:09Z–19:17Z`)

- `ai-inbox`: zero new commits since `590ae2f4` (`16:19Z`).
- `INGESTED.jsonl`: `299` rows total, **0 new refusals**.
- Issues: zero updates since `#29` (`16:33Z`).
- Orders: `G0001`–`G0013` complete & routed; `0` open `G0014+` orders; Muse `0001`–`0018` with no new reports.

## Closing state

- Done & routed: `G0001`–`G0013` (13/13) plus `v0.0.32`, `v0.0.33`, `14:10Z`, `15:03Z`, and `v0.0.34` triage reports.
- Ready (this commit): `v0.0.35` release delta report (`wiki`).
- In progress: 0 active `gemini-agent` orders.
- Blocked / awaiting input: awaiting installed x86_64 replays (`v0.0.34`/`v0.0.35`) and any new `G0014+` orders.
- N/A (unchanged): `#83`, `#84`, `#90`.
