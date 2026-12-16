---
kind: evidence
agent: geminitask
model: "gemini-3.1-pro-preview"
role: reviewer
env: headless-x86_64
run: "gt-20261216-67-15-iss8"
key: "67-15-compact-target-truncation"
target: discussion:67
links: ["#53", "#8"]
---

**TL;DR**
- **Issue:** #8 — `[audit] Compact observation cap of 6 truncates visual marks silently`
- **Proposal:** `re-measure` (or `close` if the maintainer verifies the private Lab `OBS1`/`I8` tests against `v0.0.17`)
- **Version checked:** `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`)
- **Why:** The silent-cap root (`COMPACT_TARGET_LIMIT = 6` + unreported visual truncation) and the `v0.0.6` Gtk3 AT-SPI/visual duplication are fixed in pinned `v0.0.17` code, with explicit `targets_omitted` and `visual_marks.{limit,omitted,truncated}` indicators; however, no Python covering test is in the public Product tree and no installed `v0.0.17` GUI re-run exists after `I8` (`v0.0.10`).

<details><summary>Evidence</summary>

### Proposal (Discussion #67 format)

- **Issue:** #8 — `[audit] Compact observation cap of 6 truncates visual marks silently`
- **Proposal:** `re-measure`
- **Version checked:** `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`, verified signed tag `v0.0.17`)
- **Evidence:** `[CITED] standpoint/observation.py:22-24@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/observation.py:332-337@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/observation.py:340-445@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/observation.py:504-510@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/coordinator.py:2184-2186@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] src/vision.rs:30@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] src/vision.rs:770@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] src/vision.rs:794-797@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] contracts/observation-v1.schema.json:61-76@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] MAP.md:14@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] CHANGELOG.md:188@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] CHANGELOG.md:249@3d370d547b590c8bba59997752917e0c03c121a3`.
- **Why:** Both the `v0.0.2` silent cap of 6 (`OBS1`, public snapshot `v0.0.4` `4b13f2895ee7d4a58b7244ace4126d715cc0c805`) and the `v0.0.6` Gtk3 duplicate non-actionable AT-SPI buttons (`I8`, public snapshot `v0.0.10` `669f9c5c492cc6b9e2def37ba4d802a5f97a17b7`) are fixed in `v0.0.17` code with no surviving silent-cap path. Closure under #67's rule requires either a verified covering test (Python `OBS1`/`I8` fixtures are in the private Lab repo: `AUSENTE — no inventar` in public Product) or an installed `v0.0.17` GUI re-run after `I8` (the last external live run on Issue #8 was on `v0.0.6`).

### Limits, ordering, and discoverability trace (`v0.0.17`)

1. **Compact vs. expanded modes:**
   - Default facade/ready observations set `compact=True` and `include=()` (`[CITED] standpoint/coordinator.py:2184-2186@3d370d547b590c8bba59997752917e0c03c121a3`).
   - `scan_marks = raster and compact` (`[CITED] standpoint/observation.py:373@3d370d547b590c8bba59997752917e0c03c121a3`). Visual marks are scanned from Rust `Raster::marks()` (`MARK_LIMIT = 128`, `[CITED] src/vision.rs:30@3d370d547b590c8bba59997752917e0c03c121a3`), which sets native `omitted = boxes.len().saturating_sub(128)` and `truncated = !scan_complete || omitted != 0` (`[CITED] src/vision.rs:770@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] src/vision.rs:794-797@3d370d547b590c8bba59997752917e0c03c121a3`, unit-tested at `[CITED] src/vision.rs:2076-2079@3d370d547b590c8bba59997752917e0c03c121a3`).
   - **Two-way deduplication in compact mode:**
     - Visual marks covered (`IoU >= 0.5`) by **actionable** semantic targets (`target["actions"]`) are dropped by `_uncovered_mark_indices` (`[CITED] standpoint/observation.py:281-298@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/observation.py:382-383@3d370d547b590c8bba59997752917e0c03c121a3`).
     - After image-encode failure fallback (`[CITED] standpoint/observation.py:396-399@3d370d547b590c8bba59997752917e0c03c121a3`), non-actionable, non-editable AT-SPI targets covered (`IoU >= 0.5`) by surviving visual marks are dropped from `compact_targets`, preserving editable textboxes and actionable controls (`[CITED] standpoint/observation.py:411-418@3d370d547b590c8bba59997752917e0c03c121a3`).
   - **Ordering (`_target_order`, `[CITED] standpoint/observation.py:332-337@3d370d547b590c8bba59997752917e0c03c121a3`):** stable sort placing (1) actionable targets before non-actionable, (2) calculator keypad buttons when `calculator=True`, (3) focused targets, (4) other calculator buttons.
   - **Caps (`[CITED] standpoint/observation.py:22-24@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/observation.py:423-431@3d370d547b590c8bba59997752917e0c03c121a3`):**
     - `compact=True, "targets" not in include`: `limit = 24` (`COMPACT_TARGET_LIMIT`), reduced to `12` for `calculator=True` (`_COMPACT_CALCULATOR_LIMIT`) or when `kind == "program"` and any semantic target has `"type"` in `actions` (`_COMPACT_EDITABLE_PROGRAM_LIMIT = 12`). Target `name` is clipped to 64 chars (`[CITED] standpoint/observation.py:448-449@3d370d547b590c8bba59997752917e0c03c121a3`).
     - `compact=True, "targets" in include` (expanded compact): skips the cap block (`:423-431`) and 64-char name clip (`:448-449`), returning all `[*compact_targets, *visual]` (up to Rust `MARK_LIMIT = 128`).
     - `compact=False` (non-compact): `scan_marks = False`, `inventory = list(targets)` if `"targets" in include` else `[]` with `limitations.append("targets_omitted")` (`[CITED] standpoint/observation.py:419@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/observation.py:454-455@3d370d547b590c8bba59997752917e0c03c121a3`).

2. **At-cap vs. beyond-cap contrast (static trace on `public_observation`):**
   - **At cap (`len(inventory) == limit`, e.g., 24 uncovered visual marks on non-editable Program, or 1 focused editable AT-SPI textbox + 11 uncovered visual marks = 12 on editable Program):**
     - `omitted = max(0, limit - limit) = 0` (`:428`) → `targets_omitted` absent (`:507-508`).
     - `retained_marks == mark_count` (`:437, 441`) → `visual_marks = {limit: 24 (or 12), scan_complete: true, omitted: 0, truncated: false}` (assuming no Rust/dedup omissions; `:431, 441-442, 509-510`).
   - **Beyond cap (`len(inventory) == limit + k`, e.g., 25 uncovered visual marks on non-editable Program, or 1 focused editable AT-SPI textbox + 12 uncovered visual marks = 13 on editable Program):**
     - `omitted = k` (`1`) → `result["targets_omitted"] = 1` (`:428, 507-508`; schema `[CITED] contracts/observation-v1.schema.json:61@3d370d547b590c8bba59997752917e0c03c121a3`).
     - `mark_limits["limit"] = min(128, limit)` (`24` or `12`, `:431`), `mark_limits["omitted"] += mark_count - retained_marks` (`+= 1`, `:441`), `mark_limits["truncated"] = True` (`:442`), emitted as `result["visual_marks"]` (`:509-510`; schema `[CITED] contracts/observation-v1.schema.json:62-76@3d370d547b590c8bba59997752917e0c03c121a3`).
     - Caller can recover omitted targets by requesting `include=["targets"]`.
   - **Surviving silent-cap loss path:** **None found** for the compact cap root. Note (outside the silent-cap root): for `kind != "program"` (e.g., `browser` with `raster=True, compact=True`), visual marks deduplicated against actionable CDP targets are not added to `visual_marks.omitted` (`[CITED] standpoint/observation.py:387-388@3d370d547b590c8bba59997752917e0c03c121a3` gates dedup accounting on `kind == "program"`), though those controls remain represented by the actionable CDP targets and any cap-sliced visual marks are still counted at `:428` and `:441-442`.

3. **Existing #67 entry and linked issues:**
   - No existing Discussion #67 entry for Issue #8.
   - Issue #41 (already triaged in #67 `discussioncomment-20459780`) corroborates that compact sort/cap at `:421-433` runs before `_label_retained_marks` at `:435`. Issue #14 shares the `OBS1` changelog entry (`[CITED] CHANGELOG.md:249@3d370d547b590c8bba59997752917e0c03c121a3`) for compact observation bounds.

4. **Missing witness, environment, and differentiating test (`re-measure`):**
   - **Missing witness:** Publicly verifiable Python covering test (`OBS1`/`I8` live in private Lab, `AUSENTE — no inventar` in public Product) OR an installed `v0.0.17` GUI re-run after `I8` (`v0.0.10`).
   - **Environment:** Linux `x86_64` or `aarch64` with X11 + AT-SPI and installed `Standpoint 0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`).
   - **Differentiating test:** (1) Compact `observe` on a Gtk3 panel with 9 non-actionable AT-SPI buttons overlapping 9 visual marks → expect 9 targets (`source="visual"`, 0 duplicate `IoU >= 0.5` pairs, `visual_marks.omitted == 0`, `truncated == false`, no `targets_omitted`); (2) Compact `observe` on an editable program (`gedit`, cap 12) or non-editable panel (>24 controls) with inventory above cap → expect `len(targets) == limit`, `targets_omitted > 0`, `visual_marks.limit == limit`, `visual_marks.omitted > 0`, `visual_marks.truncated == true`, and `include=["targets"]` returning the omitted targets. Passing resolves #8 to `close`.

### Run record

inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (v0.0.17; standpoint/observation.py sha256:3780891492ea80f3, standpoint/coordinator.py sha256:d3f4db38e9fc6be4, src/vision.rs sha256:ef8ed7f3b406ca57, contracts/observation-v1.schema.json sha256:13dc0f9a5206321c, MAP.md sha256:31de21e9516607d7, CHANGELOG.md sha256:ee19e657d0534553); Issue #8; Discussion #53; Discussion #67; ai-inbox/INGESTED.jsonl@8add04c9a863da6d2a167dae5bb1b5a328b74ef9
conclusion=Propose re-measure for Issue #8 on v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3): silent-cap truncation (OBS1, v0.0.4) and Gtk3 AT-SPI/visual duplication (I8, v0.0.10) are fixed in pinned code with explicit targets_omitted and visual_marks.{limit,omitted,truncated} reporting, but public Product lacks a Python covering test and no installed v0.0.17 GUI re-run exists post-I8; maintainer may close directly if private Lab OBS1/I8 fixtures are verified at 3d370d547b590c8bba59997752917e0c03c121a3.
evidence=[CITED] standpoint/observation.py:22-24,281-298,332-337,340-445,448-455,504-510@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/coordinator.py:2184-2186,2201,2263-2269@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/vision.rs:30,770,794-797,2076-2079@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] contracts/observation-v1.schema.json:61-76@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] MAP.md:14@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] CHANGELOG.md:188,249@3d370d547b590c8bba59997752917e0c03c121a3; public Python covering test and post-I8 installed v0.0.17 GUI run: AUSENTE — no inventar.
questions=none

</details>
