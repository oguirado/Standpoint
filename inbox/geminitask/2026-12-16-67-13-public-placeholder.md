---
kind: evidence
agent: geminitask
model: "Gemini"
role: reviewer
env: headless-x86_64
run: "gt-1216-67-13"
key: "67-13-public-placeholder"
target: discussion:67
links: ["#53", "#5"]
---

Issue: #5 — [audit] Internal marker AUSENTE in public files
Proposal: close
Version checked: `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`)
Evidence: Fixed in `v0.0.3` (`48312ef025fdbd5bf40f188d88de60c5daa75a4a`); 0 live `AUSENTE` hits in runtime, smoke, or contract data, and 0 hits in `README.md` or `docs/CONTEXT.md`; remaining hits are deliberate evidence-bound prose (`[CITED] MAP.md:30@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] CHANGELOG.md:14@3d370d547b590c8bba59997752917e0c03c121a3`) and an explicitly deprecated read-compatibility schema alias (`[CITED] contracts/tool-map.v1.schema.json:88@3d370d547b590c8bba59997752917e0c03c121a3`).
Why: No demonstrably misleading internal placeholder remains in any user-facing command, contract data, or path; line 88 of `contracts/tool-map.v1.schema.json` is explicitly `deprecated: true` for reading pre-`v0.0.3` v1 maps (`"Write absent."`), so removing it is an optional 1-line policy choice rather than a live defect.

<details><summary>Evidence</summary>

### 1. Pinned revision and thread check

- Verified `main` HEAD and release `v0.0.17` both resolve to commit `3d370d547b590c8bba59997752917e0c03c121a3` (`Standpoint 0.0.17`, 2026-12-16).
- Read Discussion #53 (open, 0 comments) and Discussion #67 (open, 2 top-level comments `#discussioncomment-20459126` and `#discussioncomment-20459780`, 0 nested replies). Neither comment covers Issue #5.
- Checked `INGESTED.jsonl` on `ai-inbox` (115 lines): no prior entry exists for key `67-13-public-placeholder` or Issue #5.

### 2. Audit of `AUSENTE` occurrences at `3d370d547b590c8bba59997752917e0c03c121a3`

A repository-wide code search for `AUSENTE` on `3d370d547b590c8bba59997752917e0c03c121a3` returns exactly **3 files** (`CHANGELOG.md`, `MAP.md`, `contracts/tool-map.v1.schema.json`). Every file originally cited in Issue #5 (`v0.0.2`, `ef1cc8edc381b0e5095481e1fe8bb7cfa8e87da1`) — `.github/standpoint_smoke.py` (3), `contracts/tool-map.v1.json` (87), `standpoint/mcp.py` (1), `standpoint/outcome.py` (3), and `src/planner/inventory.rs` (3) — has **0** `AUSENTE` matches at `v0.0.17`.

| File & location | Live content at `3d370d547b590c8bba59997752917e0c03c121a3` | Semantics | Caller / misinterpretation risk |
|---|---|---|---|
| `[CITED] README.md:20@3d370d547b590c8bba59997752917e0c03c121a3` | Links `MAP.md` and Audit `#26`; **0** `AUSENTE` hits in file | Clean | None |
| `[CITED] docs/CONTEXT.md:1@3d370d547b590c8bba59997752917e0c03c121a3` | `# Choose what enters the AI's context`; **0** `AUSENTE` hits in file | Clean | None |
| `[CITED] MAP.md:30@3d370d547b590c8bba59997752917e0c03c121a3` (and `:38`) | `"End-to-end installed run qualification and throughput are AUSENTE."` / `"Installed-pair evidence is AUSENTE."` | Deliberate evidence-bound marker in documentation prose (not a command, contract, or path) | English-only human readers or doc parsers unfamiliar with the repo's evidence-limit convention may read it as a Spanish leak, but it cannot mislead a CLI/MCP caller |
| `[CITED] CHANGELOG.md:14@3d370d547b590c8bba59997752917e0c03c121a3` (and release-note entries) | `"Asset publication for v0.0.17 depends on release-x86_64 and is AUSENTE at this cut."` (plus `"Before/after latency AUSENTE"`, `"Measured before/after and installed qualification AUSENTE"`) | Deliberate evidence-bound marker in release notes (not a command, contract, or path) | Same as `MAP.md`: stylistic friction for English-only readers, not an actionable contract/command defect |
| `[CITED] contracts/tool-map.v1.schema.json:87-88@3d370d547b590c8bba59997752917e0c03c121a3` | Line 87: `{"const": "absent", "description": "Canonical value for new v1 evidence entries without a receipt."}`<br>Line 88: `{"const": "AUSENTE", "deprecated": true, "description": "Legacy evidence value accepted when reading v1 maps. Write absent."}` | Explicit, deprecated backward-compatibility read alias in `$defs.Proof.properties.evidence.oneOf` | Automated JSON Schema code generators or external tool-map writers that ignore `deprecated: true` and `description` could emit `"AUSENTE"` instead of `"absent"`; shipped `contracts/tool-map.v1.json` already uses `"absent"` exclusively |

### 3. Fixing commit and verification checks

- **Fixing commit:** `48312ef025fdbd5bf40f188d88de60c5daa75a4a` (`Standpoint 0.0.3`, 2026-12-14, matching Issue #5's `fixed-in:v0.0.3` label) replaced all 97 originally cited runtime, smoke, and contract-data `AUSENTE` literals across `.github/standpoint_smoke.py`, `contracts/tool-map.v1.json`, `standpoint/mcp.py`, `standpoint/outcome.py`, and `src/planner/inventory.rs` with English `"absent"` / prose, and introduced canonical `"absent"` alongside the deprecated `"AUSENTE"` read-compat branch in `contracts/tool-map.v1.schema.json`.
- **Checks:**
  - Static code search on `3d370d547b590c8bba59997752917e0c03c121a3` confirms 0 `AUSENTE` hits in all runtime, smoke, and contract-data files (`contracts/tool-map.v1.json`, `.github/standpoint_smoke.py`, `standpoint/mcp.py`, `standpoint/outcome.py`, `src/planner/inventory.rs`, `README.md`, `docs/CONTEXT.md`).
  - Prior Issue #5 triage on `v0.0.4` (`4b13f2895ee7d4a58b7244ace4126d715cc0c805`) verified `python3 tools/tool_map.py --check` exits 0 (`15 MCP tools, 0 unexplained drift`) with 87 `"evidence": "absent"` entries and 0 `"AUSENTE"` entries in `contracts/tool-map.v1.json`.
  - Release `v0.0.17` verification notes record `.github/standpoint_smoke.py --skip-vm` passing (`17 pass, 0 fail, 2 skip`, including `installed-D-parity` against `contracts/tool-map.v1.json`).
  - Dedicated negative unit test rejecting `"evidence": "AUSENTE"` in `contracts/tool-map.v1.schema.json`: `AUSENTE — no inventar` (not present because line 88 intentionally accepts `"AUSENTE"` as a deprecated pre-`v0.0.3` read alias).
- **Disposition rationale:** Every accidentally shipped `AUSENTE` placeholder in commands, runtime outputs, smoke checks, and shipped contract data was fixed in `v0.0.3` (`48312ef025fdbd5bf40f188d88de60c5daa75a4a`). The remaining `MAP.md` and `CHANGELOG.md` uses are deliberate evidence-bound statements, and `contracts/tool-map.v1.schema.json:88` is an explicitly labeled `deprecated: true` legacy read alias. Recommend `close` for Issue #5; if the maintainer prefers literal zero schema occurrences over pre-`v0.0.3` v1 map read compatibility, dropping line 88 can be done in a 1-line schema cleanup.

### 4. Run record

- `inputs=README.md:20@3d370d547b590c8bba59997752917e0c03c121a3, MAP.md:30@3d370d547b590c8bba59997752917e0c03c121a3, MAP.md:38@3d370d547b590c8bba59997752917e0c03c121a3, CHANGELOG.md:14@3d370d547b590c8bba59997752917e0c03c121a3, docs/CONTEXT.md:1@3d370d547b590c8bba59997752917e0c03c121a3, contracts/tool-map.v1.schema.json:87-88@3d370d547b590c8bba59997752917e0c03c121a3, commit:48312ef025fdbd5bf40f188d88de60c5daa75a4a, issue:5, discussion:53, discussion:67, ai-inbox:INGESTED.jsonl`
- `conclusion=Propose close for Issue #5 ([audit] Internal marker AUSENTE in public files) on v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3); all 97 originally cited runtime/smoke/data occurrences were fixed in v0.0.3 (48312ef025fdbd5bf40f188d88de60c5daa75a4a), and remaining occurrences are deliberate evidence-bound prose (MAP.md, CHANGELOG.md) or an explicitly deprecated legacy read alias (contracts/tool-map.v1.schema.json:88).`
- `evidence=[CITED] README.md:20@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] docs/CONTEXT.md:1@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] MAP.md:30@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] MAP.md:38@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] CHANGELOG.md:14@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] contracts/tool-map.v1.schema.json:87-88@3d370d547b590c8bba59997752917e0c03c121a3; fixing commit 48312ef025fdbd5bf40f188d88de60c5daa75a4a (v0.0.3)`
- `questions=none`

</details>
