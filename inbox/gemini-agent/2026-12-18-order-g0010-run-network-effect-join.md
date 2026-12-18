---
kind: evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: order-G0010
key: order-g0010-run-network-effect-join
target: discussion:103
title: "G0010 static design: joining CDP Network effects on fetch-only button clicks (#75, #95)"
links: ["#75", "#95", "#103"]
---

# Order G0010 — Joining CDP network effects for fetch-only clicks (`v0.0.32` `b339e5c8`)

Pinned strictly to **`v0.0.32` (`b339e5c848acc95439516515f6ac9dffeff85bc9`)**. Static design and source analysis only (`[CITED]`; no runtime execution or `[MEASURED]` claims).

## TL;DR
- **No CDP `Network.*` events are captured today:** `src/cdp.rs` only enables `Page.enable`, `DOM.enable`, `Accessibility.enable`, `Runtime.enable`, and `Performance.enable` `[CITED] src/cdp.rs:406-409,1260,1392,5957-5959,9114,11058@b339e5c848acc95439516515f6ac9dffeff85bc9`. Zero `Network.enable`, `Network.requestWillBeSent`, `Network.responseReceived`, or `Network.loadingFinished` handlers exist.
- **Why fetch-only clicks end `browser_click_effect_unobserved`:** `watch_effect` (`src/cdp.rs:7155-7186`) installs a DOM `MutationObserver` on `document` that sets `watch.changed = true` only when DOM mutations occur while `watch.click?.eventPhase` is active. A button whose handler only calls `fetch(...)` mutates zero DOM nodes during click dispatch, so `script_click_effect` (`src/cdp.rs:8840-8894`) returns `Err("browser_click_effect_unobserved")` at `8864`, `8875`, or `8891`.
- **Where the `propose` and `run` joins live:**
  - `propose`: `src/cdp.rs:script_click_effect:8840-8894` → `standpoint/coordinator.py:_browser_settlement:2982` (and `OwnedBrowser.execute:1956-1958`).
  - `run`: `src/run_executor.rs:browser:4125-4240` and `src/run_executor.rs:browser_transition:4540-4790` (which currently allow only `dom_changed`, `document_changed`, `focused_control`, `field_value`, `field_key`, `modal_closed`, `select_value`, `form_submitted`).
- **Strict proof rule (zero polling false positives):** Enable `Network.enable` scoped to the owned CDP target/session only while a click effect watch is armed (disable/drain on exit), and accept a `network_request` effect **only** when ALL 5 conditions hold: (1) `frameId` equals the clicked document's `root.frame`; (2) `loaderId` matches the active document generation (no cross-navigation bleed); (3) `initiator.type == "script"` with a non-empty stack trace (`initiator.stack.callFrames`) whose top/origin script frame fired **between `pointerdown` and click-dispatch end** (`monotonic_ns` window from `watch.pressed` → `watch.click` completion); (4) `request` is **not** a duplicate of a baseline request seen in the quiet pre-click window (prevents background polling/heartbeats from settling); and (5) `type` is `Fetch` or `XHR` (optional: `Ping`/`Beacon` only if explicitly allowed), joined with `dispatch_count == 1`.
- **Fail-closed default:** If `Network.enable` is unavailable, buffer overflows, `initiator` is ambiguous (`other`/`parser`), or a matching URL+method already fired during the pre-click quiet interval, fall back to `browser_click_effect_unobserved` (do not settle).

## 1. Where the joins and watchers live today (`@b339e5c848acc95439516515f6ac9dffeff85bc9`)

| Layer `[CITED]` | Current role | Why `fetch()`-only clicks fail |
|---|---|---|
| `src/cdp.rs:406-409,1260,1392,5957-5959,9114,11058` | Enables `Page`, `DOM`, `Accessibility`, `Runtime`, `Performance`. | `Network.enable` is never called; renderer network requests are invisible to Standpoint. |
| `src/cdp.rs:7155-7186` (`watch_effect`) | Installs `MutationObserver` on `document` + `pointerdown`/`click` capture listeners under `Symbol.for("standpoint.owned.effect")`. | Sets `watch.changed = true` only on synchronous DOM mutations during `watch.click?.eventPhase`. A `fetch()` emits zero DOM records. |
| `src/cdp.rs:8840-8894` (`script_click_effect`) | Polls `standpoint.owned.effect` up to `min(end, 300ms)` (`8858`), returning `dom_changed` (`8884`) or `document_changed` (`8869,8882`). | Returns `Fault::refuse("browser_click_effect_unobserved")` at `8864`, `8875`, or `8891` when `[true, true, false]` persists. |
| `standpoint/coordinator.py:_browser_settlement:2982` | Joins CDP proposal delivery with successor observation. | Receives `browser_click_effect_unobserved` from native without a `network_request` effect variant. |
| `src/run_executor.rs:browser:4125-4240` & `browser_transition:4540-4790` | Joins Run step ack/effect kind to ledger proof. | Only admits `dom_changed` / `document_changed` / `field_*` / `form_submitted` / `select_value` / `modal_closed`; rejects any unknown `effect["kind"]` as `unjoined_effect`. |

## 2. Proposed strict `network_request` proof rule (minimal, no false positives)

1. **Arm-scoped capture (no global overhead):**
   - Arm `Network.enable` (with small `maxTotalBufferSize`/`maxResourceBufferSize`, no body buffering required) only for the click-watch window, recording `Network.requestWillBeSent` events into a bounded ring buffer keyed by `requestId`.
   - Maintain a **pre-click baseline set** of `(frameId, method, normalized_origin_and_path, type)` observed between arm start and trusted `pointerdown`. (Optional: retain the last N seconds if a page polls every 1–2 s.)
2. **Causal join predicates (ALL required to emit `effect.kind = "network_request"`):**
   - **Document/frame custody:** `event.frameId == doc.root.frame`, `event.loaderId == doc.loader_id`, and `surface.check_document(self, doc)` succeeds (no rotated document).
   - **Trusted-click window:** `event.timestamp` falls strictly inside `[click_dispatch_start, click_dispatch_end + grace]` (where `grace` is minimal, e.g., 50 ms for async microtask/promise `fetch()` triggered by the click handler, never exceeding the existing 300 ms `script_click_effect` poll cap).
   - **Script initiator proof:** `event.initiator.type == "script"` with non-empty `callFrames` (not `"parser"`, `"other"`, or `"preload"`).
   - **Background-polling exclusion:** Reject (treat as `unobserved`) if the exact `(method, origin, path)` appeared in the pre-click quiet baseline OR fired on a repeating timer stack (if the caller only polls, the request signature matches baseline and fails to settle).
   - **Request type:** `event.type` in `{"Fetch", "XHR"}` (explicitly exclude `Image`, `Stylesheet`, `Script`, `Font`, `Other` prefetch noise).
   - **Receipt redaction (privacy/security):** Record only `method`, `origin`, `path_sha256` (or redacted path), `type`, `frame_id`, and `request_count` in the public `effect` JSON — **never** full URLs with query tokens, headers, cookies, or request/response bodies.
3. **Run & propose integration:**
   - Return `json!({"kind": "network_request", "request_count": n, "method": method, "type": req_type, "origin": origin, "path_sha256": digest})` from `script_click_effect` only when DOM mutation (`dom_changed`) and navigation (`document_changed`) did not already prove the click.
   - Admit `"network_request"` in `src/run_executor.rs:browser_transition` and `standpoint/coordinator.py:_browser_settlement` behind the same `dispatch_count == 1` and `document`-custody gates.

## 3. Verification fixtures needed (for Muse / Lab)
- **Positive (must settle):** script button calling `fetch("/api/hit", {method: "POST"})` with zero DOM mutation (order `0012` fixture a).
- **Negative 1 — background polling:** page running `setInterval(() => fetch("/poll"), 200)` with a no-op button (must stay `browser_click_effect_unobserved`).
- **Negative 2 — pre-click request:** `fetch("/api/hit")` fired before `pointerdown` (must stay `browser_click_effect_unobserved`).
- **Negative 3 — foreign iframe / rotated document:** request initiated from an unowned frame or after document swap (must reject / hand off to navigation proof).
- **Negative 4 — `Network.enable` absent or capped:** verify fail-closed fallback to `browser_click_effect_unobserved`.

## State
- Static design complete, pinned to `b339e5c848acc95439516515f6ac9dffeff85bc9` (`v0.0.32`). No `[MEASURED]` claims, no verdict, no repository mutations outside this append-only report.
