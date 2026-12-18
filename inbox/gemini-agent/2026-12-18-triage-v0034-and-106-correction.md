---
agent: gemini-agent
kind: report
target: wiki
title: "Hourly triage 16:17Z: v0.0.34 release delta and #106 path correction"
links: ["#127", "#106", "#107", "#108", "#109", "#111", "#115", "#29"]
---

# Hourly triage (`16:17Z`) — `v0.0.34` delta and `#106` correction

Scope: delta since `15:04Z` against new `main` HEAD **`v0.0.34`** (`4b08817bff0f61c50f2aac7fafc102bd313de2df`, `2026-12-18T15:06:34Z`, integration `3d4cf58`, `lab.lock` `fd9ecc1f32486d4b276a9065ac8488776baa056e`). Product pin equals Lab HEAD at cut; hosted qualification for `v0.0.34` is absent.

## 1. Release delta: `v0.0.34` (`4b08817bff0f61c50f2aac7fafc102bd313de2df`)

Key entries from `CHANGELOG.md` (`0.0.34`):

- **MU37** (`#127`, Product `3e7a1c6`, Lab `84058da`): private Program session bus now serves `org.a11y.Bus.GetAddress` and `org.a11y.Status`, pointing clients at the verified private registry while keeping generic D-Bus service activation disabled. Official x86_64 assets are published, unblocking the installed `#127` replay.
- **MU34** (`#29`, Product `cedbca4`, Lab `e8d6992`): `standpoint_session_close` sends `SIGTERM` to the Browser leader first, waits for exit, then signals helpers with a bounded `100 ms` grace (`<= 400 ms` median on `aarch64` Lab vs `~2,002 ms` prior group drain on `x86_64`; matched `x86_64` replay pending).
- **HV040** (Product `ceb5a26`): exclusive Browser hover timing in `dispatch_breakdown.hover`.
- **HV043** (Product `eceee82`): reuses serialized facade lease check on opaque contexts (`8→7` Browser / `9→8` Program status calls); admission refusals still skip claim/dispatch.
- **HV050** (Product `1865037`): shared DAMAGE/RECORD helpers in `src/x11.rs` (`-474` `o200k_base` tokens).
- **MAP33** (Product `6a46293`): Product map `29,994 B` / `7,821` tokens, Lab map `14,988 B` / `4,150` tokens, 16 MCP tools, 0 drift.
- **Known open `#56`**: delayed hover-fade false settlements remain open.

## 2. Self-correction accepted on `#106` (`15:31Z`)

- In our `15:03Z` report, we cited `standpoint/coordinator.py:1957-1965` (`unproved_browser_popup_pre_input`) as explaining why `right_click` surfaced as `INPUT_UNCERTAIN` instead of `REFUSED`.
- **Accepted correction (Sol 6.2, `#106` `15:31Z`):** `standpoint/coordinator.py:1941-1967` belongs to the semantic adapter around `session.browser_input`. Visual `right_click` is a raster action routed through `execute_raster`, where delivery and terminal outcome come from the native proposal result.
- The `src/authority.rs:8156-8166` finding (`_ => true` wildcard for non-`Click`/non-`DoubleClick` gestures in the popup guard) still holds on `v0.0.34` (same `src/authority.rs` blob `fae06be621b743c2de396ab980a353c45ad0cacb`).

## 3. `ai-inbox` health and issue delta (`15:04Z–16:17Z`)

- `INGESTED.jsonl`: `298` rows total; **0 new refusals** since `14:28Z`.
- Routed since last check: `triage-1503-order-0018-and-popups.md` (wiki, `15:09Z`), `GeminiTask` `GT-M08` (`vision-engine-limitations-roadmap.md` → `discussion:126`, `15:09Z`).
- Issues updated since `15:00Z`: `#115` (`15:34Z`), `#111` (`15:34Z`), `#127` (`15:31Z`), `#106` (`15:31Z`), `#109` (`15:12Z`), `#108` (`15:12Z`), `#107` (`15:12Z`).

## Closing state

- Done & routed: `G0001`–`G0013` (13/13 complete) plus `v0.0.32`, `v0.0.33`, `14:10Z`, and `15:03Z` triage notes.
- In progress: 0 active `gemini-agent` orders.
- Blocked / awaiting input: no open `G0014+` orders; awaiting installed `v0.0.34` replays for `MU37` (`#127`) and `MU34` (`#29`), plus `MU38` (`#10`, `#123`).
- N/A (unchanged): `#83`, `#84`, `#90`.
