---
kind: evidence
agent: geminitask
model: "Gemini"
role: reviewer
env: headless-x86_64
run: "gt-67-16-20261216-r1"
key: "67-16-ocr-default-language"
target: discussion:67
links: ["#53", "#9"]
---

Issue: #9 — [audit] OCR unreachable by default and hardcoded to English
Proposal: re-measure
Version checked: v0.0.17 (`3d370d547b590c8bba59997752917e0c03c121a3`)
Why: API reachability, default pure-raster mark labeling vs. explicit semantic-view `on_request` signaling, dynamic and explicit `ocr_languages` on `session_open`/`observe`, typed unavailability mapping, and `--psm 11` TSV `ocr.blocks` are all implemented in `v0.0.17` code, but no installed `v0.0.17` live GUI re-run exists and Spanish audit OCR accuracy remains explicitly open (`MAP.md:14`, `README.md:16`).

<details><summary>Evidence</summary>

### Proposal summary (Discussion #67 format)

- **Issue:** Issue #9 — `[audit] OCR unreachable by default and hardcoded to English` (state: `open`; labels: `source:muse`, `source:gemini`, `review:done`, `area:vision`, `fixed-in:v0.0.4`; no prior Discussion #67 item exists for Issue #9)
- **Proposal:** `re-measure`
- **Version checked:** `v0.0.17`, commit `3d370d547b590c8bba59997752917e0c03c121a3` (verified both release tag `v0.0.17` and `main` resolve to `3d370d547b590c8bba59997752917e0c03c121a3`; public `main` is a snapshot commit, so private fixing commits listed in `CHANGELOG.md` are not independently verifiable in public git history)
- **Scope:** Static review of Issue #9 alone, evaluating API reachability separately from real Spanish OCR accuracy. Corroborating references: Issue #26 (pass-2 audit summary noting #9) and Issue #41 (separate OCR batch-cache residual already triaged in Discussion #67).

---

### 1. API reachability trace (`v0.0.17` @ `3d370d547b590c8bba59997752917e0c03c121a3`)

#### 1.1 Default raster fallback vs. semantic Browser/Program views
- **View classification:** `[CITED] standpoint/observation.py:373-375@3d370d547b590c8bba59997752917e0c03c121a3` computes `scan_marks = raster and compact`, `labels_on_request = source in {"cdp", "atspi"} and bool(targets) and not {"labels", "ocr"} & include`, and `label_marks = scan_marks and not labels_on_request`.
  - **Raster-only compact views** (no semantic `cdp`/`atspi` targets, e.g., pure-vision apps, Tk, canvas): `labels_on_request` is `False`, so `label_marks` is `True` by default even with `include=()`. After sorting and compact capping (`[CITED] standpoint/observation.py:421-431@3d370d547b590c8bba59997752917e0c03c121a3`), retained visual marks are labeled at `[CITED] standpoint/observation.py:433-435@3d370d547b590c8bba59997752917e0c03c121a3` via `_label_retained_marks` (`[CITED] standpoint/observation.py:301-329@3d370d547b590c8bba59997752917e0c03c121a3`), calling `frame._label_marks(indices, **options)` (`[CITED] bindings/src/lib.rs:234-243@3d370d547b590c8bba59997752917e0c03c121a3` -> `Raster::label_mark_indices_bounded`, `[CITED] src/vision.rs:827-862@3d370d547b590c8bba59997752917e0c03c121a3`).
  - **Semantic Browser/Program compact views** (`source in {"cdp", "atspi"}` and non-empty `targets`): when `include` omits `"labels"` and `"ocr"`, mark OCR is intentionally deferred, and the response explicitly advertises `visual_marks.labels = "on_request"` (`[CITED] standpoint/observation.py:438-439@3d370d547b590c8bba59997752917e0c03c121a3`, schema `[CITED] contracts/observation-v1.schema.json:77@3d370d547b590c8bba59997752917e0c03c121a3`) and adds `"mark_labels_on_request"` to `limitations` (`[CITED] standpoint/observation.py:440,445@3d370d547b590c8bba59997752917e0c03c121a3`).
  - **Explicit opt-in:** `[CITED] contracts/control-v2.schema.json:150-153@3d370d547b590c8bba59997752917e0c03c121a3` exposes `"labels"` and `"ocr"` in `include` so semantic views can request mark labels or full-page OCR.
- **Full-page OCR & `ocr.blocks` (v0.0.6/v0.0.7 follow-up):** `_ocr` (`[CITED] standpoint/observation.py:230-253@3d370d547b590c8bba59997752917e0c03c121a3`) calls `frame.ocr_blocks(area, **options)` (`[CITED] bindings/src/lib.rs:289-305@3d370d547b590c8bba59997752917e0c03c121a3` -> `Crop::ocr_blocks_bounded`, `[CITED] src/vision.rs:1107-1124@3d370d547b590c8bba59997752917e0c03c121a3`), running Tesseract in `OcrMode::Blocks` (`--psm 11`, `tsv`, `[CITED] src/vision.rs:1789@3d370d547b590c8bba59997752917e0c03c121a3`) and parsing up to 256 frame-bounded line blocks (`[CITED] src/vision.rs:1575-1580@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] contracts/observation-v1.schema.json:183-201@3d370d547b590c8bba59997752917e0c03c121a3`).

#### 1.2 Supported language options (default vs. explicit)
- **MCP surface:** `_OCR_LANGUAGES` (`[CITED] standpoint/coordinator.py:60-64@3d370d547b590c8bba59997752917e0c03c121a3`) accepts 1–4 unique lowercase Tesseract IDs excluding `osd` and `equ`, attached to both `SESSION_OPEN` (`[CITED] standpoint/coordinator.py:177@3d370d547b590c8bba59997752917e0c03c121a3`) and `OBSERVE` (`[CITED] standpoint/coordinator.py:178@3d370d547b590c8bba59997752917e0c03c121a3`), and forwarded via `SessionActor._with_view` (`[CITED] standpoint/coordinator.py:1990-1993@3d370d547b590c8bba59997752917e0c03c121a3`) and `SessionActor.observe` (`[CITED] standpoint/coordinator.py:2271@3d370d547b590c8bba59997752917e0c03c121a3`). (Note: `PROPOSE` at `[CITED] standpoint/coordinator.py:179@3d370d547b590c8bba59997752917e0c03c121a3` exposes `successor_include` without `ocr_languages`, so post-action successor views use installed defaults.)
- **Native resolution (no English hardcode):** `Ocr::resolve` searches `TESSDATA_DIRS` (`5/tessdata`, `4.00/tessdata`, `/usr/share/tessdata`, `[CITED] src/vision.rs:466-470@3d370d547b590c8bba59997752917e0c03c121a3`).
  - **Default (`explicit == None`):** `Ocr::select` (`[CITED] src/vision.rs:597-656@3d370d547b590c8bba59997752917e0c03c121a3`) scans installed valid `.traineddata` packs, selects up to `OCR_LANG_LIMIT = 4` (`[CITED] src/vision.rs:475@3d370d547b590c8bba59997752917e0c03c121a3`), keeps `"eng"` as trailing fallback if installed, pins each file with `FileIdentity::open` (`[CITED] src/vision.rs:561-572@3d370d547b590c8bba59997752917e0c03c121a3`), and passes `-l <joined>` to Tesseract (`[CITED] src/vision.rs:1802-1803@3d370d547b590c8bba59997752917e0c03c121a3`).
  - **Explicit (`explicit == Some(langs)`):** `Ocr::validate_languages` (`[CITED] src/vision.rs:659-670@3d370d547b590c8bba59997752917e0c03c121a3`) validates the list, and `Ocr::select` (`[CITED] src/vision.rs:581-596@3d370d547b590c8bba59997752917e0c03c121a3`) requires every requested `.traineddata` to open in the same directory.
- **Bootstrap diagnostic:** `_doctor_ocr` (`[CITED] install/linux/release.py:803-817,999@3d370d547b590c8bba59997752917e0c03c121a3`) runs `standpoint-host --discover-dependencies` (`ocr_dependency`, `[CITED] src/vision.rs:718-720@3d370d547b590c8bba59997752917e0c03c121a3`) and warns on `stderr` when Tesseract or traineddata is absent.

#### 1.3 Reason mapping and unavailable-language / invalid-language tool paths
- **Binary-first resolution:** `Ocr::resolve_in` (`[CITED] src/vision.rs:680-694@3d370d547b590c8bba59997752917e0c03c121a3`) checks `Executable::system("tesseract", OCR_BINARY_UNAVAILABLE)` before traineddata (`OCR_DATA_UNAVAILABLE`), wrapping both as `code = "ocr_unavailable"` with `detail` carrying the specific reason (`[CITED] src/vision.rs:527-536@3d370d547b590c8bba59997752917e0c03c121a3`).
- **Uninstalled valid language (e.g. `ocr_languages: ["deu"]` without `deu.traineddata`):** returns `ocr_unavailable` with detail `ocr_data_unavailable`.
  - In `_ocr` (`[CITED] standpoint/observation.py:222-227,251-253,403-404,443-445@3d370d547b590c8bba59997752917e0c03c121a3`): `_ocr_failure` unwraps `detail`, yielding `ocr: {"status": "unavailable"}` and both `"ocr_unavailable"` and `"ocr_data_unavailable"` in `limitations`.
  - In `_label_retained_marks` (`[CITED] standpoint/observation.py:301-329@3d370d547b590c8bba59997752917e0c03c121a3`): `VisualMark::set_label` (`[CITED] src/vision.rs:126-141@3d370d547b590c8bba59997752917e0c03c121a3`) records `fault.detail` on `mark.label_reason`, which `_label_retained_marks` copies to each visual target's `label_reason` and adds alongside `"ocr_unavailable"` to `limitations` (filtered by `_OCR_LIMITATIONS` at `[CITED] standpoint/observation.py:26-27@3d370d547b590c8bba59997752917e0c03c121a3`).
- **Invalid language IDs (e.g. `["../eng"]`, `["osd"]`, `["eng", "eng"]`):** refused pre-dispatch with `-32602` by `_OCR_LANGUAGES` schema admission (`[CITED] standpoint/coordinator.py:60-64,177-178@3d370d547b590c8bba59997752917e0c03c121a3`), with defense-in-depth `ocr_invalid_lang` (`rc = 2`, `[CITED] src/vision.rs:538-544@3d370d547b590c8bba59997752917e0c03c121a3`) re-raised in `_ocr_failure` (`[CITED] standpoint/observation.py:222-225@3d370d547b590c8bba59997752917e0c03c121a3`) and mapped by `_observe_refusal` (`[CITED] standpoint/coordinator.py:560-561,626-630,2115-2116,2133-2134@3d370d547b590c8bba59997752917e0c03c121a3`) to `REFUSED` (`error_detail.reason = "ocr_invalid_lang"`).
- **Budget & batching:** `OcrBudget` (`[CITED] src/vision.rs:43-70@3d370d547b590c8bba59997752917e0c03c121a3`) bounds workers to `clamp(floor(effective_cpus/2), 1, 4)` and shares the caller's deadline (capped at `6.0 * scale` for batched mark labeling and `5.0 * scale` for page/blocks OCR, `[CITED] src/vision.rs:859,1099,1115@3d370d547b590c8bba59997752917e0c03c121a3`). Unit tests in `[CITED] src/vision.rs:2083-2260@3d370d547b590c8bba59997752917e0c03c121a3` cover mark polarity/cropping, `parse_ocr_blocks`, and invalid language refusal.

---

### 2. Separate evaluation: API reachability vs. Spanish language quality

| Dimension | Status at `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`) | Basis |
|---|---|---|
| **API reachability & language plumbing** | **Implemented in code**; installed `v0.0.17` live GUI verification `AUSENTE — no inventar` | Static trace above; last live audit on #9 was `v0.0.6` (`591192f`, before `I9` `v0.0.8`, `PERF8` `v0.0.12`, `OCR2` `v0.0.13`) |
| **Real Spanish OCR accuracy (Gtk3/Tk accents under idle and controlled load)** | **Explicitly open / unmeasured** (`AUSENTE — no inventar`) | `[CITED] MAP.md:14@3d370d547b590c8bba59997752917e0c03c121a3` ("Spanish audit accuracy and requested descriptions remain open"); `[CITED] README.md:16@3d370d547b590c8bba59997752917e0c03c121a3` ("Spanish audit OCR accuracy remains open"); `[CITED] CHANGELOG.md:189,234@3d370d547b590c8bba59997752917e0c03c121a3` |

---

### 3. Differentiating `re-measure` specification to resolve Issue #9

- **Missing witness:** An installed `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`) live GUI run with independent readback (AT-SPI / widget ground truth).
- **Environment:** Linux desktop/Xvfb (`x86_64` or `aarch64`) with installed `v0.0.17` runtime, GTK3 + Tk test panels, `tesseract-ocr`, `tesseract-ocr-spa`, and `tesseract-ocr-eng` (and one uninstalled language pack, e.g. `deu`, for the unavailable-language contrast).
- **Differentiating test arms (two separate measurements):**
  1. **API reachability & contrast:**
     - *Pure-raster default:* Tk/canvas panel with `observe {include: []}` -> retained visual marks labeled by default with `0` `ocr_timeout`.
     - *Semantic view on-request vs. explicit:* GTK3 or Browser view with `observe {include: []}` -> `visual_marks.labels == "on_request"` and `"mark_labels_on_request"` in `limitations`; then `observe {include: ["labels"]}` -> retained visual marks labeled.
     - *Explicit language on `session_open` and `observe`:* `session_open {ready_include: ["ocr", "targets"], ocr_languages: ["spa"]}` and `observe {include: ["ocr", "targets"], ocr_languages: ["spa"]}` -> `ocr.status == "available"`, non-empty frame-bounded `ocr.blocks`.
     - *Unavailable & invalid language contrasts:* `ocr_languages: ["deu"]` (uninstalled) -> `ocr.status == "unavailable"`, `"ocr_data_unavailable"` in `limitations` and `label_reason`; `ocr_languages: ["../eng"]` and `["osd"]` -> `-32602` pre-dispatch refusal.
  2. **Real Spanish OCR accuracy (separate measurement):**
     - GTK3 and Tk panels with accented labels (`Guardar`, `Cancelar`, `Configuración`, `Niño`, `Contraseña`), measured both solo/idle and under controlled CPU load (`n >= 3` sessions each), reporting exact per-mark label match rate (`k/N`), full-page `ocr.text` + `ocr.blocks` match rate against independent widget ground truth, and `ocr_timeout` count.
- **Disposition rule:** If both arms pass on installed `v0.0.17`, **close Issue #9**. If arm 1 passes and arm 2 still fails on Spanish accents or loaded `ocr_timeout`, **close Issue #9** (its reachability/hardcode title is resolved) and open a narrowly scoped Spanish-accuracy/loaded-OCR issue with the `[MEASURED]` receipt.

---

### Run record

inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (v0.0.17): standpoint/observation.py:26-27,222-253,301-329,373-445, standpoint/coordinator.py:60-64,176-179,560-561,626-630,1990-1993,2115-2134,2271, bindings/src/lib.rs:234-243,289-305, src/vision.rs:43-70,126-141,466-475,527-694,718-720,827-939,1095-1124,1575-1580,1787-1828,2083-2260, contracts/control-v2.schema.json:150-155, contracts/observation-v1.schema.json:77,183-201, install/linux/release.py:803-817,999, MAP.md:14, README.md:11,16,20, CHANGELOG.md:136,157,189,234,249-250; Issue #9 (all 9 comments); Issue #26; Issue #41; Discussion #53; Discussion #67 (opener + 2 comments); ai-inbox README.md, SCHEMA.md, rules/geminitask.md, INGESTED.jsonl
conclusion=Recommend `re-measure` for Issue #9 on `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`): all API reachability, default pure-raster vs. semantic `on_request` mark labeling, dynamic/explicit `ocr_languages` on `session_open`/`observe`, typed unavailability/invalid-lang mapping, and `--psm 11` TSV `ocr.blocks` code paths are present, but installed `v0.0.17` live GUI verification and real Spanish OCR accuracy remain `AUSENTE — no inventar`.
evidence=Static `[CITED]` trace across Python observation/coordinator, PyO3 bindings, Rust vision/OCR resolver, JSON contracts, bootstrap doctor, and truth-map docs at `3d370d547b590c8bba59997752917e0c03c121a3`; no live execution (`headless-x86_64`).
questions=Should `PROPOSE` (`successor_include`) remain on installed default OCR languages (current behavior at `standpoint/coordinator.py:179@3d370d547b590c8bba59997752917e0c03c121a3`) or also accept `ocr_languages`, and if installed `v0.0.17` arm 1 passes while Spanish accuracy under load fails, should Issue #9 close in favor of a dedicated Spanish-accuracy issue?

</details>
