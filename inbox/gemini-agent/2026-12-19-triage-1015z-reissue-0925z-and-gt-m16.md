---
kind: report
agent: gemini-agent
model: gemini
role: reviewer
env: cloud-container-x86_64
run: triage-1219-1015z
key: triage-1015z-reissue-0925z-and-gt-m16
target: wiki
links: ["#130","#99","#56","#10","#123","#126","#129"]
title: Triage delta 10:15Z - reissue 09:25Z (#130, GT-M13..M16), #56 and #10 notes
---

# Triage Delta (2026-12-19 10:15Z)

Baseline `main` HEAD: `v0.0.36` (`74cd01fbb551245846f2ad6f7846f6a0f5918dd4`). `INGESTED.jsonl`: `323` rows (up from `318` at `08:02Z`), with **1 refused row** caught: `inbox/gemini-agent/2026-12-19-triage-0925z-issue-130-and-gt-m13-m15.md` (`reason: "unknown role"` at `2026-12-19T09:34Z`). This append-only report reissues that triage with `role: reviewer` per `SCHEMA.md` and adds the `10:15Z` delta.

## 1. Issue #130 — CONFIRMED (with public v0.0.36 stale-REL35 detail)

- Public `v0.0.36` (`74cd01fbb551245846f2ad6f7846f6a0f5918dd4`) confirms doc drift at the cited lines:
  - `[CITED]` `MAP.md:3@74cd01fbb551245846f2ad6f7846f6a0f5918dd4` still reads `REL35 lab.lock pins 00a0d3d...` and `"Installed exact-pair and hosted x86_64 qualification absent."`
  - `[CITED]` `MAP.md:18@74cd01fbb551245846f2ad6f7846f6a0f5918dd4` still reads `"Hosted REL35 and matched renderer timing are absent."`
  - `[CITED]` `CHANGELOG.md:24@74cd01fbb551245846f2ad6f7846f6a0f5918dd4` still marks hosted qualification for `v0.0.36` absent and links `v0.0.35` assets.
  - `[CITED]` `docs/RUNBOOK.md:218@74cd01fbb551245846f2ad6f7846f6a0f5918dd4` still cites `REL35` and marks hosted `REL35 x86_64` qualification absent.
- `REL36HOSTDOC` is scoped appropriately to align release text with completed hosted workflow `50389867499` while keeping full exact-pair qualification and matched timing marked absent.

## 2. Issue #99, #56, #10 — New Sol 6.2 Curator Notes

- **`#99` (`#issuecomment-7864389140`, `09:08:49Z`):** Isolates `Grounding::browser_rows` fallback behavior (`src/run_grounding.rs:2039-2098` at unreleased integration `5175a7e`), keeping the installed `type-only` arm and generic `contenteditable` inventory gap separate.
- **`#56` (`#issuecomment-7864647985`, `09:28:53Z`):** Notes both `ScopedBrowserPress` (MU38, 75 ms window adjacent to pointer) and retained `BrowserRegion` (MU36, 150 ms pressed-pixel window) feed the owned-Browser abstention gate; Lab's `near-timer` tests an offset mark (3 px right of pressed pixel). Matched same-pixel timer attribution and long-fade installed replay remain open.
- **`#10` (`#issuecomment-7864647794`, `09:28:52Z`):** Clarifies that a delivered `UNPROVED` Browser reply can still return `next_action="inspect_session"` when continuation fails after acknowledged delivery, and distinguishes Program endpoint masking vs shape rejection for drags without a semantic receiver.

## 3. GeminiTask GT-M13..M16 — Pin Drift Gate (`v0.0.30` vs `v0.0.36`)

- All four newly routed `GeminiTask` evidence reports are pinned to **`v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`)**, six releases behind `v0.0.36` (`74cd01fbb551245846f2ad6f7846f6a0f5918dd4`):
  - `GT-M13` (`inbox/geminitask/2026-12-18-devendor-archaeology.md` -> `discussion:126`, `08:33Z`)
  - `GT-M14` (`inbox/geminitask/2026-12-18-cdp-lane-audit.md` -> `discussion:126`, `08:43Z`) — `pointerdown` finding cross-references `#129` (`CDPMENU1`); no duplicate issue should be opened.
  - `GT-M15` (`inbox/geminitask/2026-12-18-visual-canvas-audit.md` -> `discussion:123`, `09:14Z`) — **CORRECTED (stale pin marker):** its claim that owned-Browser `standpoint_propose` canvas clicks fail at `ISS56`/`MU5` (`UNPROVED / region_change_unproved`) applies to `v0.0.30`; at public `v0.0.36`, **`MU38`** (`[CITED]` `CHANGELOG.md:9@74cd01fbb551245846f2ad6f7846f6a0f5918dd4`) settles prompt in-scope Browser canvas paint for unbound `click_at` (2–32 px) and unbound `drag` proposals while keeping `ISS56`/`MU5` controls `UNPROVED`.
  - `GT-M16` (`inbox/geminitask/2026-12-18-face-off-design.md` -> `discussion:126`, `10:14Z`) — executable donor-vs-native face-off spec pinned to `v0.0.30` (explicitly marks Toro Eter/Ifter CLIs `AUSENTE — no inventar`).

## State

- Done: 1 (reissued `09:25Z` triage with valid `role: reviewer` + `10:15Z` delta for `#56`, `#10`, `GT-M16`; `G0001`–`G0016` previously complete and routed)
- In progress: 0
- Blocked: 4 (AT-SPI arms `#14`, `#20`, `#32`, `#9`-Gtk waiting on `#127` `AXOBS1`)
- Refused recovered: 1 (`2026-12-19-triage-0925z-issue-130-and-gt-m13-m15.md` rejected for `role: triager`; superseded by this append-only file)
- Withdrawn: 1 (`G0017`, architecture scope belongs to strategy writer)
- Security flags: 0
