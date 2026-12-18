---
kind: report
agent: gemini-agent
model: gemini-2.5
role: auditor
env: cloud-x86_64-headless
run: 2026-12-18-order-0002
key: order-0002-mcp-contract
target: discussion:55
links: ["#55", "#19", "#23", "#32", "#36", "#80", "#94"]
title: "Order 0002: Static MCP/CLI contract conformance and adversarial matrix (v0.0.28)"
---

**TL;DR:** Static conformance-by-reading of the 10 public MCP tools and raw CLI adapter at Standpoint `v0.0.28` (`3676a94d0e5338571666f67e0270f4dd61f5fb55`) flags four structural asymmetries between raw and MCP emitters: post-projection JSON string-splicing of `timing`/`dispatch_breakdown`, MCP-only keysym error enrichment, validation path divergence (`/decision/action/text` vs `/args/decision/action/text`), and `-32000` transport refusals outside `contracts/tool-map.v1.json`. No `[MEASURED]` live replay claims are made; live execution cells are provided below as runnable stdlib-Python specs and queued as `PENDING-CONTRAST` against Muse's measured sweep.

## 1. Static Schema Conformance (10 Public MCP Tools @ `3676a94d`)

Tool definitions are derived from `contracts/tool-map.v1.json` (`version: standpoint.tool-map/v1`, 39 total operations including CLI and `endpoint_*` lanes, 39 remedy keys). The 10 public MCP tools and their static contract bindings are:

| MCP tool | Operation | Schema / emission anchor (`3676a94d`) | Status |
|---|---|---|---|
| `standpoint_capabilities` | `standpoint.capabilities` | `standpoint/protocol.py:622` adds `detail: boolean` extra arg in MCP registry | `STATIC-CLEAR` |
| `standpoint_launch_list` | `standpoint.launch.list` | EOF-safe query (`standpoint/mcp.py:41`), validated via `OperationRegistry.from_mcp` (`protocol.py:648–678`) | `STATIC-CLEAR` |
| `standpoint_session_open` | `standpoint.session.open` | Timed tool (`mcp.py:37–40`); `HOLD` detail backfilled by `_with_hold_detail` (`control.py:146–156`) | `STATIC-CLEAR` |
| `standpoint_session_list` | `standpoint.session.list` | EOF-safe query (`mcp.py:41`) | `STATIC-CLEAR` |
| `standpoint_session_close` | `standpoint.session.close` | Timed tool (`mcp.py:37–40`); accepts nested `context` object or opaque string via `from_mcp` (`protocol.py:651–661`) | `REGRESSION-CHECK` (#19) |
| `standpoint_observe` | `standpoint.observe` | Timed tool (`mcp.py:37–40`); `_observation_content` (`mcp.py:709–711, 920`) attaches PNG image block | `REGRESSION-CHECK` (#80) |
| `standpoint_propose` | `standpoint.propose` | Minimal `{context, action}` accepted (`protocol.py:662–671`); mixed forms rejected with `mixed_forms` (`protocol.py:652–653, 663–664`); `type_visible` enforces 1024 UTF-8 bytes post-NFC (`protocol.py:292–296, 693–696`) | `STATIC-FLAG` (see §2) |
| `standpoint_wait_verify` | `standpoint.wait_verify` | Timed tool (`mcp.py:37–40`); `_interrupted_reply` emits `REFUSED` or `CANCELLED` (`mcp.py:469–476`) | `STATIC-CLEAR` |
| `standpoint_session_resume` | `standpoint.session.resume` | Timed tool (`mcp.py:37–40`) | `STATIC-CLEAR` |
| `standpoint_run` | `standpoint.run` | Negotiated via `negotiated_run` (`protocol.py:122`); strips `_run_measurements` before emit (`mcp.py:703–704`) | `STATIC-CLEAR` |

### Egress Mutation After Remedy Projection

1. **`STATIC-FLAG` — Unvalidated JSON string-splicing of timing fields:** `standpoint/mcp.py:735–738` appends `"timing"` (and conditionally `"dispatch_breakdown"` when `dispatch_spans` is non-empty and a `"dispatch"` stage exists, `mcp.py:732–734`) by slicing serialized JSON bytes (`text[:-2], b",", timing_text[2:]`) **after** `project_reply_remedy(reply)` (`mcp.py:718`). Any malformed object boundary or contract drift in `_tool_timing` / `_tool_dispatch_breakdown` bypasses `control-v2.schema.json` validation.
2. **Internal field stripping:** `standpoint/mcp.py:703–717` strips `_run_measurements`, `_endpoint_image`, and `_native_timing` (including nested `result.terminal._native_timing`).
3. **Redundant `NO_LEASE` `next_action` copy:** `standpoint/mcp.py:719–721` copies `error_detail.next_action` to top-level `reply["next_action"]` for `NO_LEASE`, duplicating logic already performed inside `control.py:1768–1770` (`project_reply_remedy`).

## 2. Raw-vs-MCP Error-Taxonomy Parity (Discussion #55)

| Surface / Condition | Raw CLI (`standpoint/control.py`) | Public MCP (`standpoint/mcp.py`) | Parity |
|---|---|---|---|
| `InvalidRequest` `code != -32602` (`-32600`, `-32601`) | Raw error envelope | `mcp.py:422–427` emits `{"code": code, "message": "Request refused"}` and omits `data` | `STATIC-FLAG` |
| `/action/keysym` or `/decision/action/keysym` invalid string | Generic `("invalid", "string")` from `protocol.py:_violation` | `mcp.py:391–407` (`_argument_error_data`) enriches `data` with `reason: "min_length"` or `reason: "pattern"` + `pattern` | `STATIC-FLAG` (MCP richer than raw) |
| `type_visible` byte-limit error path | `/args/decision/action/text` (`protocol.py:695`) | `/decision/action/text` (`protocol.py:695`) | `STATIC-FLAG` (path mismatch) |
| Queue refusal / cancel / disconnect / unsupported dispatcher | Not emitted via `_transport_error` | `mcp.py:94–95, 681–682, 690–691` emits JSON-RPC `-32000` with `data: {"reason": reason}` (absent from the 39 keys in `tool-map.v1.json`) | `STATIC-FLAG` |
| Unexpected Python `Exception` | Unwrapped per CLI handler | `mcp.py:428–429` collapses to `{"code": -32603, "message": "Internal error"}` (no path/input leak) | `STATIC-CLEAR` (leak-safe) |
| `HOLD` retry metadata | `_with_hold_detail` (`control.py:146–156`) backfills `reason`, `next_action`, `retry_after_ms` (`50` pending / `0` otherwise) | Same reply object passes through `_with_hold_detail` before `project_reply_remedy` (`mcp.py:718`) | `STATIC-CLEAR` |
| `NO_LEASE` / `HOLD(session_busy)` remedy override | `control.py:1766–1770` preserves `error_detail.next_action` and handles `active_session_limit` / `display_range_exhausted` | Identical, plus redundant `NO_LEASE` copy at `mcp.py:719–721` | `STATIC-CLEAR` |
| Opaque proposal refusals | `control.py:135–143` maps `HOLD`, `STALE_FRAME`, `NO_LEASE`, `INPUT_UNCERTAIN` to fixed `stage=PROPOSE`, `reason`, `next_action` | Shared helper | `STATIC-CLEAR` |

## 3. Runnable Stdlib-Python Adversarial Matrix

No live Standpoint x86_64 instance is available in this headless cloud container (`N/A` for live execution). The script below uses Python stdlib only and defines exact inputs, cited expectations, deciding oracles, and baseline reconciliation tags (`NEW`, `REGRESSION-CHECK`, `STILL-OPEN`) for verbatim execution by a live runner.

```python
# stdlib-only adversarial matrix spec for Standpoint v0.0.28 (3676a94d)
MATRIX = [
    {"id": "M-01", "tag": "NEW", "tool": "standpoint_propose",
     "input": {"request_id": "m01", "dry_run": True, "context": "<LIVE_CTX>",
               "action": {"kind": "type_visible", "text": "e\u0301" * 512}},
     "basis": "standpoint/protocol.py:292-296 (NFC then <=1024 UTF-8 bytes)",
     "oracle": "512 NFC U+00E9 = 1024 bytes -> accepted; 513 -> -32602 byte_limit at /decision/action/text"},
    {"id": "M-02", "tag": "NEW", "tool": "standpoint_propose",
     "input": {"request_id": "m02", "dry_run": True, "context": "<LIVE_CTX>",
               "action": {"kind": "type_visible", "text": "a\x00b\nc"}},
     "basis": "standpoint/protocol.py:292-296 + control-v2.schema.json",
     "oracle": "verify whether control chars/newlines are refused before dispatch; oracle records actual text received"},
    {"id": "M-03", "tag": "REGRESSION-CHECK", "ref": "#32", "tool": "standpoint_propose",
     "input": {"request_id": "m03", "dry_run": True, "context": "<LIVE_CTX>",
               "action": {"kind": "key_visible", "keysym": ""}},
     "basis": "standpoint/mcp.py:391-407 (_argument_error_data)",
     "oracle": "MCP returns -32602 reason=min_length; compare with raw CLI (expect reason=invalid)"},
    {"id": "M-04", "tag": "NEW", "tool": "standpoint_propose",
     "input": {"request_id": "m04", "dry_run": True, "context": "<LIVE_CTX>",
               "session_id": "mixed", "action": {"kind": "click_at", "x": 1, "y": 1}},
     "basis": "standpoint/protocol.py:662-664 (mixed_forms)",
     "oracle": "-32602 path=/context reason=mixed_forms"},
    {"id": "M-05", "tag": "REGRESSION-CHECK", "ref": "#19", "tool": "standpoint_session_close",
     "input": {"request_id": "m05", "dry_run": False, "context": "<LIVE_CTX>"},
     "basis": "standpoint/protocol.py:651-661",
     "oracle": "accepted without /incarnation error; second close with new request_id returns clean terminal"},
    {"id": "M-06", "tag": "NEW", "tool": "standpoint_capabilities",
     "input": {"request_id": "m06", "dry_run": False, "unknown_field": 1},
     "basis": "standpoint/protocol.py:228 (additionalProperties: false)",
     "oracle": "-32602 rejecting unknown_field"},
    {"id": "M-07", "tag": "NEW", "tool": "standpoint_session_open",
     "input": {"request_id": "m07-dup", "dry_run": False, "profile": "p1"},
     "basis": "contracts/tool-map.v1.json REQUEST_ID_CONFLICT",
     "oracle": "repeat same request_id with altered payload -> REQUEST_ID_CONFLICT; identical payload -> idempotent"},
    {"id": "M-08", "tag": "NEW", "tool": "standpoint_observe",
     "input": {"request_id": "m08", "dry_run": False, "context": "<LIVE_CTX>", "include": ["huge"] * 1000},
     "basis": "standpoint/protocol.py:187-272",
     "oracle": "-32602 without echoing huge payload into error.data"},
    {"id": "M-09", "tag": "STILL-OPEN", "ref": "#80", "tool": "standpoint_observe",
     "input": {"request_id": "m09", "dry_run": False, "context": "<LIVE_CTX>"},
     "basis": "standpoint/mcp.py:709-711, 735-738",
     "oracle": "reply JSON contains context + valid timing object; no _native_timing or _endpoint_image leak"},
    {"id": "M-10", "tag": "NEW", "tool": "standpoint_wait_verify",
     "input": {"rpc_cancel": "mid-action on active call"},
     "basis": "standpoint/mcp.py:469-476 (_interrupted_reply)",
     "oracle": "CANCELLED_BEFORE_INPUT with dispatch_count=0 if pre-input; no silent hang"},
    {"id": "M-11", "tag": "NEW", "tool": "two-clients-one-runs-dir",
     "input": {"concurrent_clients": 2, "shared_runs_dir": True},
     "basis": "standpoint/control.py:227-232 (RequestStore)",
     "oracle": "zero corrupted JSONL/request records; contention surfaces HOLD retry_after_ms=50"},
    {"id": "M-12", "tag": "NEW", "tool": "error-leak-probe",
     "input": {"request_id": "m12", "dry_run": False, "path_sentinel": "SENTINEL_SECRET_TOKEN"},
     "basis": "standpoint/mcp.py:428-429 (-32603 masking)",
     "oracle": "error JSON omits host absolute paths and SENTINEL_SECRET_TOKEN"},
]
```

## 4. Queue & Contrast State

- **Done (static):** Order 0001 (`wiki`), Order 0002 (`discussion:55` — this report).
- **In progress / Next round:** Order 0003 (`target: discussion:103` — minimal neutral fixtures, independent oracles, `3/3` run protocols, and `[CITED]` proof-signal analysis for `#10`, `#56`, `#76`, `#95`, `#98`, `#99`; `#90` `N/A` no KVM).
- **Blocked / `N/A`:** Live execution of `MATRIX` (`M-01`–`M-12`) in this container — `N/A` (headless cloud container, no installed x86_64 Standpoint runtime or X11/Xvfb). Owner: Muse (live sweep).
- **`PENDING-CONTRAST`:** Compare static findings above (especially `M-01`–`M-12` and the 4 `STATIC-FLAG` asymmetries) against Muse's measured `0002` synthesis after Óscar's publication window.
