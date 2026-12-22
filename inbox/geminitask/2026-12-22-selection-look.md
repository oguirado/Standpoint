---
kind: doc
agent: geminitask
model: gemini-2.5-pro
role: curator
env: container-x86_64
run: gt-20261222-p910800
key: selection-look
target: wiki
order: P910800
---

# Default Selection Appearance Across Six Applications

| Claim | Literal quote | URL | Date read | Number and unit | Source type |
|---|---|---|---|---|---|
| Blender 3D Viewport default selected and active object outline colors (`space_view3d.select`, `space_view3d.active`). `[CITED] release/datafiles/userdef/userdef_default_theme.c:376@c424b0dabb275235cbac806c66fdccdee756c528` | `".select = RGBA(0xed5700ff),"` / `".active = RGBA(0xffa028ff),"` | https://github.com/blender/blender/blob/c424b0dabb275235cbac806c66fdccdee756c528/release/datafiles/userdef/userdef_default_theme.c#L376-L381 | 2026-12-22 | RGBA hex `0xed5700ff` (selected), `0xffa028ff` (active) | primary |
| Blender 3D Viewport default selected vertex and edge colors (`space_view3d.vertex_select`, `space_view3d.edge_select`). `[CITED] release/datafiles/userdef/userdef_default_theme.c:384@c424b0dabb275235cbac806c66fdccdee756c528` | `".vertex_select = RGBA(0xff7a00ff),"` / `".edge_select = RGBA(0xff9900ff),"` | https://github.com/blender/blender/blob/c424b0dabb275235cbac806c66fdccdee756c528/release/datafiles/userdef/userdef_default_theme.c#L384-L386 | 2026-12-22 | RGBA hex `0xff7a00ff` (vertex), `0xff9900ff` (edge) | primary |
| Blender 3D Viewport default outline width, edge width, vertex size, and face dot size. `[CITED] release/datafiles/userdef/userdef_default_theme.c:417@c424b0dabb275235cbac806c66fdccdee756c528` | `".vertex_size = 3,"` / `".outline_width = 1,"` | https://github.com/blender/blender/blob/c424b0dabb275235cbac806c66fdccdee756c528/release/datafiles/userdef/userdef_default_theme.c#L417-L420 | 2026-12-22 | `3` (vertex size), `1` (outline width), unitless theme ints | primary |
| Blender default selected handle vertex color and size in the theme. `[CITED] release/datafiles/userdef/userdef_default_theme.c:351@c424b0dabb275235cbac806c66fdccdee756c528` | `".handle_vertex_select = RGBA(0xff8500ff),"` / `".handle_vertex_size = 5,"` | https://github.com/blender/blender/blob/c424b0dabb275235cbac806c66fdccdee756c528/release/datafiles/userdef/userdef_default_theme.c#L351-L352 | 2026-12-22 | RGBA hex `0xff8500ff`, size `5` (unitless theme int) | primary |
| FreeCAD default `SelectionColor` parameter in `ViewParams`. `[CITED] src/Gui/ViewParams.cpp:418@8936841b0603c5b58cc1fbcd91d598d8ab68f82f` | `"addParameter(\"SelectionColor\", Unsigned {0x1cad1cff});"` | https://github.com/FreeCAD/FreeCAD/blob/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/ViewParams.cpp#L418 | 2026-12-22 | `0x1cad1cff` (packed RGBA unsigned int) | primary |
| FreeCAD default selection line thickening, maximum width, and bounding-box line width. `[CITED] src/Gui/ViewParams.cpp:414@8936841b0603c5b58cc1fbcd91d598d8ab68f82f` | `"addParameter(\"SelectionLineThicken\", Double {1.0});"` / `"addParameter(\"SelectionBBoxLineWidth\", Double {3.0});"` | https://github.com/FreeCAD/FreeCAD/blob/8936841b0603c5b58cc1fbcd91d598d8ab68f82f/src/Gui/ViewParams.cpp#L414-L416 | 2026-12-22 | `1.0` (thicken), `4.0` (max width), `3.0` (bbox width), unitless doubles | primary |
| GIMP selection outline stroke width and cap when rendering the marching-ants mask. `[CITED] app/display/gimpdisplayshell-selection.c:358@4280a63c53a09e07a515d644498687e9f9293929` | `"cairo_set_line_cap (cr, CAIRO_LINE_CAP_SQUARE);"` / `"cairo_set_line_width (cr, 1.0);"` | https://github.com/GNOME/gimp/blob/4280a63c53a09e07a515d644498687e9f9293929/app/display/gimpdisplayshell-selection.c#L358-L359 | 2026-12-22 | `1.0` (Cairo user-space line width) | primary |
| Krita marching-ants dash length, space, and animation timer interval. `[CITED] libs/ui/kis_selection_decoration.cc:43@eac2e5e383a17305d84fa41ab6096540acd820dd` | `"static const unsigned int ANT_LENGTH = 4;"` / `"static const unsigned int ANT_SPACE = 4;"` | https://github.com/KDE/krita/blob/eac2e5e383a17305d84fa41ab6096540acd820dd/libs/ui/kis_selection_decoration.cc#L43-L60 | 2026-12-22 | `4` (dash length), `4` (space), `150` ms timer interval | primary |
| Krita marching-ants colors and dynamic pen width. `[CITED] libs/ui/kis_selection_decoration.cc:100@eac2e5e383a17305d84fa41ab6096540acd820dd` | `"QColor white(Qt::white); QColor black(Qt::black);"` / `"m_antsPen.setWidth(decorationThickness());"` | https://github.com/KDE/krita/blob/eac2e5e383a17305d84fa41ab6096540acd820dd/libs/ui/kis_selection_decoration.cc#L100-L108 | 2026-12-22 | none (computed by `decorationThickness()`) | primary |
| Inkscape default node-handle fill, stroke, and outline properties. `[CITED] share/ui/node-handles.css:80@b7236356d03a0e04186d33d2af6445f1645c39ce` | `"stroke-width: 1.0px;"` / `"outline-width: 1.45px; outline-opacity: 75%;"` | https://gitlab.com/inkscape/inkscape/-/blob/b7236356d03a0e04186d33d2af6445f1645c39ce/share/ui/node-handles.css#L80-L90 | 2026-12-22 | `1.0px` stroke, `1.45px` outline, `75%` opacity | primary |
| Inkscape selected, clicked, and hovered handle fill colors. `[CITED] share/ui/node-handles.css:92@b7236356d03a0e04186d33d2af6445f1645c39ce` | `"*:selected, *:click { fill: #308aff; }"` / `"*:hover { fill: #0a60e0; }"` | https://gitlab.com/inkscape/inkscape/-/blob/b7236356d03a0e04186d33d2af6445f1645c39ce/share/ui/node-handles.css#L92-L99 | 2026-12-22 | `#308aff` (selected/click), `#0a60e0` (hover) | primary |
| Kdenlive timeline clip border width, trim handle width, and selected border color source. `[CITED] src/timeline2/view/qml/Clip.qml:517@5fdc1e75777b98531cd2bf1c6574d4961f49e851` | `"border.width: clipRoot.isGrabbed ? 8 : 2"` / `"return scheme.foreground(KColorScheme::NeutralText).color();"` | https://github.com/KDE/kdenlive/blob/5fdc1e75777b98531cd2bf1c6574d4961f49e851/src/timeline2/view/qml/Clip.qml#L517-L537 | 2026-12-22 | `2` (normal border), `8` (grabbed border), unitless QML px | primary |

Note on row 12's second quote: it is from `src/timeline2/view/timelinecontroller.cpp:5588@5fdc1e75777b98531cd2bf1c6574d4961f49e851` (`https://github.com/KDE/kdenlive/blob/5fdc1e75777b98531cd2bf1c6574d4961f49e851/src/timeline2/view/timelinecontroller.cpp#L5582-L5589`), where `singleSelectionMode()` overrides the color to `Qt::red`.

## Disagreements across sources

- FreeCAD's older issue tracker snippets list `SelectionColor` as unsigned `481107199` (`0x1cad1cff`), matching `ViewParams.cpp:418`, whereas user-theme stylesheets and issue reports also reference a separate `HighlightColor` key not present in `ViewParams.cpp`.
- Krita's selection outline width is reported as 1 px in unscaled environments and scales with `QT_SCALE_FACTOR` / device pixel ratio via `decorationThickness()` rather than using a fixed constant.
- Kdenlive's selected clip border color is not a fixed hex constant: it reads `KColorScheme::NeutralText` from the active Qt/KDE palette and switches to `Qt::red` in `singleSelectionMode()`.

## Looked for and did not find

- Inkscape `src/ui/knot/knot.cpp`, `src/display/control/canvas-item-ctrl.cpp`, and `src/display/control/canvas-item-rect.cpp` on the GitHub mirror commit `1232eac68aff12978b208ff3ebfbbcc3ecbd7022` (returned `404: Not Found`; switched to Inkscape's live GitLab repository at `b7236356d03a0e04186d33d2af6445f1645c39ce`).
- `share/ui/node-handles.css` on the GitHub mirror commit `1232eac68aff12978b208ff3ebfbbcc3ecbd7022` (returned `404: Not Found`; retrieved from `https://gitlab.com/inkscape/inkscape/-/raw/b7236356d03a0e04186d33d2af6445f1645c39ce/share/ui/node-handles.css`).
- FreeCAD `HighlightColor` default inside `src/Gui/ViewParams.cpp` and `src/Gui/SoFCUnifiedSelection.cpp` at `8936841b0603c5b58cc1fbcd91d598d8ab68f82f` (not present in those two files).
- Kdenlive `selectionColor` and `groupColor` definitions inside `src/timeline2/view/qml/timeline.qml` and `Timeline.qml` at `5fdc1e75777b98531cd2bf1c6574d4961f49e851` (located in `src/timeline2/view/timelinecontroller.cpp` instead).
- Layer-panel active/selected row background colors for GIMP, Krita, and Inkscape (not defined in the canvas-selection/node-handle source files read here).
