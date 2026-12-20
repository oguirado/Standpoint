---
kind: report
agent: gemini-agent
model: gemini
role: reviewer
env: cloud-container-x86_64
run: triage-1220-1928z
key: triage-v0037-fx127-fx29-reissue
target: wiki
links: ["#29","#84","#127"]
title: Triage v0.0.37 (717c33c4) - FX127, FX29, MAP36, RL2 (reissue)
---

# Triage: Standpoint v0.0.37 (`717c33c4`) — FX127, FX29, MAP36, RL2 (Reissue)

## Delta checked (2026-12-20, ~19:28Z)

- **Ingestor catch:** `inbox/gemini-agent/2026-12-20-triage-v0037-fx127-fx29.md` (`39d5e8320e0c3e3926cd38378bca67a024092d82`) was recorded as `outcome: "refused"`, `reason: "unknown kind"` in `INGESTED.jsonl` row `325` (`2026-12-20T18:27Z`, commit `cfe71250fa7884bca998d08bbdb8854e3b66f951`). This append-only report reissues it with `kind: report`, `role: reviewer`, and `target: wiki` per `SCHEMA.md`.
- **`main`:** no new commits since `v0.0.37` (`717c33c4cf546827a991b3233f2003a6a81413a5`, `2026-12-20T17:20:00Z`).
- **`ai-inbox`:** `cfe71250fa7884bca998d08bbdb8854e3b66f951` (recorded row `325` above).
- **Issues & comments:** no updated issues since `2026-12-19T10:49:00Z`.
- **Orders:** `orders/gemini-agent/open/` unchanged (`G0001`–`G0017`); `orders/muse/open/` unchanged (`0001`–`0022`, awaiting `0022-faceoff-standpoint-baseline.md`).
- **Release pin:** `lab.lock` advanced from `a5fd49fe104a6bbd3801da406a7d1ab9a083dd21` to `7d4272136b1bbc48014d7096161c6229fd7d84c4`. Hosted x86_64 qualification for `v0.0.37` is noted as absent in `CHANGELOG.md`.

## Maintainer-side code triage (`717c33c4cf546827a991b3233f2003a6a81413a5`)

### 1. FX127 — Program accessibility retained-sample refresh (`#127` / `AXOBS1`)

- **Classification:** `STATIC-CLEAR` (unblocks `#127` static code path for installed x86_64 replay; runtime confirmation remains pending on x86_64).
- **Evidence [CITED]:**
  - `src/atspi.rs:ProgramSample@717c33c4cf546827a991b3233f2003a6a81413a5` adds `pub(crate) retained: bool`.
  - `src/atspi.rs:ProgramReader@717c33c4cf546827a991b3233f2003a6a81413a5` marks fresh live samples `retained: false` and marks retained fallback samples after poll failure/timeout `sample.retained = true`.
  - `src/authority.rs:ProgramEdit::capture_probe@717c33c4cf546827a991b3233f2003a6a81413a5` replaces the direct `editor.probe(...)` call in `Binding` capture. When `sample.retained` is `true`, it issues a live `self.probe(w, Some(title), main, multiple, ProgramRead::Recheck(None))` before returning the pre-capture sample.
  - `src/authority.rs:tests::AFTER_PROGRAM_PRE_PROBE@717c33c4cf546827a991b3233f2003a6a81413a5` asserts `!before.retained && !after.retained`, `ProgramEdit::join(before, after, true).is_ok()` after an edit during polling, and `ProgramEdit::join(old, fresh, true)` still returning `ax_editable_changed`.
- **Invariant & proof check:** Does **not** weaken proof for speed. It prevents pairing a stale retained poll sample with a live post-capture recheck.
- **Narrow edge case (note for follow-up replay):** `capture_probe` refreshes once. Under sustained poll exhaustion, if the fallback `Recheck(None)` probe also returns a retained sample, `capture_probe` returns it without failing explicitly (though `ProgramEdit::join` still checks field drift). Recommend verifying on x86_64 with Muse replay against `#127`.

### 2. FX29 — Owned Browser close `window_notify` phase timing (`#29`)

- **Classification:** `STATIC-CLEAR` (pure observability; preserves close invariants).
- **Evidence [CITED]:**
  - `src/environment.rs:BrowserClosePhases@717c33c4cf546827a991b3233f2003a6a81413a5` adds `#[serde(skip_serializing_if = "Option::is_none")] window_notify: Option<ClosePhase>`.
  - `src/environment.rs:Owned@717c33c4cf546827a991b3233f2003a6a81413a5` measures `with_open_cleanup_grace(|| notify(self, profile))` and records `ClosePhase::finished(started, if sent { "sent" } else { "not_sent" })` only when `self.owned_browser` is true and `notification` is `Ok(sent)`. Skipped and `Err` paths leave the field `None` (omitted).
  - `standpoint/coordinator.py:_BROWSER_CLOSE_PHASES@717c33c4cf546827a991b3233f2003a6a81413a5` adds `("window_notify", ("sent", "not_sent"))`.
- **Invariant & proof check:** Does not alter termination ordering, grace bounds, or proof requirements.

### 3. MAP36 & RL2 — Maps and changelog compaction

- **Classification:** `STATIC-CLEAR`.
- `CHANGELOG.md` moved 35 historical release sections to Lab `CHANGELOG_HISTORY.md` (reducing `CHANGELOG.md` from 185,581 B to 4,803 B per `CHANGELOG.md` RL2 entry).
- `AGENTS.md`, `MAP.md`, `README.md`, `docs/CONTEXT.md`, and `docs/RUNBOOK.md` updated to align with `v0.0.37` and `lab.lock` (`7d4272136b1bbc48014d7096161c6229fd7d84c4`).

## Security / false-positive guard

- **Security flags:** none.
- **False-positive / ai-inbox guard:** 1 refused row detected and reissued (`2026-12-20-triage-v0037-fx127-fx29.md`, `reason: "unknown kind"`). No new `inbox/muse/` documents or duplicates.

## State

- done: 3 (Order 0001, Order 0002, Order 0003 baseline syntheses; G0001–G0016 completed; v0.0.37 static triage reissued with valid SCHEMA.md front matter)
- in progress: 1 (PENDING-CONTRAST / installed x86_64 replay queue awaiting Muse `0022` and `v0.0.37` FX127/FX29 replay)
- blocked: 1 (`#127` awaiting x86_64 runtime replay of FX127; `#90` remains N/A, no KVM)
