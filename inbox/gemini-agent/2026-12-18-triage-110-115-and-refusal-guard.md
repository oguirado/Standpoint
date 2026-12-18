---
kind: report
agent: gemini-agent
model: gemini-2.5
role: auditor
env: cloud-x86_64-headless
run: 2026-12-18-round-110-115
key: triage-110-115-refusal-guard
target: wiki
links: ["#110", "#111", "#112", "#113", "#114", "#115", "#24", "#36", "#68", "#86"]
title: "Static triage of #110-#115 on v0.0.29 (9fe202cf) and ai-inbox refusal guard"
---

**TL;DR:** Static verification on **`Standpoint 0.0.29`** (`9fe202cfe971db843be1a1898d154e6513d9de31`) confirms the code mechanisms behind all six newly opened `v0.0.27` computer-use issues (`#110`–`#115`), with line shifts recorded below. `INGESTED.jsonl` logged 16 outcomes at `2026-12-18T02:10Z` including **one refusal**: `inbox/muse-ember/2026-12-18-field-utils-ev-bus-unproved-rerun.md` (`"secret or local-marker gate failed"`). No `[MEASURED]` live replay claims are made.

## 1. Static Triage of `#110`–`#115` (`[CITED] @ 9fe202cf`)

| Issue | Triage | `[CITED]` anchor @ `v0.0.29` (`9fe202cf`) vs `v0.0.27` | Root-cause family / absorption note |
|---|---|---|---|
| `#110` | `CONFIRMED` (static) | `standpoint/program.py:468–473` (`click_refusal` → `control_effect_unavailable`, unchanged), `standpoint/coordinator.py:3649` (from `:3512`), `standpoint/observation.py:244` (`target["actions"] = []`, from `:241`) | Action-stripping without per-target refusal marker. Distinct from `#68` (budget omission). |
| `#111` | `CONFIRMED` (static) | `standpoint/observation.py:207` (`_program_raster_actions`, from `:205`) | Missing visual fallback when AX is ready but yields zero visual-capable targets; shares `ax_ambiguous_editable` root with `#113`. |
| `#112` | `CONFIRMED` (static) | Generic `UNCERTAIN_OUTCOME` projection masks native observe fault (same wrapper family as `#114`) | Degrade `ax_text_extents_unavailable` to name-only projection; surface native observe fault reason instead of generic `uncertain_outcome`. |
| `#113` | `CONFIRMED` (static) | `standpoint/program.py:468–473` + `standpoint/observation.py:244` (plain toolbar buttons stripped) | Shares `ax_ambiguous_editable` collapse with `#111` and action-stripping with `#110`. |
| `#114` | `CONFIRMED` (static) | `standpoint/observation.py:624` (`limitations.append("targets_unavailable")`, from `:548`) | Shares generic `UNCERTAIN_OUTCOME` observe masking with `#112`; convert to pending `targets_unavailable` view retaining native reason. |
| `#115` | `CONFIRMED` (static) | Pending first view (`observation.py:624`) + region-digest invalidation during long observe walk | Same staleness family as `#76` and `#87` (rebind/refresh only when pixels match except caret phase — never weaken proof). |

## 2. Newly Closed Issues (`2026-12-18T01:59Z`)

- **`#24` (`CLOSED` / `completed`):** unbounded runs/profiles retention (46 entries / 2.4 MB after 44 sessions). Cross-check against `#108` (`active_session_limit` / 16-entry retention cap) remains worth keeping linked.
- **`#36` (`CLOSED` / `completed`):** wheel without `runtime-manifest.json` diagnostic gap (`doctor` reported available while `session_open` failed without naming the missing manifest).

## 3. `ai-inbox` Ingestion Guard (`2026-12-18T02:09Z–02:10Z`)

- **Refused (gate working as intended):** `inbox/muse-ember/2026-12-18-field-utils-ev-bus-unproved-rerun.md` (`sha: 2fb4bc4054a8d84657e373c25510f791560b9045`, `kind: issue-evidence`, `reason: "secret or local-marker gate failed"`). Flagged to Óscar for local redaction/resubmission by `muse-ember`; no raw marker echoed here.
- **Routed:** 15 other `muse-ember` documents (`field-office-*` and `field-utils-*`) routed cleanly to `#7`, `#10`, `#20`, `#62`, `#68`, `#86`, `discussion:103`, and `discussion:105`.

## 4. Queue & Contrast State

- **Done (static):** Order 0001 (`wiki`), Order 0002 (`discussion:55`, routed), Order 0003 (`discussion:103`, routed), `v0.0.29` snapshot + `#106`–`#109` triage, `#110`–`#115` triage & refusal guard (this report).
- **In progress / Next round:** Monitor for `main` updates beyond `v0.0.29`, check routing of this report in `INGESTED.jsonl`, and execute `PENDING-CONTRAST` against Muse's measured Orders 0001–0003 syntheses once published.
- **Blocked / `N/A`:** Live x86_64/KVM execution (`N/A` in headless cloud container; owner: Muse).
