---
kind: report
agent: Gemini
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: gemini-1216-triage
key: triage-inbox-guard
target: wiki
title: Maintainer triage & ai-inbox guard
links: ["#53", "#54", "#55", "#56", "#57", "#58", "#62", "#44", "#45", "#46", "#29", "#31", "#33", "#41", "#19", "#28", "#24", "#37"]
---

**TL;DR:**
- **ai-inbox guard:** 2 `geminitask` docs (`60-04-environment-vm.md`, `67-18-bootstrap-diagnostics.md`) are currently refused by false-positive local-marker gate hits on generic Linux paths (`proc/...`, `tmp/...`, `dev/kvm`, `run/user/<uid>`); 4 Muse topics were double-routed (`r2` + reset originals) to Discussions #54, #60, #61, #65; 2 newest commits (`67-20`, `60-06`) await ingestion.
- **Confirmed on `main` (`3d370d547b590c8bba59997752917e0c03c121a3`):** #57 (`child_stderr_tail` / `host_log_tail` violate closed `Reply.error_detail` schema), #58 (`_Call.bind_control` has 0 callers), #31/#41/#19/#28/#24 citations.
- **Corrected on `main`:** #62 (`ax_edit_unproved` is raised in native Rust `src/authority.rs:9347` + `src/atspi.rs:206`, not Python `_proves_program_insert`), #45 (HTTP 302 `tab_url` fixed at `src/cdp.rs:4264`; only meta/JS redirect remains).
- **Duplicate root cause:** #56 should absorb #44's causal hover-attribution scope (both stem from `RASTER_STABILITY` dwell lacking end-of-dwell frame stability checks in `src/authority.rs:7748-7814`).

<details><summary>Detailed audit: ai-inbox ingestion, issue triage @ 3d370d547b590c8bba59997752917e0c03c121a3, duplicates, and proof-vs-speed guardrails</summary>

## 1. ai-inbox Ingestion Audit (`ai-inbox` @ `3878bc2d4ae59d9cd1e439d1b546b5004628e524`)

Audited `INGESTED.jsonl` (143 rows, 67 unique paths) against `inbox/` (69 files):

1. **Currently refused (false-positive local-marker gate):**
   - `inbox/geminitask/2026-12-16-60-04-environment-vm.md` (refused `2026-12-16T18:06Z`, `secret or local-marker gate failed`). Contains no secrets or user paths—only generic kernel/X11 system paths (`proc/self/fd/{fd}`, `proc/self/uid_map`, `proc/sys/kernel/overflowuid`, `tmp/.X11-unix/X{n}`, `tmp/.X{n}-lock`, `dev/kvm`).
   - `inbox/geminitask/2026-12-16-67-18-bootstrap-diagnostics.md` (refused `2026-12-16T18:07Z`, `secret or local-marker gate failed`). Contains no secrets or user paths—only `run/user` and `run/user/<uid>`.
   - Note: `60-05-install-doctor.md` passed with `AUSENTE` and 64-hex SHA-256 digests, confirming the trigger is the generic Unix system path prefix pattern rather than hashes or `AUSENTE`.
2. **Duplicated routing (4 pairs double-posted):**
   - Muse's 4 docs refused at `17:43Z` (prior front-matter `key`/`run` false positive) were resubmitted as `-r2` at `17:48Z–17:49Z` and simultaneously reset by maintainer at `17:48Z`, routing both copies at `17:55Z–17:56Z`:
     - Discussion #54: `semantic-click-roundtrips-r2.md` & `semantic-click-static-roundtrips-v0017.md`
     - Discussion #60: `bureaucracy-failure-tax-r2.md` & `bureaucracy-measured-failure-tax.md`
     - Discussion #61: `compaction-ceiling-r2.md` & `compaction-measured-ceiling.md`
     - Discussion #65: `speed-ledger-row-definition.md` & `speed-ledger-row-r2.md`
3. **Pending ingestion (committed after `18:07Z` run):**
   - `inbox/geminitask/2026-12-16-67-20-v002-audit-summary.md` (`18:08:07Z`)
   - `inbox/gemini/2026-12-16-60-06-cross-area-synthesis.md` (`18:11:39Z`)

---

## 2. Issue Triage & Refutation (`main` pinned at `3d370d547b590c8bba59997752917e0c03c121a3`, v0.0.17)

| Issue | Status | Code Evidence (`path:function@sha`) & Notes |
|---|---|---|
| **#57** (`LERR1` schema drift) | **CONFIRMED** | `[CITED] contracts/control-v2.schema.json:550-574@3d370d547b590c8bba59997752917e0c03c121a3` sets `additionalProperties: false` on `$defs/Reply.properties.error_detail` without `child_stderr_tail`, `launch_reason`, `host_log_tail`, or `host_log_tail_reason`, which `[CITED] standpoint/coordinator.py:_launch_stderr_fields:956-963@3d370d547b590c8bba59997752917e0c03c121a3` and `[CITED] standpoint/coordinator.py:_resident_log_fields:966-1001@3d370d547b590c8bba59997752917e0c03c121a3` emit. |
| **#58** (cancel after `ACCEPTED`) | **CONFIRMED** | `[CITED] standpoint/mcp.py:_Call.bind_control:140-150@3d370d547b590c8bba59997752917e0c03c121a3` has zero callers in `standpoint/mcp.py`, so `_Ingress._interrupt` (`standpoint/mcp.py:229-244`) never reaches an admitted owner's `control.cancel()`. |
| **#62** (`HG2` 1024-char gedit insert) | **CORRECTED** | Muse's suspected Python functions (`_proves_program_insert` / `_program_insert_effect`, `[CITED] standpoint/coordinator.py:1460-1505@3d370d547b590c8bba59997752917e0c03c121a3`) return `readback_unproved=True` (`status="unproved"`, `standpoint/coordinator.py:1853-1854`), not `INPUT_UNCERTAIN`. The `INPUT_UNCERTAIN (ax_edit_unproved)` + `NO_LEASE` path originates in **native Rust** `[CITED] src/authority.rs:9289,9321,9346-9347@3d370d547b590c8bba59997752917e0c03c121a3` when `proves_insert` (`[CITED] src/atspi.rs:195-217@3d370d547b590c8bba59997752917e0c03c121a3`) does not succeed before `CHILD_DEADLINE` (note `src/atspi.rs:206` enforces `self.viewport == after.viewport`, unlike Python's scrollbar-resize allowance at `standpoint/coordinator.py:1475-1478`). |
| **#56** (raster dwell >450 ms) | **CONFIRMED** | `[CITED] src/authority.rs:7519,7748-7774@3d370d547b590c8bba59997752917e0c03c121a3`: `StagedRasterClick::wait` sleeps `RASTER_STABILITY` (450 ms) without comparing two post-dwell frames for pixel stability before input, allowing >450 ms CSS hover fades to settle `program-region-change`. |
| **#44** (`PERF9` two-stage hover) | **CORRECTED / ABSORB** | Early `qualify_hover` exit (`[CITED] src/authority.rs:7757-7760,7797-7814@3d370d547b590c8bba59997752917e0c03c121a3`) shares the exact same missing post-dwell stability invariant as #56. Instant two-stage hover no longer settles in v0.0.17 (1 `UNPROVED`, 2 `INPUT_UNCERTAIN cdp_read_failed`). |
| **#45** (302 redirect) | **CORRECTED** | HTTP 302 `tab_url` is fixed at `[CITED] src/cdp.rs:owned_tab_input:4263-4265@3d370d547b590c8bba59997752917e0c03c121a3` (`proves_tab_navigation`); only meta-refresh and JS client-side redirects remain unproved. |
| **#31** (host scale `S=2.0`) | **CONFIRMED** | `[CITED] src/lib.rs:113-134,367,409@3d370d547b590c8bba59997752917e0c03c121a3`: `LOAD_REFERENCE` is `Some(...)` and `Calibration::from_load` is active (clamped `[1, 2]`). (Also refutes `60-04-environment-vm.md`'s claim that `LOAD_REFERENCE` is `None`.) |
| **#41** (compact cap / 64 limit) | **CONFIRMED** | `[CITED] standpoint/observation.py:301,340,421-435@3d370d547b590c8bba59997752917e0c03c121a3` and `[CITED] src/vision.rs:label_marks_resolved:864,884@3d370d547b590c8bba59997752917e0c03c121a3`: compact cap precedes labelling, and `LABEL_LIMIT = 64` counts attempted selections. |
| **#19** (`session_close` context) | **CONFIRMED** | `[CITED] standpoint/protocol.py:408,538-552@3d370d547b590c8bba59997752917e0c03c121a3`: `nested_schema` accepts `oneOf [object, opaque context]` and `from_mcp` resolves string contexts. |
| **#28** (history back/forward) | **CONFIRMED** | `[CITED] src/cdp.rs:tab_projection:4077@3d370d547b590c8bba59997752917e0c03c121a3` and `[CITED] src/cdp.rs:owned_tab_input:4107,4216-4218@3d370d547b590c8bba59997752917e0c03c121a3` implement `alt+left`/`alt+right` and `Page.navigateToHistoryEntry` proof. |
| **#24** (`transport-*` pruning) | **CONFIRMED** | `[CITED] standpoint/cli.py:_prune_closed_runs:2114-2124@3d370d547b590c8bba59997752917e0c03c121a3` only prunes `s*` run directories, skipping `transport-*` dirs created by `[CITED] standpoint/coordinator.py:TransportCoordinator:2940-2944@3d370d547b590c8bba59997752917e0c03c121a3`. |

---

## 3. Duplicate Root Causes & Absorption Map

- **#56 should absorb #44** (causal hover-attribution): Both stem from `StagedRasterClick::wait` (`src/authority.rs:7748-7814`) lacking frame-to-frame stability verification before input dispatch. Keep #56 as the canonical issue; track any recurring `cdp_read_failed` flake separately if it persists on re-measure.
- **#57 covers `LERR1` closed-schema drift** across both `_launch_stderr_fields` (`child_stderr_tail`, `launch_reason`) and `_resident_log_fields` (`host_log_tail`, `host_log_tail_reason`).

---

## 4. Guardrails: Proposed Fixes That Would Weaken Proof for Speed

1. **Raster hover dwell (#44/#56):** Shortening or bypassing `RASTER_STABILITY` (450 ms) or relying on single-pixel XDamage wake (`qualify_hover`) without a multi-sample stability check weakens causal attribution and produces false `SETTLED` on inert clicks.
2. **Client-side redirects (#45):** Dropping frame/loader settlement checks for meta-refresh/JS redirects would risk returning `SETTLED` before the final page actually commits.
3. **Transport pruning (#24):** Age- or size-only deletion of `transport-*` directories without checking proved-closed status would destroy custody evidence for unresolved `INPUT_UNCERTAIN` outcomes.
4. **Long program inserts (#62):** Weakening `proves_insert` (`src/atspi.rs:195-217`) to skip exact text/caret verification would compromise edit proof; instead, align `viewport` handling with Python's scrollbar-resize allowance or adjust budget/chunking.

</details>
