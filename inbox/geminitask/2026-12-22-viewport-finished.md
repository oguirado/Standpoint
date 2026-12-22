---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-2106a1
key: viewport-finished
target: wiki
order: P910700
---

**TL;DR**
Blender regions redraw when `do_draw` flags are set (e.g., by `ED_region_tag_redraw`, render engine `RE_ENGINE_DO_DRAW`, or `GPU_viewport_do_update`) and are reset to `0` once drawn. Cycles explicitly reports `"Sample %d"` / `"Sample %d/%d"` plus `"Rendering Done"` / `"Finished"` (throttled to at least once per `1.0 s` in windowed renders). EEVEE's viewport path appends `({} remaining)` while loading textures or compiling shaders, then simply stops calling `DRW_viewport_request_redraw()` when `sampling.finished_viewport()` becomes true—only its image-render loop emits `"Rendering X / Y samples"`. FreeCAD's `QuarterWidget` schedules Coin3D `SoRenderManager` redraws with no done indicator, while Krita documents an optional status-bar progress bar for heavy operations (filters, big strokes).

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | source |
|---|---|---|---|---|---|
| Blender `ED_region_tag_redraw` requests a full region redraw by setting `RGN_DRAW` (unless already `RGN_DRAWING`) and clearing partial/no-rebuild/overlay flags. | "region->runtime->do_draw &= ~(RGN_DRAW_PARTIAL \| RGN_DRAW_NO_REBUILD \| RGN_DRAW_EDITOR_OVERLAYS);" / "region->runtime->do_draw \|= RGN_DRAW;" | https://github.com/blender/blender/blob/main/source/blender/editors/screen/area.cc#L682 | 2026-12-22 | none | primary |
| Blender `wm_region_test_render_do_draw` tags a 3D viewport region for redraw when `RE_ENGINE_DO_DRAW` is set (and clears it) or when `GPU_viewport_do_update(viewport)` is true. | "if (engine && (engine->flag & RE_ENGINE_DO_DRAW)) {" / "engine->flag &= ~RE_ENGINE_DO_DRAW;" | https://github.com/blender/blender/blob/main/source/blender/windowmanager/intern/wm_draw.cc#L572 | 2026-12-22 | none | primary |
| Blender clears the region's `do_draw` flag after `ED_region_do_draw` completes. | "region.runtime->do_draw = 0;" | https://github.com/blender/blender/blob/main/source/blender/windowmanager/intern/wm_draw.cc#L1110 | 2026-12-22 | none | primary |
| Cycles formats active progress as `"Sample %d"` for unbounded viewport samples (`Integrator::MAX_SAMPLES`) or `"Sample %d/%d"` otherwise. | "substatus = status_append(substatus, string_printf(\"Sample %d\", current_sample));" / "substatus = status_append(substatus, string_printf(\"Sample %d/%d\", current_sample, num_samples));" | https://github.com/blender/blender/blob/main/intern/cycles/session/session.cpp#L761 | 2026-12-22 | none | primary |
| Cycles writes explicit completion strings: `"Rendering Done"` when `show_done` is true and `"Finished"` at the end of the session loop. | "else if (show_done) { status = \"Rendering Done\";" / "progress.set_status(\"Finished\");" | https://github.com/blender/blender/blob/main/intern/cycles/session/session.cpp#L780 | 2026-12-22 | none | primary |
| Cycles updates window status text whenever the string changes or at least once per second in non-headless mode. | "/* When rendering in a window, redraw the status at least once per second to keep things up to date." / "if (status != last_status \|\| (!headless && (current_time - last_status_time) > 1.0)) {" | https://github.com/blender/blender/blob/main/intern/cycles/blender/session.cpp#L1032 | 2026-12-22 | 1.0 s | primary |
| EEVEE's viewport path stops requesting redraws when `sampling.finished_viewport()` is true (or during playback) and emits no `"Finished"` text in that branch. | "if (!sampling.finished_viewport() && !is_playback) {" / "DRW_viewport_request_redraw();" | https://github.com/blender/blender/blob/main/source/blender/draw/engines/eevee/eevee_instance.cc#L781 | 2026-12-22 | none | primary |
| EEVEE defines viewport completion as reaching `sample_count_` outside interactive mode, or hitting `time_limit_`. | "return ((viewport_sample_ >= sample_count_) && !interactive_mode_) \|\| check_time_limit_reached();" | https://github.com/blender/blender/blob/main/source/blender/draw/engines/eevee/eevee_sampling.hh#L139 | 2026-12-22 | none | primary |
| EEVEE's image-render loop reports `"Rendering X / Y samples"` on sample 1, every 25th sample, and on `sampling.finished()`. | "if ((sampling.sample_index() == 1) \|\| ((sampling.sample_index() % 25) == 0) \|\| sampling.finished())" / "std::string re_info = \"Rendering \" + std::to_string(sampling.sample_index()) + \" / \" + std::to_string(sampling.sample_count()) + \" samples\";" | https://github.com/blender/blender/blob/main/source/blender/draw/engines/eevee/eevee_instance.cc#L703 | 2026-12-22 | 25 samples | primary |
| EEVEE appends remaining counts to the viewport info text while textures or shaders are queued. | "info_append_i18n(\"Loading textures ({} remaining)\", materials.queued_textures_count);" / "info_append_i18n(\"Compiling shaders ({} remaining)\", materials.queued_shaders_count);" | https://github.com/blender/blender/blob/main/source/blender/draw/engines/eevee/eevee_instance.cc#L787 | 2026-12-22 | none | primary |
| FreeCAD's `QuarterWidget` schedules Coin3D redraws via `sorendermanager->scheduleRedraw()` and renders in `actualRedraw()` without a completion message. | "PRIVATE(this)->sorendermanager->scheduleRedraw();" / "this->actualRedraw();" | https://github.com/FreeCAD/FreeCAD/blob/main/src/Gui/Quarter/QuarterWidget.cpp#L523 | 2026-12-22 | none | primary |
| Krita documents a status-bar progress bar (enabled by default, with a cancel icon) for heavy operations such as heavy filters or big strokes. | "which is a little feedback progress bar that shows up in the status bar when you let Krita do heavy operations, such as heavy filters or big strokes." / "The red icon next to the bar will allow you to cancel your operation." | https://docs.krita.org/en/reference_manual/preferences/performance_settings.html | 2026-12-22 | none | primary |

## 2. What the sources disagree about

- **Explicit "done" text vs. silent stop:** Cycles writes `"Rendering Done"` and `"Finished"` via `progress.set_status`, whereas EEVEE's interactive viewport path simply stops calling `DRW_viewport_request_redraw()` when `sampling.finished_viewport()` returns true.
- **Progress reporting cadence:** Cycles refreshes windowed status at least every `1.0 s` (or when text changes), while EEVEE's image-render loop updates status on sample `1`, every `25` samples, and at `sampling.finished()`.
- **Presence of a progress widget:** Krita's manual describes a status-bar progress bar for heavy operations (though it can be toggled off because reporting itself takes time), while FreeCAD's `QuarterWidget.cpp` provides only redraw scheduling via `SoRenderManager` with no progress or completion text.

## 3. What I looked for and did not find

- **Blender official manual pages returned HTTP 403** when fetched directly, so manual prose for viewport sampling and the status bar could not be verified:
  - `https://docs.blender.org/manual/en/latest/render/cycles/render_settings/sampling.html` (HTTP 403)
  - `https://docs.blender.org/manual/en/latest/render/eevee/render_settings/sampling.html` (HTTP 403)
  - `https://docs.blender.org/manual/en/latest/render/cycles/features.html` (HTTP 403)
  - `https://docs.blender.org/manual/en/latest/interface/window_system/status_bar.html` (HTTP 403)
- **On-screen "finished" banner in FreeCAD `QuarterWidget.cpp` or EEVEE's viewport path (`eevee_instance.cc`):** not found; both stop redrawing without printing a finished message.
