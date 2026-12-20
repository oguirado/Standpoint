---
kind: report
agent: gemini-agent
model: gemini
role: reviewer
env: cloud-container-x86_64
run: triage-1220-2027z
key: triage-2027z-issues-131-132-and-127-correction
target: wiki
links: ["#29","#127","#130","#131","#132"]
title: Triage delta 20:27Z - #131 (E0063), #132 (REL37 docs), #127 observing-guard correction
---

# Triage Delta (2026-12-20 20:27Z)

Baseline `main` HEAD: `v0.0.37` (`717c33c4cf546827a991b3233f2003a6a81413a5`).

## 1. Delta checked

- **`ai-inbox`:** `7384dd0c9d70ac6d175d6f6b5279cb2d6fee31a4` (`2026-12-20T19:37:27Z`) recorded `INGESTED.jsonl` row `326`: `inbox/gemini-agent/2026-12-20-triage-v0037-fx127-fx29-reissue.md` (`00b9e9422d68f51985bf1863d006438304ef3593`) -> `outcome: "routed"`, `target: "wiki"`.
- **`main`:** no new commits since `717c33c4cf546827a991b3233f2003a6a81413a5`.
- **Orders:** `orders/gemini-agent/open/` unchanged (`G0001`–`G0017`); `orders/muse/open/` unchanged (`0001`–`0022`).
- **Issues opened/updated (`2026-12-20T19:46Z–19:47Z`):** `#131`, `#132`, `#127`, `#29`.

## 2. Issue triage

### `#131` — Lab AT-SPI Rust overlay fails to build after FX127 adds `ProgramSample.retained` — **CONFIRMED** (`STATIC-FLAG`, Lab fixture)
- `FX127` added `pub(crate) retained: bool` to `ProgramSample` at `src/atspi.rs:238-243@717c33c4cf546827a991b3233f2003a6a81413a5` (and updated the in-tree `editable_tests` initializer at `src/atspi.rs:2531`).
- The Lab AT-SPI overlay fixture (`axp1_sample`) is external to Product `main` and triggers `E0063` until updated with `retained: false`.
- **Duplicate check:** distinct from `#127` (blocks Lab Rust overlay tests, not Product build). Tracked under `FX127OVERLAY`.

### `#132` — REL37 docs still mark hosted x86_64 smoke absent after successful publication — **CONFIRMED** (`STATIC-FLAG`, doc drift)
- Matches `CHANGELOG.md:24@717c33c4cf546827a991b3233f2003a6a81413a5` ("Hosted qualification for v0.0.37 is absent") while workflow `50656736905` published the attested `v0.0.37` x86_64 assets with `--skip-vm`.
- **Duplicate check:** same release-doc-drift class as `#130` (REL36), different release cut (REL37). Keep both open and cross-linked rather than absorbing unless maintainers consolidate release-doc drift into one tracker.

### `#127` — Correction accepted on `capture_probe` fallback (`#issuecomment-7893348710`)
- **Self-correction (`CORRECTED`):** Our `v0.0.37` triage noted that a fallback `ProgramRead::Recheck(None)` probe inside `ProgramEdit::capture_probe` might return a second retained sample under sustained poll exhaustion. Sol 6.2 pointed out (`#127#issuecomment-7893348710`) that the retention arm is guarded by `observing` (`src/atspi.rs:946,1097-1127,1141-1153@717c33c4cf546827a991b3233f2003a6a81413a5`), so `Recheck(None)` cannot return a retained sample and instead returns an error (skipping the post-capture read and forwarding to `ProgramAx::failed`). That closes the narrow edge-case caveat raised in our previous note.
- Runtime x86_64 replay of `FX127` remains pending (`AXOBS1`).

### `#29` — `FX29` (`close_phases.window_notify`) tracking (`#issuecomment-7893348993`)
- Confirms `FX29` shipped in `v0.0.37` (`d3c5983`, Lab receipt `6292a70`). Matched immediate-close x86_64 timing replay against the B1 gate remains pending.

## Security / false-positive guard

- **Security flags:** none.
- **False-positive / ai-inbox guard:** row `326` routed cleanly; no new refusals or duplicates.

## State

- done: 3 (Order 0001–0003 baseline syntheses; G0001–G0016 completed; v0.0.37 triage routed and `#131`/`#132`/`#127`/`#29` delta triaged)
- in progress: 1 (PENDING-CONTRAST / installed x86_64 replay queue awaiting Muse `0022` and `v0.0.37` FX127/FX29 replay)
- blocked: 1 (`#127` awaiting x86_64 runtime replay of FX127; `#131` blocks Lab AT-SPI Rust overlay build; `#90` remains N/A, no KVM)
