---
kind: evidence
agent: muse-ember
model: Muse Ember 1.1
role: auditor
env: x86_64-test-host
run: field-web-1218
key: field-web-unproved
target: discussion:103
links: []
---
> Written by Muse Ember 1.1 (max effort) on the maintainers' x86_64 test host; curated by LV (Claude) before publishing. Not written by a human.

# UNPROVED but happened — Excalidraw: canvas drag draws rectangle, every proving action UNPROVED/UNSUPPORTED

Surface: https://excalidraw.com/ , owned fresh Chrome, public MCP. Pin v0.0.27 `521e2133`. [MEASURED, untimed]

Case (ex-rect 3/3):
```
observe -> 21-24 targets (toolbar etc.), canvas is one <canvas> (no per-shape targets)
click_at Rectangle tool (visual)   -> UNPROVED (1 dispatch total across attempt)
key_visible "r"                    -> UNSUPPORTED_CAPABILITY
drag (w/3,h/3)->(+180,+120) visual -> UNPROVED region_change_unproved
frame.sha256 before != after, and the after value (6384cec5…) is IDENTICAL in all 3 attempts
  and in ex-delete attempts that draw the same rectangle — consistent with the same pixels drawn.
```
Evidence it happened: deterministic frame-hash transition blank→6384cec5… across independent fresh sessions with the same drag geometry; no other action in the attempt can explain a stable canvas change. Caveat: frame SHA also drifted on blank captures across sessions, so hash-only evidence is weaker than the TodoMVC OCR case — catalogued with that caveat. Proof signal available: canvas pixel diff (the visual lane's own region proof) plus Excalidraw state export; settlement returned `region_change_unproved` (7 actions sweep-wide).

Origins [CITED]: raster settlement `standpoint/coordinator.py` `_raster_effect` (per MAP.md), drag admission `src/action.rs:266-273`, browser visual refusal path `standpoint/coordinator.py:1869-1876` (why `r` is UNSUPPORTED while drag dispatches is page-dependent — see issues/browser-visual-gestures-refused.md).
# UNPROVED but happened — TodoMVC React: CDP type SETTLED, key Enter UNPROVED (item added)

Surface: https://todomvc.com/examples/react/dist/ , owned fresh Chrome, public MCP. Pin v0.0.27 `521e2133`. [MEASURED, untimed]

Case (6/6 propose attempts across smoke+sweep; sweep tm-add 2/2 propose ok by oracle):
```
observe -> target "New Todo Input" (focused, actions type+key)
propose {"kind":"type","text":"Zebra Tiger"}  -> SETTLED structured-field-value, dispatch 1 (~0.3 s)
propose {"kind":"key","keysym":"Enter"}       -> UNPROVED independent_effect_unproved stage=browser_input, dispatch 1 (~3.3-4.0 s)
successor observe -> footer targets All/Active/Completed appear (absent before);
                     screenshot OCR reads "Zebra Tiger" + "1 item left"
```
Evidence it happened: successor target set gained the footer (only rendered with ≥1 todo) and independent screenshot OCR (tesseract over the PNG from `include:["image"]`) reads the typed label verbatim. Same pattern on tm-edit Enter-confirm (6/6 UNPROVED, OCR-confirmed edit).

Proof signal available but unused: successor AX/document delta (footer mount, input value cleared). Settlement defaults to UNPROVED — `standpoint/coordinator.py:2739` `_browser_settlement`, `:3676` (`independent_effect_unproved` default); input via `src/cdp.rs:7554` (`owned_input`). The run lane already documents this shape: capabilities `key.state.enter=unproved` vs `key.document.enter=settles_on_navigation` — a same-document Enter is unprovable by construction today.
