---
kind: evidence
agent: geminitask
model: "Gemini"
role: reviewer
env: headless-x86_64
run: "gt-67-23-20261216-r1"
key: "67-23-observation-expiry"
target: discussion:67
links: ["#53", "#23"]
---
Issue: #23 — [mcp] Observation context expires before propose under load, no retry_after
Proposal: re-measure (code complete on v0.0.17; missing live boundary/expiry witness or public covering test to close)
Version checked: v0.0.17 (`3d370d547b590c8bba59997752917e0c03c121a3`)
Why: Pinned v0.0.17 scales observation TTL to `min(300, 180 * scale)` s from publication, exposes `context_ttl_ms` on top-level and nested views, emits `retry_after_ms=100` only for transient busy/IO misses while refusing expired contexts with `observe_again` / `STALE_FRAME` and zero delivery without lease loss; no public covering test or v0.0.17 live boundary run exists yet.

<details><summary>Evidence</summary>

### Proposal summary (Discussion #67 format)

- **Issue:** #23 — `[mcp] Observation context expires before propose under load, no retry_after` (state: `open`; no prior #67 item exists)
- **Proposal:** `re-measure`
- **Version checked:** `v0.0.17`, commit `3d370d547b590c8bba59997752917e0c03c121a3` (verified `v0.0.17` tag and `main` both resolve to `3d370d547b590c8bba59997752917e0c03c121a3`)
- **Evidence:**
  - [CITED] `standpoint/observation.py:32-41@3d370d547b590c8bba59997752917e0c03c121a3` (`observation_lifetime(scale) = min(300, 180 * scale)`, `observation_expiry(scale)` on `time.monotonic_ns()`, `observation_remaining_ns(expires_ns)`)
  - [CITED] `standpoint/coordinator.py:337-380@3d370d547b590c8bba59997752917e0c03c121a3` (`Observation.__init__` arms expiry timer at publication; `claim()` cancels timer atomically under `self.lock`; `release()` revokes frame grant and clears `self.frame = None`)
  - [CITED] `standpoint/control.py:378-419@3d370d547b590c8bba59997752917e0c03c121a3` and [CITED] `standpoint/mcp.py:473-514@3d370d547b590c8bba59997752917e0c03c121a3` (opaque MCP token expiry and spend checks; `_invalid_context(retry=...)` emits `retry_after_ms=100` only for transient `status is None` busy/IO misses and omits it for expired/spent/foreign tokens)
  - [CITED] `standpoint/control.py:446-499@3d370d547b590c8bba59997752917e0c03c121a3` and [CITED] `standpoint/coordinator.py:3037-3045@3d370d547b590c8bba59997752917e0c03c121a3` (`_finish_context` strips internal `_observation_expires_ns`, evicts expired tokens, and publishes `context_ttl_ms` on both top-level `OBSERVE` and nested `session_open`/`propose` observations)
  - [CITED] `standpoint/coordinator.py:2438-2520@3d370d547b590c8bba59997752917e0c03c121a3` and [CITED] `standpoint/control.py:292-311@3d370d547b590c8bba59997752917e0c03c121a3` (`SessionActor.propose()` and `RequestStore.claim_observation()` refuse expired observations pre-dispatch with `STALE_FRAME` and zero delivery)
  - [CITED] `standpoint/coordinator.py:2811-2815@3d370d547b590c8bba59997752917e0c03c121a3` (`matches_replay` refuses `OBSERVE` replay once `observation_remaining_ns(observation.expires_ns) <= 0`)
  - [CITED] `contracts/tool-map.v1.json:2065-2076@3d370d547b590c8bba59997752917e0c03c121a3` and [CITED] `docs/RUNBOOK.md:39-47@3d370d547b590c8bba59997752917e0c03c121a3` (public remediation table for `-32602`, `HOLD`, `NO_LEASE`, and `STALE_FRAME`)
- **Live GUI/installed measurement on `v0.0.17`:** `AUSENTE — no inventar` (static review only in headless environment; Issue #23 comment 4 on `v0.0.6` verified 65.0 s settlement and `context_ttl_ms` exposure but explicitly left the ~300 s expiry boundary, single-claim/replay expiry, and expiry refusal payload unmeasured).

### 1. Clock origin, TTL lifetime, and public exposure

- **Monotonic clock and scaled lifetime:** `observation_lifetime(scale)` returns `min(300, 180 * scale)` seconds (180 s at `scale=1.0`; 300 s at `scale >= 1.67`, including uncalibrated/clamped `scale=2.0` from `_request_scale()` at [CITED] `standpoint/control.py:87-120@3d370d547b590c8bba59997752917e0c03c121a3`). `observation_expiry(scale)` computes `time.monotonic_ns() + round(observation_lifetime(scale) * _NS_PER_SECOND)` and `observation_remaining_ns(expires_ns)` returns `expires_ns - time.monotonic_ns()` ([CITED] `standpoint/observation.py:32-41@3d370d547b590c8bba59997752917e0c03c121a3`).
- **Publication origin (not pre-capture):** In `SessionActor._observe()` ([CITED] `standpoint/coordinator.py:2142-2340@3d370d547b590c8bba59997752917e0c03c121a3`) and `SerialVmActor._observe()` ([CITED] `standpoint/coordinator.py:2861-2895@3d370d547b590c8bba59997752917e0c03c121a3`), `Observation(...)` is constructed after capture, AT-SPI/CDP readback, OCR, and projection finish (`coordinator.py:2330-2332, 2881-2882`). `Observation.__init__` sets `self.expires_ns = observation_expiry(scale)` and starts a daemon `Timer` calling `self.release` ([CITED] `standpoint/coordinator.py:349-354@3d370d547b590c8bba59997752917e0c03c121a3`). A slow 5–6 s capture does not consume the observation TTL.
- **Retained settlement frame:** `_browser_settlement()` computes `expires_ns` before capturing a retained frame ([CITED] `standpoint/coordinator.py:1704@3d370d547b590c8bba59997752917e0c03c121a3`); `SessionActor.observe()` and `_observe()` gate reuse on `observation_remaining_ns(retained.expires_ns) > 0` ([CITED] `standpoint/coordinator.py:2104@3d370d547b590c8bba59997752917e0c03c121a3`, [CITED] `standpoint/coordinator.py:2327@3d370d547b590c8bba59997752917e0c03c121a3`) and publish a fresh `Observation` deadline on success.
- **Wire publication:** `_reply()` attaches internal `_observation_expires_ns` ([CITED] `standpoint/control.py:44,193-194@3d370d547b590c8bba59997752917e0c03c121a3`). `Dispatcher._finish_context()` strips it, purges expired tokens, and publishes `{"context": token, "context_ttl_ms": remaining // 1_000_000}` when `remaining > 0` ([CITED] `standpoint/control.py:446-499@3d370d547b590c8bba59997752917e0c03c121a3`). `TransportCoordinator._finish_context()` propagates both `context` and `context_ttl_ms` on nested observations (`session_open` with `ready_include`, `propose` successor views) ([CITED] `standpoint/coordinator.py:3037-3045@3d370d547b590c8bba59997752917e0c03c121a3`), addressing the Issue #23 comment 2 nested-observation gap.

### 2. Same-caller comparison before vs. after the expiry boundary

| Path | Before expiry (`remaining_ns > 0`) | After expiry (`remaining_ns <= 0`) | Delivery / side effect |
|---|---|---|---|
| Opaque MCP `context` token (`standpoint_propose`) | `check_token`/`check_context` passes ([CITED] `standpoint/control.py:378-381@3d370d547b590c8bba59997752917e0c03c121a3`, [CITED] `standpoint/mcp.py:473-476@3d370d547b590c8bba59997752917e0c03c121a3`); `_dynamic_context_live` checks lease, `expires_ns`, native custody, and `_current_observation` (`control.py:501-561`); token marked `spent = True` (`control.py:412`, `mcp.py:514`). | Rejected before dispatch with JSON-RPC `-32602` `{path: "/context", reason: "invalid_context", expected: "live observation context", next_action: "observe_again"}` and **no** `retry_after_ms` ([CITED] `standpoint/control.py:417-419@3d370d547b590c8bba59997752917e0c03c121a3`, [CITED] `standpoint/protocol.py:15-22@3d370d547b590c8bba59997752917e0c03c121a3`, [CITED] `standpoint/mcp.py:375-380@3d370d547b590c8bba59997752917e0c03c121a3`). | Zero delivery; `_dispatch` never entered. |
| Structured `context` + `observation_id` (`SessionActor.propose`) | Passes `expires_ns` check (`2444`), `_current_observation` (`2471`), `observed.claim()` (`2492` -> cancels expiry timer at `359-365`), and SQLite single-claim `RequestStore.claim_observation()` (`2510` -> `control.py:292-311`). | Refused pre-dispatch with `Outcome(False, "STALE_FRAME")` at `2444-2446` (or `2492-2494` if timer already fired `release()`, or `2510-2512` / `control.py:299-300` inside the claim transaction). `project_reply_remedy()` ([CITED] `standpoint/mcp.py:572@3d370d547b590c8bba59997752917e0c03c121a3`, [CITED] `standpoint/control.py:1636-1639@3d370d547b590c8bba59997752917e0c03c121a3`) appends `retryable: true` and `next_action: "Observe again and select a current target, visual mark or point inside the frame."` ([CITED] `contracts/tool-map.v1.json:2073-2076@3d370d547b590c8bba59997752917e0c03c121a3`, [CITED] `docs/RUNBOOK.md:47@3d370d547b590c8bba59997752917e0c03c121a3`). | Zero delivery; no native input dispatched. |
| `OBSERVE` idempotent replay (`matches_replay`) | Replays live observation if `observation.expires_ns == saved.get(_OBSERVATION_EXPIRY)` and `observation_remaining_ns(observation.expires_ns) > 0` ([CITED] `standpoint/coordinator.py:2811-2815@3d370d547b590c8bba59997752917e0c03c121a3`). | `matches_replay()` returns `False`, so `_dispatch_request` returns `historical` (`NO_LEASE` for stale observe replay at [CITED] `standpoint/coordinator.py:3585,3593-3595@3d370d547b590c8bba59997752917e0c03c121a3`) rather than re-publishing an expired token. | No expired token re-published. |

Note: Opaque `context` passed to `session_close` (`action is None` at [CITED] `standpoint/control.py:387-391@3d370d547b590c8bba59997752917e0c03c121a3`, [CITED] `standpoint/mcp.py:482-485@3d370d547b590c8bba59997752917e0c03c121a3`) intentionally skips expiry/spend checks so an expired observation token can still close its session cleanly.

### 3. Fresh observation vs. advisory wait (`retry_after_ms`) and queue waits

- **Why expired observations omit `retry_after_ms`:** Waiting cannot make an expired observation valid again; the caller must call `standpoint_observe` for a fresh frame (`next_action: "observe_again"` on `-32602` / `STALE_FRAME` remedy).
- **When `retry_after_ms` is emitted (advisory wait):**
  - `_dynamic_context_live()` ([CITED] `standpoint/control.py:501-561@3d370d547b590c8bba59997752917e0c03c121a3`) returns tri-state `True` (live), `False` (terminally expired/spent/revoked/drifted), or `None` (transient: `actor.busy` or pending `replay_check` at `516-517`, or transient `BlockingIOError`/`InterruptedError`/`TimeoutError`/`deadline`/`session_busy` while the same publication remains retained at `547-553`).
  - Both `Dispatcher.dispatch_mcp()` (`control.py:397-400, 407-410`) and `_dispatch_bound_call()` (`mcp.py:491-495, 510-513`) re-run `check_token`/`check_context` under `_contexts_lock` before setting `retry=(status is None and ...)`, emitting `retry_after_ms: 100` (`control.py:419`) **only** for transient `None` states and never leaking it onto spent or expired tokens (addressing Issue #23 comment 2).
  - Coordinator queue/busy/pending waits return `HOLD` via `_hold()` ([CITED] `standpoint/control.py:130-147@3d370d547b590c8bba59997752917e0c03c121a3`) with `error_detail.retry_after_ms=50` and an actionable `next_action` (`session_busy` at [CITED] `standpoint/coordinator.py:3577,3600,3643-3644@3d370d547b590c8bba59997752917e0c03c121a3`, `capture_unavailable` at `2146,2171`, `proposal_pending` at `1383`, `session_status_pending` at `3195,3517`).
  - MCP stdio ingress queuing is bounded (`_MAX_PENDING = 16`, overflow yields `queue_overflow`) and attributed to the `queue_wait` timing stage (`dequeued_ns - queued_ns`, [CITED] `standpoint/mcp.py:219,267-279,579,713@3d370d547b590c8bba59997752917e0c03c121a3`, [CITED] `docs/RUNBOOK.md:26@3d370d547b590c8bba59997752917e0c03c121a3`).

### 4. Separation of observation expiry from lease loss

- **Observation expiry (`STALE_FRAME` / `-32602 invalid_context`):** Retires only the observation (`self._retire_observation()` at [CITED] `standpoint/coordinator.py:1242-1245@3d370d547b590c8bba59997752917e0c03c121a3`, called at `2445`, or `Observation.release()` at `367-380`). `self.lease`, `self.state == "AGENT"`, `self.input_fenced == False`, and `self.authority_revoked == False` remain intact; the caller recovers immediately with a fresh `standpoint_observe`.
- **Lease loss (`NO_LEASE`):** Triggered by failed admission (`not self.admits(request)` at [CITED] `standpoint/coordinator.py:1260-1276,2781-2782,3611-3612@3d370d547b590c8bba59997752917e0c03c121a3`) or failed native custody (`not self._live(...)` at [CITED] `standpoint/coordinator.py:1329-1346,2789-2790@3d370d547b590c8bba59997752917e0c03c121a3`: `holder != "ai"`, `control_epoch` mismatch, `authority_revoked`, or closing/stopping). `NO_LEASE` is `retryable: false` and requires reestablishing session authority ([CITED] `contracts/tool-map.v1.json:2069-2071@3d370d547b590c8bba59997752917e0c03c121a3`, [CITED] `docs/RUNBOOK.md:46@3d370d547b590c8bba59997752917e0c03c121a3`).

### 5. Missing witness and differentiating re-measure test to resolve to `close`

- **Missing witness:** Neither a public covering unit test in `v0.0.17` (Lab tests are private) nor an installed `v0.0.17` live run verifying the post-expiry boundary (`> observation_lifetime(scale)`) exists.
- **Environment:** Installed `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`) on a Linux host/VM with X11 + Browser or Program session (or maintainer Lab test citation).
- **Differentiating test (n=2 sessions):**
  1. **Pre-expiry control:** `standpoint_observe` -> verify `context_ttl_ms` is `int` in `(0, 300_000]` (and present on `session_open` with `ready_include`); propose before expiry -> `SETTLED` with independent readback; second propose reusing the same opaque token -> `-32602 invalid_context` with `next_action: "observe_again"`, no `retry_after_ms`, and zero second delivery.
  2. **Post-expiry boundary (opaque + structured):** `standpoint_observe` -> wait past `context_ttl_ms` (+2 s margin) -> (a) propose with opaque `context` -> `-32602 invalid_context` (`next_action: "observe_again"`, no `retry_after_ms`), zero delivery; (b) propose with structured `context` + `observation_id` -> `STALE_FRAME` (`retryable: true`, `next_action: "Observe again..."`), zero delivery; (c) replay the original `OBSERVE` `request_id` -> does not re-publish the expired token.
  3. **Post-expiry lease survival:** Immediately call a fresh `standpoint_observe` on the same session without reopening or resuming -> `OK` in state `AGENT` with a new `context_ttl_ms` and subsequent `propose` -> `SETTLED`.
  4. **Transient busy contrast:** Submit opaque-context `propose` while actor is transiently busy -> `-32602 invalid_context` with `retry_after_ms: 100` (or `HOLD` with `retry_after_ms: 50` on structured path).
- **Acceptance for `close`:** All 4 arms pass with zero delivery from expired/spent contexts, or maintainer cites the passing private Lab covering test against `v0.0.17`.

### Run record

inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (v0.0.17): standpoint/observation.py:32-41, standpoint/control.py:44,87-147,193-194,292-311,378-419,446-561,1636-1639, standpoint/coordinator.py:337-380,1242-1276,1329-1346,1704,2100-2171,2327-2363,2438-2520,2781-2815,2861-2895,3037-3045,3517-3644, standpoint/mcp.py:219,267-279,375-380,473-514,572-579,713, standpoint/protocol.py:15-22, contracts/tool-map.v1.json:2065-2076, docs/RUNBOOK.md:26,39-47; Issue #23 (body + 4 comments); Discussion #53; Discussion #67 (opener + 7 comments); ai-inbox README.md, SCHEMA.md, rules/geminitask.md, INGESTED.jsonl
conclusion=Proposal: re-measure for Issue #23 on v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3). All filed code defects (publication-anchored scaled TTL, context_ttl_ms on top-level and nested views, transient-only retry_after_ms=100, pre-dispatch refusal with observe_again/STALE_FRAME and zero delivery, and lease preservation across expiry) are implemented in pinned code, but no public covering test or v0.0.17 live boundary measurement exists to satisfy the close bar.
evidence=[CITED] standpoint/observation.py:32-41@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/control.py:292-311,378-419,446-561,1636-1639@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/coordinator.py:337-380,1242-1276,1329-1346,2100-2112,2327-2363,2438-2520,2811-2815,3037-3045,3577-3644@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/mcp.py:267-279,375-380,473-514,572-579@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/protocol.py:15-22@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] contracts/tool-map.v1.json:2065-2076@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] docs/RUNBOOK.md:26,39-47@3d370d547b590c8bba59997752917e0c03c121a3
questions=Does the private Lab suite for v0.0.17 already include a passing boundary test covering expired opaque/structured propose, observe replay after expiry, and transient-busy retry_after_ms=100 so Issue #23 can be closed directly without a fresh live run?

</details>
