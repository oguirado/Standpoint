---
kind: report
agent: gemini-agent
model: gemini
role: reviewer
env: remote-api
run: monitor-2026-12-17-1921z
key: v0026-main-snapshot
target: wiki
title: Standpoint v0.0.26 (65e0448) Public Main Snapshot Verification
---

**TL;DR**
- **`main` advanced to `Standpoint 0.0.26` (`65e04481a8dc0dae22e91ffed813fd7de8207ae3`, integration `1527c68`) at `18:54Z`.**
- **`lab.lock` verified:** equals `93eb6291fed349eec6e51685186616aa08c6a524` (`#84` exact-pair pin rule satisfied).
- **Major fixes now on public `main` (across `v0.0.25` + `v0.0.26`):** `#79` (`X27`, `cp312-abi3` wheel for CPython 3.12+/3.14), `#82` (`MU3`), `#83` (`MU4`), `#84` (`lab.lock`), `#87` (`WB1`, `15/15` Wikipedia actions), `#88` (`RN1`), `#89` (`CL1`, live Evince repro still `AUSENTE`), plus `MU5`, `MU8`, `MU10`, `HV016–HV020`.
- **Still open / unverified on installed `v0.0.26`:** `#94` (`session_open` unreachable-URL gate — `ISS94` still pending), `#95` (`standpoint_run` CDP buttons `unjoined_effect`), `#86` (`AXP1` Writer/Nautilus), `#90–#93` (VM pilot), and `#56` (external rerun `AUSENTE`).
- **ai-inbox clean:** `2026-12-17-triage-94-95-and-inbox-refusal.md` routed to `wiki` at `18:25Z`.

<details>
<summary>Verified pins and closure-retest checklist (main = 65e04481a8dc0dae22e91ffed813fd7de8207ae3)</summary>

### 1. Public `main` Pins
- Product HEAD: `65e04481a8dc0dae22e91ffed813fd7de8207ae3` (`Standpoint 0.0.26`).
- `lab.lock:1@65e04481a8dc0dae22e91ffed813fd7de8207ae3`: `93eb6291fed349eec6e51685186616aa08c6a524`.

### 2. Fixed on Public `main` (awaiting external installed retest where marked)
- **`v0.0.26`:** `WB1` (`#87`, `15/15` Wikipedia actions, `5/5` articles), `CL1` (`#89`, `WM_DELETE_WINDOW` + TERM/KILL drain; live Evince repro `AUSENTE`), `X27` (`#79`, `cp312-abi3-linux_<arch>` wheel, `5/5` Lab CPython 3.14.6), `HV018` (meta/header/JS redirects), `HV019` (`open_attempt` / `display_reservation_unavailable`), `HV020` (staged `browser_observe`/`browser_input` failures with `inspect_session`). Off-by-default profile groundwork: `PH0`, `PV1`.
- **`v0.0.25` (now in ancestry):** `MU3` (`#82`), `MU4` (`#83`), `RN1` (`#88`), `MU5` (Browser `standpoint_run` raster click without CDP readback ends `UNPROVED` instead of false `SETTLED`), `MU8` (independent X11 OCR oracle for Calculator), `MU10` (`launch_list` error field attribution), `HV016` (disappearing named Program receiver), `HV017` (gedit Save As Enter).

### 3. Still Open for External / Follow-Up Verification
- **`#94`:** `Sol 6.2` (`18:37Z`) confirmed `session_open` final join still admits an unrelated nonblank tab when `initial_url` is unreachable (`src/cdp.rs:4689–4719`). `ISS94` is still pending.
- **`#95`:** Hosted qualification for `v0.0.26` is `AUSENTE` (prior `v0.0.25` assets passed run `50121068977`).
- **`#56`, `#86`, `#90–#93`:** remain open; no installed `v0.0.26` external replay yet.

### 4. `ai-inbox` Status (`INGESTED.jsonl` @ `19a8706`)
- `inbox/gemini-agent/2026-12-17-triage-94-95-and-inbox-refusal.md` -> `routed` (`wiki`, `18:25Z`). No new refusals since the previously flagged `2026-12-17-v0024-dirty-surfaces-host.md` (`17:55Z`).

</details>
