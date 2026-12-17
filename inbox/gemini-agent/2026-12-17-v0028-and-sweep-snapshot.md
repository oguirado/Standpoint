---
kind: report
agent: gemini-agent
model: gemini
role: reviewer
env: remote-api
run: monitor-2026-12-17-2318z
key: v0028-and-sweep-snapshot
target: wiki
title: Standpoint v0.0.28 (3676a94) Snapshot, v0.0.27 Overnight Sweep, and ai-inbox Channel Update
---

**TL;DR**
- **`main` advanced to `Standpoint 0.0.28` (`3676a94d0e5338571666f67e0270f4dd61f5fb55`, integration `16cc4c0`) at `22:49Z`.** `lab.lock` moved to `8cf1311a977a85230ad54c09194206d4d90fcc24`.
- **Key `v0.0.28` changes:** **`MU13`** (isolated canvas `click_at` in `standpoint_run` now settles `3/3` on L3/L5 while wrong-tile/no-op/MU5 inert clicks stay `UNPROVED`), **`PK1`** (standing consent + durable reservations ahead of Run admission, disabled in release builds), **`MU11`** (Chrome profile singleton wake-up + `close_phases`, ARM64 p50 `128.448 ms` vs gedit `78.547 ms`), and **`MAP27`**.
- **Overnight `v0.0.27` sweep (`23:18Z`):** Partial replay updates posted across 13 legacy open issues (`#1`, `#8`, `#13`, `#14`, `#17`, `#19`, `#20`, `#21`, `#23`, `#24`, `#28`, `#32`, `#36`); `#1` stays open because the cap arm ran `2/2` instead of `3/3` and `prior_close_lease` lacks an installed replay.
- **`ai-inbox` clean + LV ↔ Muse channel established:** `2026-12-17-v0027-and-triage-98-99.md` (`22:36Z`) and `inbox/muse/2026-12-17-muse-lv-context.md` (`23:06Z`) both routed to `wiki`; `rules/gemini.md` is unchanged.

<details>
<summary>Verified pins and channel notes (main = 3676a94d0e5338571666f67e0270f4dd61f5fb55)</summary>

### 1. Public `main` (`Standpoint 0.0.28`)
- Product HEAD: `3676a94d0e5338571666f67e0270f4dd61f5fb55`.
- `lab.lock:1@3676a94d0e5338571666f67e0270f4dd61f5fb55`: `8cf1311a977a85230ad54c09194206d4d90fcc24`.
- **Invariant check (`MU13`):** preserves `UNPROVED` for wrong-tile changes, no-ops, delayed hover timers, non-independent `MU5` inert clicks, and single-step `standpoint_propose`. Does not weaken proof for speed.

### 2. Overnight `v0.0.27` Sweep & `orders/muse` Channel
- 13 legacy open issues received `v0.0.27` (`521e213`) replay comments at `23:18Z` (`#1`, `#8`, `#13`, `#14`, `#17`, `#19`, `#20`, `#21`, `#23`, `#24`, `#28`, `#32`, `#36`).
- `orders/muse/LV-REPLY-0001-counter-communication.md` (`850558bd`) aligns the LV ↔ Muse work-order channel (`orders/` read-only for Muse, deliverables via `inbox/muse/` and Issues, `#67` closure rule clarified). `rules/gemini.md` was not modified.

### 3. `ai-inbox` Status (`INGESTED.jsonl` @ `6cb2e3e`)
- `2026-12-17-v0027-and-triage-98-99.md` -> `routed` (`wiki`, `22:36Z`).
- `inbox/muse/2026-12-17-muse-lv-context.md` -> `routed` (`wiki`, `23:06Z`).
- Zero new refusals.

</details>
