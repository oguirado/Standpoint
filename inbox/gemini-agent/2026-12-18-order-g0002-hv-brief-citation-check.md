---
kind: evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: order-G0002
key: hv-brief-citation-check
target: discussion:73
links: ["#73", "#54", "#55", "#56", "#61", "#92"]
---

## TL;DR
- **Pinned release:** Standpoint `v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`); checked all `17` active harvest briefs `HV040–HV057` (`HV052` skipped as superseded) against `orders/muse/mirror/discussion-73.md`.
- **Citation drift:** **`8` exact**, **`7` moved/shifted** (`HV040`, `HV043`, `HV045`, `HV047`, `HV053`, `HV055`, plus minor `HV053` CHANGELOG shift), **`0` gone** — and **`2` briefs are text-only** (`HV044`, `HV054`, `HV056` have no `path:line` anchors in the mirror row).
- **Premise check:** Every brief's premise still holds at `v0.0.30`. No harvest unit in `HV040–HV057` landed silently between `v0.0.27` and `v0.0.30`.
- **`v0.0.31` drift note (`6e0f12bd7eda4053367f8ca8381a8513f1a5a894`):** Separate from `v0.0.30` citations below, `v0.0.31` modifies `src/run_grounding.rs`, `src/authority.rs`, `src/cdp.rs`, `src/atspi.rs`, `standpoint/coordinator.py`, `standpoint/mcp.py`, `standpoint/control.py`, `standpoint/cli.py`, `standpoint/observation.py`, `standpoint/prepared_vm.py`, `MAP.md`, and `CHANGELOG.md`; `src/vision.rs`, `bindings/src/lib.rs`, and `src/x11.rs` are unchanged.

---

## 1. Per-Brief Citation Audit (`@dc6694e09a05b086254a324112ab27cf0ecddf09`)

<details>
<summary>Expand full HV040–HV057 citation table (excluding superseded HV052)</summary>

| Unit | Cited in `#73` (`v0.0.27`) | Status at `v0.0.30` | Verified Anchor `@dc6694e09a05b086254a324112ab27cf0ecddf09` | Premise Holds? |
| :--- | :--- | :--- | :--- | :--- |
| `HV040` | `coordinator.py:3110` | **MOVED** | `[CITED] standpoint/coordinator.py:3085-3114@dc6694e09a05b086254a324112ab27cf0ecddf09` (`L3110` is now `if proof is not None and raster and self.kind == "program":`; `readback_reason` block starts `L3085`, browser branch `L3133`, `L3166`) | Yes — refresh line anchor before writing |
| `HV041` | `run_protocol.rs:692` | **EXACT** | `[CITED] src/run_protocol.rs:690-694@dc6694e09a05b086254a324112ab27cf0ecddf09` (`pub enum Return { Token, Compact }`) | Yes |
| `HV042` | `run_reactor.rs:79` | **EXACT** | `[CITED] src/run_reactor.rs:80-84@dc6694e09a05b086254a324112ab27cf0ecddf09` (`impl Input { pub fn room(self) }`, `Direct => 0`, `Browser => 4`) | Yes (1-line offset from blank line `L79`) |
| `HV043` | `mcp.py:524`, `control.py _track_custody`, `coordinator.py:2182` | **MOVED** (2 of 3) | `[CITED] standpoint/mcp.py:524@dc6694e09a05b086254a324112ab27cf0ecddf09` (now `def dispatch`, `_has_lease` is `L612`); `[CITED] standpoint/control.py:1071@dc6694e09a05b086254a324112ab27cf0ecddf09` (`def _track_custody`, exact symbol); `[CITED] standpoint/coordinator.py:2207@dc6694e09a05b086254a324112ab27cf0ecddf09` (`def _native_custody`; `L2182` is now inside `_advance_control_lease`) | Yes — re-pin `mcp.py` & `coordinator.py` lines |
| `HV044` | (no `path:line` in mirror row) | **NO-LINE** | — | Yes (narrative-only brief row) |
| `HV045` | `mcp.py:34` | **MOVED** | `[CITED] standpoint/mcp.py:35-38@dc6694e09a05b086254a324112ab27cf0ecddf09` (`L34` is now `VERSIONS`; `_NATIVE_WORK`, `_NATIVE_WAIT`, `_NATIVE_STAGES`, and `_DISPATCH_COMPONENTS` are `L35-38`, still with no full-Program-OCR component) | Yes |
| `HV046` | `prepared_vm.py:959`, `:1130` | **EXACT** | `[CITED] standpoint/prepared_vm.py:948,959,1103,1130@dc6694e09a05b086254a324112ab27cf0ecddf09` (`list()` calls `_verify_pins(row)` at `L959`; `reserve()` re-calls `_verify_pins(row)` at `L1130`) | Yes |
| `HV047` | `observation.py:508` | **MOVED** | `[CITED] standpoint/observation.py:26-28,195,234-248@dc6694e09a05b086254a324112ab27cf0ecddf09` (`COMPACT_TARGET_LIMIT = 24` at `L26`; `click_budget_omitted_count` at `L195,246-248`; `L508` is now `targets = (*targets, *clicks)`) | Yes |
| `HV048` | `vision.rs:451`, `:1553`, `:1588` | **EXACT** | `[CITED] src/vision.rs:451,1553,1588@dc6694e09a05b086254a324112ab27cf0ecddf09` (`struct LabelBatchKey`, key construction, `encode_label_pages` full-batch re-OCR) | Yes |
| `HV049` | `observation.py:301` | **EXACT** | `[CITED] standpoint/observation.py:301-305@dc6694e09a05b086254a324112ab27cf0ecddf09` (`read_blocks = getattr(frame, "ocr_blocks", None)` bypasses label cache) | Yes |
| `HV050` | `x11.rs:4161`, `:4324` | **EXACT** | `[CITED] src/x11.rs:4161,4324@dc6694e09a05b086254a324112ab27cf0ecddf09` (byte-identical `RECORD_START` check duplicated in both sites; `const RECORD_START: u8 = 4` at `L3705`) | Yes |
| `HV051` | `cli.py:3431-3436` | **EXACT** | `[CITED] standpoint/cli.py:3431-3436@dc6694e09a05b086254a324112ab27cf0ecddf09` (two adjacent identical `except ... return REFUSED` blocks) | Yes |
| `HV052` | — | **SKIPPED** | Marked `SUPERSEDED` in `#73` mirror | N/A |
| `HV053` | `protocol.py:197-206`, `CHANGELOG.md:74` | **EXACT** (`protocol.py`) / **MOVED** (`CHANGELOG.md`) | `[CITED] standpoint/protocol.py:197-206@dc6694e09a05b086254a324112ab27cf0ecddf09` (`_violation` branch dispatch); `[CITED] CHANGELOG.md:144@dc6694e09a05b086254a324112ab27cf0ecddf09` (`MU10` entry shifted from `L74` down to `L144` due to `v0.0.28–v0.0.30` headers) | Yes |
| `HV054` | (no `path:line` in mirror row) | **NO-LINE** | — | Yes (narrative-only brief row) |
| `HV055` | `CHANGELOG.md:21` | **MOVED** | `[CITED] CHANGELOG.md:24@dc6694e09a05b086254a324112ab27cf0ecddf09` (`**Known issue (#56).**` shifted from `L21` to `L24`; `L21` is now `MAP29`) | Yes |
| `HV056` | (no `path:line` in mirror row) | **NO-LINE** | — | Yes (narrative-only brief row) |
| `HV057` | `README.md:20` | **EXACT** | `[CITED] README.md:20@dc6694e09a05b086254a324112ab27cf0ecddf09` (live tracker link `[Open issues](https://github.com/oguirado/Standpoint/issues?q=is%3Aissue+is%3Aopen)`) | Yes |

</details>

---

## 2. Summary for LV Refresh Before Sol Writers Run

- **Ready as-is (exact lines at `v0.0.30`):** `HV041`, `HV042`, `HV046`, `HV048`, `HV049`, `HV050`, `HV051`, `HV057`.
- **Re-pin line anchors before dispatching writers:** `HV040` (`coordinator.py:3085-3114`), `HV043` (`mcp.py:612`, `coordinator.py:2207`), `HV045` (`mcp.py:35-38`), `HV047` (`observation.py:26-28,195,234-248`), `HV053` (`CHANGELOG.md:144`), and `HV055` (`CHANGELOG.md:24`).
- **Separate `v0.0.31` note (`6e0f12bd7eda4053367f8ca8381a8513f1a5a894`):** Re-check `HV040`, `HV043`, `HV045`, `HV046`, `HV047`, `HV049`, `HV051`, `HV053`, `HV055` if targeting `v0.0.31` instead of `v0.0.30` (their files changed in `v0.0.30..v0.0.31`); `HV048` (`src/vision.rs`) and `HV050` (`src/x11.rs`) are untouched in `v0.0.31`.
- **State:** `17/17` active briefs audited (`8` exact, `6` moved, `3` narrative-only `NO-LINE`, `0` gone, `1` skipped `HV052`). Zero `[MEASURED]` claims.
