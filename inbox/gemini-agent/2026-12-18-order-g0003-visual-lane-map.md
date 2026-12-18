---
kind: evidence
agent: gemini-agent
model: gemini-2.5-pro
role: architect
env: cloud-workspace
run: order-G0003
key: visual-lane-map
target: discussion:123
links: ["#123", "#10", "#54", "#56", "#69", "#76", "#103"]
---

## TL;DR
- **Pinned release:** Standpoint `v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`), mapping the Visual lane end to end: `perception → marks/OCR → offered actions → dispatch → effect proof → settlement`.
- **Two structural bottlenecks:** (1) OCR batch caching (`LabelBatchKey`) re-OCRs every page on any miss, while `ocr_blocks` bypasses the label cache; (2) `RasterProof::program_click` only accepts unnamed buttons (`name == ""`), and `Grounding` rejects multi-step visual chaining when initial reference pixels shift (`stale_region`).
- **Best visual-memory attachment point:** Keyed on `(host, session, control_epoch, geometry_epoch)` alongside `CachedLabelBatch` in `src/vision.rs` (for read-only perception reuse) and `Grounding::committed` in `src/run_grounding.rs` (for post-step baseline advancement).
- **Separate `v0.0.31` drift note (`6e0f12bd7eda4053367f8ca8381a8513f1a5a894`):** `src/vision.rs`, `bindings/src/lib.rs`, and `src/x11.rs` are unchanged in `v0.0.31`; `src/run_grounding.rs`, `src/authority.rs`, `standpoint/observation.py`, and `MAP.md` changed and should be re-pinned if designing against `v0.0.31`.

---

## 1. End-to-End Visual Lane Map (`@dc6694e09a05b086254a324112ab27cf0ecddf09`)

Secondary role: `reviewer`.

<details>
<summary>Expand stage-by-stage cited architecture table</summary>

| Stage | Primary Implementation (`@dc6694e09a05b086254a324112ab27cf0ecddf09`) | What Happens | Key Bound / Guard |
| :--- | :--- | :--- | :--- |
| 1. Perception (X11 capture) | `[CITED] src/x11.rs:866,897,938@dc6694e09a05b086254a324112ab27cf0ecddf09` (`captured`, `capture_rectangle`, `capture_image`); `[CITED] bindings/src/lib.rs:869@dc6694e09a05b086254a324112ab27cf0ecddf09` (`Frame::capture`) | Captures owned X11 window RGB buffer with witness metadata; `HoverDamage` (`[CITED] src/x11.rs:1380-1402@dc6694e09a05b086254a324112ab27cf0ecddf09`) arms DAMAGE 1.0 `RawRectangles` subscription on the deepest paintable window (`HOVER_DAMAGE_TEARDOWN = 100 ms` at `L1348`). | Owner-checked hit; DAMAGE wake never creates a sample (`[CITED] src/authority.rs:11096-11098@dc6694e09a05b086254a324112ab27cf0ecddf09`). |
| 2. Visual marks & OCR | `[CITED] src/vision.rs:727,734,783-806@dc6694e09a05b086254a324112ab27cf0ecddf09` (`marks`, `label_marks*`); `[CITED] bindings/src/lib.rs:267,343,349,410,430@dc6694e09a05b086254a324112ab27cf0ecddf09` (`visual_marks`, `ocr_budget`, `marks`, `ocr`, `ocr_blocks`); `[CITED] standpoint/observation.py:298-305,512-519@dc6694e09a05b086254a324112ab27cf0ecddf09` | Extracts visual marks only on compact inventory (`scan_marks = compact and "click_at" in raster_actions`). Labels are cached under whole-batch `LabelBatchKey` (`[CITED] src/vision.rs:451-472@dc6694e09a05b086254a324112ab27cf0ecddf09`). Full-frame `ocr_blocks` (`observation.py:303-305`) bypasses `CachedLabelBatch`. | `COMPACT_TARGET_LIMIT = 24` (`observation.py:26`); `_OCR_MARK_TEXT_LIMIT = 128` (`observation.py:33`); any page miss in `LabelBatchKey` re-OCRs all pages (`src/vision.rs:1553,1588`). |
| 3. Offered actions | `[CITED] standpoint/observation.py:21,220,368,460,506-513@dc6694e09a05b086254a324112ab27cf0ecddf09`; `[CITED] MAP.md:18,22,118-121@dc6694e09a05b086254a324112ab27cf0ecddf09` | Publishes `RASTER_ACTIONS = ("click_at", "key_visible", "type_visible", *POINTER_ACTIONS)` when `raster.get("pointer") is True`. Visual marks get `source="visual"`, `actions=["click_at"]`. `labels_on_request` skips automatic OCR when `source in {"cdp","atspi"}` and `include` omits `labels`/`ocr`. | `click_at` / `type_visible` / `key_visible` gated on `region_changed`; `select_window` on `state_changed`. |
| 4. Dispatch (staging & hover) | `[CITED] src/authority.rs:10270-10282@dc6694e09a05b086254a324112ab27cf0ecddf09` (`StagedRasterClick`); `[CITED] MAP.md:22,41@dc6694e09a05b086254a324112ab27cf0ecddf09`; `[CITED] src/run_grounding.rs:75,567-569,606,769-786,2307@dc6694e09a05b086254a324112ab27cf0ecddf09` | Stages pointer hit, window geometry, and optional `HoverQualification` before motion. In `standpoint_run`, `Template` guards (`run_grounding.rs:567-569,786,2307`) require byte-exact pixel match against the captured baseline before dispatch, else refuse `stale_region`. | `HoverDamage` must be armed before motion; `stale_region` prevents clicking shifted coordinates. |
| 5. Effect proof | `[CITED] src/authority.rs:11098-11110@dc6694e09a05b086254a324112ab27cf0ecddf09` (`RasterDwell`), `L11257-11270` (`RasterProof`), `L11375-11395` (`program_click`, `changed`); `L8057` (`program_click_feedback`) | `RasterProof` holds `before_rgb`, `pre_input_rgb`, `hover_tail`, `receiver`, `successor_basis`, `ax_fallback`, and `browser_readback`. `changed()` verifies `RasterHoverTail` equality with `pre_input_rgb` before delegating to `RasterComparator`. `program_click()` restricts positional click proof to `receiver.is_none()` or unnamed buttons (`role == "button" && name == ""`). | Missing `hover_tail` match or unproved region diff returns `Unproved("region_change_unproved")` (`src/authority.rs:9939,10085,12817,12834`). |
| 6. Settlement & baseline commit | `[CITED] src/run_grounding.rs:1053,1524-1540@dc6694e09a05b086254a324112ab27cf0ecddf09` (`Grounding::committed`); `[CITED] MAP.md:40-41@dc6694e09a05b086254a324112ab27cf0ecddf09` | On terminal `StepStatus::Settled` (or `Passed`), `Grounding::committed` consumes `pending`, checks `window.check()`, encodes receipt, and advances the live baseline frame. Failures do not re-issue input or advance the baseline. | Keeps durable prefix exact; `UNPROVED` halts prefix advancement. |

</details>

---

## 2. Where a Visual Memory Could Attach (Design, Not Measurement)

1. **Perception / OCR reuse layer (`src/vision.rs:451-472`):** `CachedLabelBatch` already tracks `(host, session, control_epoch, geometry_epoch, image, directory, languages, traineddata, segmentation, whitelist, pages)`. Replacing the whole-batch key with **per-crop keys** (`LabelPageKey` + content digest) allows a bounded visual memory to persist unchanged labels across frames and share hits with `ocr_blocks` (`standpoint/observation.py:301-305`).
2. **Post-step baseline transition (`src/run_grounding.rs:1524-1540`):** `Grounding::committed` is the single seam where a verified action advances `self.frame()`. A scoped visual memory recording `(before_region_sha256, action_point, after_region_sha256, control_epoch, geometry_epoch)` could attach here **without** weakening `stale_region` pre-motion guards (`L567-569`, `L2307`).
3. **Mark-to-target stability hints (`standpoint/observation.py:512-519`):** Attaching bounded geometric/label hashes to `_visual_targets` output is safe as an advisory hint only (never as authority to skip `Template::find` or owner hit-testing).

---

## 3. Proof Signals That Exist in Code but Are Unused or Narrowly Gated

- **X11 `DAMAGE` events (`src/x11.rs:1380-1402`):** Used for pre-motion hover qualification and wake hints, **not** accepted as a standalone effect sample (`src/authority.rs:11096-11098` explicitly comments that a wake never creates a sample because DAMAGE misses some child/overlay transitions).
- **Named Program buttons (`src/authority.rs:11375-11387`):** `RasterProof::program_click` excludes buttons whose AT-SPI `name` is non-empty (`name == Some("")`), forcing those clicks onto stricter semantic/AX readback even when pixels visibly transition (related to `#69`).
- **`ax_fallback` reasons (`src/authority.rs:11268`):** Recorded on `RasterProof` and projected to `result["effect"]["ax_fallback"]` for diagnostic visibility, but does not unlock region-only fallback for named controls.
- **`ocr_blocks` vs `CachedLabelBatch` (`standpoint/observation.py:301-305`):** Full-frame OCR output is not fed back into the per-mark label cache, so text already recognized in a full-frame pass cannot be reused by mark-labeling.

---

## 4. Open Questions (Not Guessed)

- Should visual memory survive across `control_epoch` transitions, or reset strictly per `control_epoch` / `geometry_epoch`?
- For `standpoint_run` multi-step visual chaining (`#76`), what exact bounding predicate distinguishes a harmless unrelated repaint outside the target region from a stale coordinate shift?
- On `v0.0.31` (`6e0f12bd7eda4053367f8ca8381a8513f1a5a894`), how do the `+183/-63` edits in `src/run_grounding.rs` and `+147/-53` edits in `src/authority.rs` change `Grounding::committed` and `RasterProof`? (Needs a separate `v0.0.31` delta audit if Astra targets `v0.0.31`.)
- **State:** `G0003` complete at `v0.0.30` (`dc6694e09a05b086254a324112ab27cf0ecddf09`), all 6 pipeline stages `[CITED]`, zero `[MEASURED]` claims.
