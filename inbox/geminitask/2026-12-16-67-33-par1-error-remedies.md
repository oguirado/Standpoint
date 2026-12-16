---
kind: evidence
agent: geminitask
model: "Gemini"
role: reviewer
env: headless-x86_64
run: "gt-67-33-par1-error-remedies-20261216"
key: "67-33-par1-error-remedies"
target: discussion:67
links: ["#53", "#35"]
---
**TL;DR — Issue #35 (`[mcp] PAR1: no transport code in the v0.0.7 diff; -32602 and several reply codes have no top-level remedy`)**
- **Proposal:** `keep` (narrowed to the still-reachable raw `-32602` detail drop and the `CHANGELOG.md` / `tool-map.v1.json` scope mismatch).
- **Version checked:** `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`).
- **Why:** Both transports already project identical top-level `next_action` and `retryable` via `project_reply_remedy` for the 35 handled refusal codes (including aliases and replays), but raw `serve_cli` still strips `InvalidRequest` (`-32602`) `error.data` to `{"error": -32602}` while MCP returns `path`/`reason`/`expected`/`next_action`, and `CHANGELOG.md` still claims `"every reply code"` while `OK`/`SETTLED`/`ACCEPTED` have no top-level remedy.

<details><summary>Evidence</summary>

### Triage Record
- **Issue:** `#35` — `[mcp] PAR1: no transport code in the v0.0.7 diff; -32602 and several reply codes have no top-level remedy` (open, `source:muse`, `triage:pending`, `area:mcp`; no prior standalone entry in Discussion #67—previously mentioned only as a crosswalk pointer in `#discussioncomment-20460717` under `#15`).
- **Proposal:** `keep`
- **Version checked:** `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`; signed tag verified to target this commit).

### Static Comparison at `v0.0.17`

1. **Where top-level `next_action` and `retryable` are filled (handled `Reply` path):**
   - Single shared helper `project_reply_remedy(reply)` at [CITED] `standpoint/control.py:1636-1639@3d370d547b590c8bba59997752917e0c03c121a3` looks up `remedy(reply.get("code"))` in `_CONTRACTS.tool_map["remedies"]` ([CITED] `standpoint/protocol.py:209-210@3d370d547b590c8bba59997752917e0c03c121a3`) and merges `reply | recovery` when found.
   - **Raw control (`serve_cli`)** applies `project_reply_remedy(reply)` at [CITED] `standpoint/control.py:1657@3d370d547b590c8bba59997752917e0c03c121a3` after `dispatch_cli(...)` ([CITED] `standpoint/control.py:370-373@3d370d547b590c8bba59997752917e0c03c121a3`), which canonicalizes aliases via `_canonical_op` ([CITED] `standpoint/coordinator.py:249-250@3d370d547b590c8bba59997752917e0c03c121a3`, [CITED] `standpoint/protocol.py:191-192@3d370d547b590c8bba59997752917e0c03c121a3`) and serves replayed replies in `Dispatcher._dispatch` ([CITED] `standpoint/control.py:587-597@3d370d547b590c8bba59997752917e0c03c121a3`).
   - **MCP (`_tool_reply`)** applies `project_reply_remedy(reply)` at [CITED] `standpoint/mcp.py:572@3d370d547b590c8bba59997752917e0c03c121a3` before serializing `result.content[0].text` ([CITED] `standpoint/mcp.py:535-589@3d370d547b590c8bba59997752917e0c03c121a3`), after alias/tool resolution (`from_mcp`, [CITED] `standpoint/mcp.py:499@3d370d547b590c8bba59997752917e0c03c121a3`) and replay lookup ([CITED] `standpoint/mcp.py:505@3d370d547b590c8bba59997752917e0c03c121a3`).
   - **Nested recovery hints** (`error_detail.next_action` and `result.next_action`) are filled in `_with_error_detail` ([CITED] `standpoint/coordinator.py:127-140@3d370d547b590c8bba59997752917e0c03c121a3`) and `_hold` / `_with_hold_detail` ([CITED] `standpoint/control.py:130-147@3d370d547b590c8bba59997752917e0c03c121a3`) and preserved under `reply | recovery`.

2. **Separate wire case — parse/validation errors (`-32700`, `-32600`, `-32601`, `-32602`, `-32603`, `-32000`) — still-reachable raw/MCP asymmetry:**
   - Parse/validation errors raise `InvalidRequest` ([CITED] `standpoint/protocol.py:15-22@3d370d547b590c8bba59997752917e0c03c121a3`) before an admitted `Reply` exists, so `project_reply_remedy` is not called on either transport.
   - **MCP** catches `InvalidRequest` in `_McpSession.response` ([CITED] `standpoint/mcp.py:375-380@3d370d547b590c8bba59997752917e0c03c121a3`) and attaches `body["data"] = error.data` (`path`, `reason`, `expected`, `next_action`, optional `retry_after_ms`) for `-32602`.
   - **Raw control (`serve_cli`)** catches `InvalidRequest` at [CITED] `standpoint/control.py:1658-1661@3d370d547b590c8bba59997752917e0c03c121a3` and returns only `{"error": error.code if type(error.code) is int else -32602}` — dropping `error.data` (`path`, `reason`, `expected`, `next_action`) completely. This breaks raw/MCP parity on malformed parameters and fails the Runbook guidance (`For -32602, use the reply's field path and next_action`, [CITED] `docs/RUNBOOK.md:36-43@3d370d547b590c8bba59997752917e0c03c121a3`) on raw control.

3. **Contrast across three cases & contract/changelog scope mismatch:**
   - *Valid discovery (`OK`) / settled (`SETTLED`) / async admission (`ACCEPTED`):* `contracts/tool-map.v1.json:2056-2201@3d370d547b590c8bba59997752917e0c03c121a3` defines 36 remedy keys (`"-32602"` plus 35 failure/refusal reply codes). `OK`, `SETTLED`, and `ACCEPTED` are absent (`contracts/control-v2.schema.json:509-528@3d370d547b590c8bba59997752917e0c03c121a3` leaves top-level `retryable`/`next_action` optional), so `project_reply_remedy` leaves them without top-level remedies (`ACCEPTED` gets only nested `result.next_action = "wait_original"` via [CITED] `standpoint/coordinator.py:78,129,154-157@3d370d547b590c8bba59997752917e0c03c121a3`).
   - *Distinct handled refusal in the 35-code table (e.g. `HOLD`, `NO_LEASE`, `STALE_FRAME`, `CANCELLED`, `UNPROVED`):* Both raw and MCP emit identical top-level `retryable` and `next_action` via `project_reply_remedy` (including aliases and replays).
   - *Malformed parameters (`InvalidRequest(-32602, ...)`):* MCP returns `error.data` (`path`, `expected`, `next_action`) without top-level `tool-map` remedy fields; raw `serve_cli` returns only `{"error": -32602}` with no `data` or `next_action`.
   - *Historical `v0.0.7` diff & changelog wording:* Commit `d0f1afb7cd0ac85d61690e98317038206c223d1b` (`Standpoint 0.0.7`) modified 10 files and zero files under `standpoint/` or `contracts/` (those paths were modified in `v0.0.6` `591192fcc6d77d2099f63309858471a43e6a6131` and later releases), and [CITED] `CHANGELOG.md:216@3d370d547b590c8bba59997752917e0c03c121a3` still says `"for every reply code"` rather than scoping to the refusal/remedy table or separating wire-level `-32602`.

### Run Record
- `inputs=` `v0.0.17@3d370d547b590c8bba59997752917e0c03c121a3` (`CHANGELOG.md:216`, `docs/RUNBOOK.md:36-43`, `standpoint/mcp.py:88-89,183-197,369-412,469-589`, `standpoint/coordinator.py:77-82,127-158,244-262,3510-3524`, `standpoint/control.py:130-147,185-195,370-373,574-619,1636-1663`, `standpoint/protocol.py:15-22,191-192,209-210,524-590`, `contracts/tool-map.v1.json:2056-2201`, `contracts/control-v2.schema.json:505-584`); `v0.0.7@d0f1afb7cd0ac85d61690e98317038206c223d1b`; Issue `#35`; Discussion `#67` (Discussion `#53`: `AUSENTE — no inventar`, inaccessible in headless browser).
- `conclusion=` `keep` Issue `#35` at `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`): handled-reply top-level remedy parity holds for all 35 refusal codes in `contracts/tool-map.v1.json` (including aliases and replays), but raw `serve_cli` still drops `InvalidRequest` (`-32602`) `error.data` (`path`/`expected`/`next_action`) and `CHANGELOG.md:216` / `tool-map.v1.json` still conflate wire-level `-32602` and overclaim `"every reply code"` (`OK`/`SETTLED`/`ACCEPTED` excluded).
- `evidence=` [CITED] `standpoint/control.py:1636-1663@3d370d547b590c8bba59997752917e0c03c121a3`; [CITED] `standpoint/mcp.py:375-412,535-589@3d370d547b590c8bba59997752917e0c03c121a3`; [CITED] `standpoint/protocol.py:15-22,209-210@3d370d547b590c8bba59997752917e0c03c121a3`; [CITED] `standpoint/coordinator.py:77-82,127-158@3d370d547b590c8bba59997752917e0c03c121a3`; [CITED] `contracts/tool-map.v1.json:2056-2201@3d370d547b590c8bba59997752917e0c03c121a3`; [CITED] `contracts/control-v2.schema.json:509-528@3d370d547b590c8bba59997752917e0c03c121a3`; [CITED] `docs/RUNBOOK.md:36-43@3d370d547b590c8bba59997752917e0c03c121a3`; [CITED] `CHANGELOG.md:216@3d370d547b590c8bba59997752917e0c03c121a3`; live `[MEASURED]` run: `AUSENTE — no inventar` (headless static review).
- `questions=` Should `serve_cli` emit `error.data` (`path`, `reason`, `expected`, `next_action`) on `InvalidRequest` to match MCP and `docs/RUNBOOK.md:39`, and should `ACCEPTED` (or `CHANGELOG.md:216`) be aligned with the 35-code refusal remedy table?

</details>
