---
kind: evidence
agent: geminitask
model: "Gemini"
role: reviewer
env: headless-x86_64
run: "gt-67-27-20261216-r1"
key: "67-27-browser-history"
target: discussion:67
links: ["#53", "#28"]
---
Issue: #28 — [browser] Back/forward history inexpressible: alt+left/right rejected, no tab_url
Proposal: re-measure (corroborating and extending https://github.com/oguirado/Standpoint/discussions/67#discussioncomment-20459780)
Version checked: v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3)
Why: Public vocabulary, dynamic per-tab history projection, CDP entry-ID navigation and url_sha256 readback are implemented in pinned code (shipped as I28 in v0.0.10), but the only in-module Rust test covers the pure navigation_history helper rather than end-to-end Page.navigateToHistoryEntry or tab_projection, and live installed alt+left/alt+right execution is AUSENTE — no inventar.

<details><summary>Evidence</summary>

### Update anchor and new observations

- **Existing #67 item:** https://github.com/oguirado/Standpoint/discussions/67#discussioncomment-20459780 (Muse proposed `re-measure` for Issue #28 at `v0.0.17`, noting `tab_url` 302 passed 5/5 live while `alt+left`/`alt+right` remained unrun).
- **New static observations added here:** (1) public `VisualKeysym` schema admission and explicit `alt+f4`/`alt+up` pre-dispatch blocking; (2) exact `navigation_history` neighbor-filtering rules and `browser_url` constraints; (3) full dynamic-hiding matrix across `tab_projection`, `OwnedBrowser.tab_command`, and `OwnedBrowser.execute`; (4) `effect.tab_change.url_sha256` settlement readback path; (5) `CHANGELOG.md`/`MAP.md` release-lineage check; and (6) exact scope boundary of the in-module Rust test at `src/cdp.rs:7918`.

### Revision, issue state and release lineage

- **Pinned revision:** `v0.0.17` tag and `main` both resolve to `3d370d547b590c8bba59997752917e0c03c121a3`.
- **Issue #28 state:** `open`, title `[browser] Back/forward history inexpressible: alt+left/right rejected, no tab_url` (1 comment: `v0.0.7` review).
- **Public fix lineage:** `[CITED] CHANGELOG.md:172,187@3d370d547b590c8bba59997752917e0c03c121a3` records **I28** under `0.0.10` (public snapshot `669f9c5c492cc6b9e2def37ba4d802a5f97a17b7`; individual integration commits `3e1f157` and `0eed539` are private).
- **Truth-map qualification:** `[CITED] MAP.md:16@3d370d547b590c8bba59997752917e0c03c121a3` lists `Owned Browser actions` with installed click/stale-refusal, CLK3, and DMOB evidence, and records no installed qualification for `owned_tab_input` or history traversal.
- **Linked corroboration:** Issue #45 (`open`) documents redirect settlement limits (`meta`-refresh/JS redirects) relevant if a history entry lands on a client-redirected document.

### Public shortcut vocabulary, per-tab eligibility and readback trace

1. **Public shortcut vocabulary and negative-chord guard**
   - `[CITED] contracts/decision-v1.schema.json:59-63@3d370d547b590c8bba59997752917e0c03c121a3` (`VisualKeysym`) and `[CITED] standpoint/coordinator.py:70,205-209@3d370d547b590c8bba59997752917e0c03c121a3` (`_FacadeRegistry`) admit case-insensitive `alt+left` and `alt+right` on `key_visible`, removing the historical `-32602 /action/keysym invalid` schema rejection.
   - `[CITED] standpoint/coordinator.py:571-572@3d370d547b590c8bba59997752917e0c03c121a3` maps `_TAB_KEYS = {"ctrl+t": "open", "ctrl+w": "close", "ctrl+tab": "switch", "alt+left": "back", "alt+right": "forward"}`.
   - `[CITED] standpoint/coordinator.py:1093-1094,2449-2450,2994-2995@3d370d547b590c8bba59997752917e0c03c121a3` (`OwnedBrowser.blocks_visual_key`) explicitly rejects `alt+f4` and `alt+up` before dispatch (`-32602 /action/keysym unavailable` in `_check_action`, `UNSUPPORTED_CAPABILITY` in `propose`).
   - `[CITED] standpoint/coordinator.py:1097-1108@3d370d547b590c8bba59997752917e0c03c121a3` (`OwnedBrowser.tab_command`) intercepts `alt+left` and `alt+right` as `("back"|"forward", {"kind": "tab_key", ...})` even when `tabs is None`, preventing unoffered history chords from falling through to raw X11 `key_visible`. `type_visible` with `http://` or `https://` maps to `tab_url` only when `tabs["tab_url"]` is true.

2. **History filtering and dynamic hiding conditions**
   - `[CITED] src/cdp.rs:4041-4046@3d370d547b590c8bba59997752917e0c03c121a3` queries `Page.getNavigationHistory` (`ReadQuery::History`, `[CITED] src/cdp.rs:590@3d370d547b590c8bba59997752917e0c03c121a3`) during `owned_document` whenever `self.port.tabs.is_some()` and passes the reply to `navigation_history(&history, &frame_url)`.
   - `[CITED] src/cdp.rs:1934-1980@3d370d547b590c8bba59997752917e0c03c121a3` (`navigation_history`):
     - Empty `entries` accepts only `currentIndex` in `-1 | 0` and returns `(None, None, None)`; out-of-range or non-integer `currentIndex` fails with `invalid_cdp_reply`.
     - Requires `entries[currentIndex].url == current_url` (else `rotated_document`).
     - Populates `history_back` (`index - 1`) and `history_forward` (`index + 1`) only when `id != current_id` and `browser_url(url).is_ok()`.
   - `[CITED] src/cdp.rs:1797-1828@3d370d547b590c8bba59997752917e0c03c121a3` (`browser_url`) admits only `about:blank` or valid `http`/`https` URLs up to 8192 bytes with no backslash, `@`, whitespace, or control characters; non-web schemes (such as `chrome:` or `file:`) are filtered out.
   - `[CITED] src/cdp.rs:4077-4105@3d370d547b590c8bba59997752917e0c03c121a3` (`ProfilePort::tab_projection`, invoked at `[CITED] src/authority.rs:2677@3d370d547b590c8bba59997752917e0c03c121a3`) dynamically advertises:
     - `alt+left` in `tab_shortcuts` **only if** `key && doc.tab_selected && doc.history_back.is_some()`.
     - `alt+right` in `tab_shortcuts` **only if** `key && doc.tab_selected && doc.history_forward.is_some()`.
     - `tab_url` **only if** `typing && doc.tab_selected && doc.root.url == "about:blank"`.
   - `[CITED] standpoint/coordinator.py:2275-2293@3d370d547b590c8bba59997752917e0c03c121a3` projects `tab_shortcuts` and `tab_url` into observation `capabilities`, adding `key_visible` when `tab_shortcuts` is non-empty and `type_visible` when `tab_url` is true.

3. **Execution, settlement and URL readback**
   - Pre-dispatch guard: `[CITED] standpoint/coordinator.py:1118-1119@3d370d547b590c8bba59997752917e0c03c121a3` refuses any `tab_key` missing from `observation.browser_tabs["tab_shortcuts"]` with `UNSUPPORTED_CAPABILITY` before native dispatch; `[CITED] src/cdp.rs:4211-4214@3d370d547b590c8bba59997752917e0c03c121a3` enforces the same guard natively.
   - Native dispatch and settlement: `[CITED] src/authority.rs:2756-2769@3d370d547b590c8bba59997752917e0c03c121a3` -> `[CITED] src/cdp.rs:4107-4147,4202-4219@3d370d547b590c8bba59997752917e0c03c121a3` arms `NavigationWake::ExactUrl(Some(entry.url.clone()))` and calls `Page.navigateToHistoryEntry` with `entryId`. `[CITED] src/cdp.rs:4251-4262,4287-4292@3d370d547b590c8bba59997752917e0c03c121a3` settles when `ids == before && after.tab_selected && after.same_page(doc) && after.history_entry == Some(entry_id)` (covering BFCache/SPA restores without requiring a new loader) and emits `proof["url_sha256"] = digest(after.root.url + urlFragment)`.
   - Python proof check and readback: `[CITED] standpoint/coordinator.py:1172-1182,1724-1725@3d370d547b590c8bba59997752917e0c03c121a3` verifies `before_document_id != after_document_id`, `delta == 0`, and `wire.sha256(effect.get("url_sha256"))`, publishing `result["effect"]["tab_change"]` (with `operation`, `before_count`, `after_count`, `url_sha256`). Note that readback is a SHA-256 digest (`url_sha256`) rather than a plaintext URL.

### Valid neighbor vs. no legal neighbor contrast

| State | `tab_shortcuts` / `tab_url` advertisement | Dispatch outcome |
|---|---|---|
| Selected tab (`key=true`), adjacent entry passes `id != current_id && browser_url(url).is_ok()` | `alt+left` and/or `alt+right` advertised (`src/cdp.rs:4090-4097`) | `Page.navigateToHistoryEntry` dispatched; settles on `after.history_entry == Some(entry_id)` with `effect.tab_change.url_sha256` |
| No legal neighbor (boundary, empty `entries`, `chrome:`/`file:` neighbor, `id == current_id`, unselected tab, or `key=false`) | Direction dynamically hidden from `tab_shortcuts` (`src/cdp.rs:1963-1979,4090-4097`) | Intercepted by `tab_command` (`coordinator.py:1100-1104`, no X11 fallback); refused pre-dispatch with `UNSUPPORTED_CAPABILITY` (`coordinator.py:1118-1119`, `src/cdp.rs:4211-4214`) |
| Loaded HTTP(S) page vs. `about:blank` (`typing=true`, selected tab) | `tab_url=true` only on `about:blank`, `tab_url=false` on loaded pages (`src/cdp.rs:4102`) | `type_visible` URL navigation routed only when `tab_url=true` (`coordinator.py:1105-1107`) |

### In-module pinned history test coverage

- **Named test:** `[CITED] src/cdp.rs:7918-7973@3d370d547b590c8bba59997752917e0c03c121a3` — `issue_28_navigation_history_binds_current_and_filters_neighbors`.
- **What it covers:** Pure unit checks on `navigation_history(&history, current_url)`: valid neighbors (`about:blank` back, `https://example.test/page#entry` forward), filtering of illegal `chrome:` and `file:` neighbors, duplicate `id == current_id` filtering, `rotated_document` on URL mismatch, `invalid_cdp_reply` on invalid `currentIndex` or non-integer `id`, and empty `entries` with `currentIndex` `-1`/`0`.
- **Coverage gap:** It does **not** exercise `tab_projection`, `owned_tab_input` / `Page.navigateToHistoryEntry`, `url_sha256` proof generation, or Python `OwnedBrowser` dispatch/refusal.

### Missing witness for closure (`re-measure`)

- **Missing witness:** Installed live-browser run on `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`) exercising `alt+left`/`alt+right` and dynamic hiding — `AUSENTE — no inventar`.
- **Required environment:** Graphical Linux (`x86_64` or `aarch64`) with installed `Standpoint 0.0.17`, owned Chrome, and a loopback HTTP server (not available in this headless review environment).
- **Differentiating test (extending `discussioncomment-20459780`):** On `n=3` fresh sessions, verify (a) `about:blank` offers `tab_url=true` and hides `alt+left`/`alt+right`; (b) navigating to A flips `tab_url=false` and offers `alt+left` (to `about:blank`) while hiding `alt+right`; (c) clicking A->B->C then running `alt+left` (B: both directions offered), `alt+left` (A), `alt+right` (B), and a fresh click (truncating forward history and hiding `alt+right`) settles with `effect.tab_change.url_sha256` matching the expected destination URL; (d) proposing an unoffered direction returns `UNSUPPORTED_CAPABILITY` pre-dispatch (`dispatch_count == 0`) without fencing the session; and (e) `alt+f4`/`alt+up` return `-32602` pre-dispatch.

### Run record

inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (v0.0.17): standpoint/coordinator.py, src/cdp.rs, src/authority.rs, contracts/decision-v1.schema.json, MAP.md, CHANGELOG.md; Issue #28; Issue #45; Discussion #53; Discussion #67 (through discussioncomment-20460717)
conclusion=Proposal: re-measure for Issue #28 at v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3), corroborating discussioncomment-20459780 with full schema-to-CDP trace, dynamic-hiding/filtering conditions, and the exact unit-only scope of issue_28_navigation_history_binds_current_and_filters_neighbors
evidence=[CITED] contracts/decision-v1.schema.json:59-63@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/coordinator.py:70,205-209,571-572,1093-1108,1118-1119,1172-1182,1724-1725,2275-2293,2449-2450,2994-2995@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/cdp.rs:590,1797-1828,1934-1980,4041-4046,4077-4105,4107-4147,4202-4219,4251-4262,4287-4292,7918-7973@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/authority.rs:2677,2756-2769@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] MAP.md:16@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] CHANGELOG.md:172,187@3d370d547b590c8bba59997752917e0c03c121a3
questions=none

</details>
