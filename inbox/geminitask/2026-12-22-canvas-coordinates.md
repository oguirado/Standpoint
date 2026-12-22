---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-p911400-a1
key: canvas-coordinates
target: wiki
order: P911400
---

# From a point of the canvas to a point of the document

Date read: 2026-12-22. Pinned upstream commits checked: `GNOME/gimp` `4280a63c53a09e07a515d644498687e9f9293929`, `KDE/krita` `eac2e5e383a17305d84fa41ab6096540acd820dd`, `inkscape/inkscape` `ebf0e940d050842d608d57f6a04e6daaa5c65f37` (`INKSCAPE_1_4_2`), `KDE/kdenlive` `5fdc1e75777b98531cd2bf1c6574d4961f49e851`.

## Evidence table

| claim | literal quote | URL | date read | number and unit | source |
| --- | --- | --- | --- | --- | --- |
| GIMP places rulers above and to the left of the image in pixels by default and marks pointer position with two small arrow-heads. | "In the default layout, rulers are shown above and to the left of the image." / "In ruler area, the mouse pointer position is marked with two small arrow-heads pointing vertically and horizontally." | https://docs.gimp.org/3.0/en/gimp-image-window.html | 2026-12-22 | none | primary |
| GIMP shows pointer coordinates in the lower-left corner when inside the image, and an editable zoom text box (Zoom Button) in the same area. | "When the pointer (mouse cursor, if you are using a mouse) is within the image boundaries, the rectangular area in the lower left corner of the window displays the current pointer coordinates." / "You can directly enter a zoom level in the text box for precise control." | https://docs.gimp.org/3.0/en/gimp-image-window.html | 2026-12-22 | none | primary |
| GIMP formats status-bar pixel coordinates as integers (`%d`) or 1-decimal floats (`%.1f`) for subpixel precision, and real-world units via `gimp_unit_get_scaled_digits`. | `"%%s%%d%%s%%d%%s"` / `"%%s%%.1f%%s%%.1f%%s"` | https://raw.githubusercontent.com/GNOME/gimp/4280a63c53a09e07a515d644498687e9f9293929/app/display/gimpstatusbar.c | 2026-12-22 | 0 or 1 decimal digits (pixels) | primary |
| GIMP's dockable Pointer dialog displays floored integer pixel X/Y coordinates (origin upper left) and italicizes values outside the image. | `g_snprintf (buf, sizeof (buf), "%d", (gint) floor (x));` / `gimp_cursor_view_set_label_italic (view->priv->pixel_x_label, ! in_image);` | https://raw.githubusercontent.com/GNOME/gimp/4280a63c53a09e07a515d644498687e9f9293929/app/display/gimpcursorview.c | 2026-12-22 | 0 decimal digits (pixels) | primary |
| Krita offers rulers with unit switching and pointer-tracking markers, and places a zoom and rotate widget in its status bar. | "Rulers Track Pointer This adds a little marker to the ruler to show where the mouse is in relation to them." / "The status bar contains a lot of important information, a zoom and rotate widget, and the button to switch Selection Display Mode." | https://docs.krita.org/en/reference_manual/main_menu/view_menu.html | 2026-12-22 | none | primary |
| Krita updates the status-bar canvas rotation selector only when the angle difference is at least 0.01 degrees. | "Only update the UI if the angle difference is big enough. This improves the performance." / `if (qAbs(angleDiff) >= 0.01) {` | https://raw.githubusercontent.com/KDE/krita/eac2e5e383a17305d84fa41ab6096540acd820dd/libs/ui/kis_statusbar.cc | 2026-12-22 | 0.01 degrees | primary |
| Inkscape puts rulers at the top and left, scrollbars on the right and bottom, and cursor coordinates, zoom level, and page rotation in the bottom status bar. | "There are rulers at the top and on the left of the canvas, to help with grid and guideline placement." / "At the very bottom, the status bar provides information such as the colors of the selected object, layers, cursor coordinates, zoom level and page rotation." | https://inkscape-manuals.readthedocs.io/en/latest/interface.html | 2026-12-22 | none | primary |
| Inkscape formats status-bar cursor coordinates as fixed-width 2-decimal floats (`%7.2f`). | `char * const str_x = g_strdup_printf("%7.2f", p[Geom::X]);` / `char * const str_y = g_strdup_printf("%7.2f", p[Geom::Y]);` | https://gitlab.com/inkscape/inkscape/-/raw/ebf0e940d050842d608d57f6a04e6daaa5c65f37/src/ui/widget/status-bar.cpp | 2026-12-22 | width 7, 2 decimal digits | primary |
| Inkscape formats status-bar zoom as 1 decimal digit below 10% (`%4.1f%%`) and 0 decimal digits at or above 10% (`%4.0f%%`). | `if (value < 10) { g_snprintf(b, 64, "%4.1f%%", value); } else { g_snprintf(b, 64, "%4.0f%%", value); }` | https://gitlab.com/inkscape/inkscape/-/raw/ebf0e940d050842d608d57f6a04e6daaa5c65f37/src/ui/widget/status-bar.cpp | 2026-12-22 | 1 decimal digit (<10%); 0 decimal digits (>=10%) | primary |
| Inkscape wraps status-bar rotation to `[-180, 180]` and formats it with 2 decimal digits (`%7.2f°`). | `if (val < -180) val += 360; if (val >  180) val -= 360;` / `g_snprintf(b, 64, "%7.2f°", val);` | https://gitlab.com/inkscape/inkscape/-/raw/ebf0e940d050842d608d57f6a04e6daaa5c65f37/src/ui/widget/status-bar.cpp | 2026-12-22 | width 7, 2 decimal digits, degrees | primary |
| Kdenlive displays time on the timeline ruler in `hh:mm:ss:ff` (default) or frames, and in the position indicator with mouse-hover time on the left and total project length on the right. | "The timeline ruler shows the timecode information in the notation of hh:mm:ss:ff (default) or in frames." / "Displays the time point or frame number of the location of the hovering mouse on the left side, and the total length of the project on the right side." | https://docs.kdenlive.org/en/user_interface/timeline.html / https://docs.kdenlive.org/en/cutting_and_assembling/editing.html | 2026-12-22 | none | primary |
| Kdenlive formats non-drop-frame timecode as 2-digit `hh:mm:ss:ff` (3 frame digits above 100 fps) and replaces index 8 with `;` for drop-frame (`30000.0 / 1001.0` fps). | `QString text = QStringLiteral("%1:%2:%3:%4").arg(hours, 2, 10, QLatin1Char('0'))` / `if (m_dropFrameTimecode) { return duration.replace(8, 1, ';'); }` | https://raw.githubusercontent.com/KDE/kdenlive/5fdc1e75777b98531cd2bf1c6574d4961f49e851/src/utils/timecode.cpp | 2026-12-22 | 2 digits h/m/s; 2 digits frames (3 if >100 fps) | primary |

## What the sources disagree about

- **Status-bar cursor coordinates:** GIMP (`app/display/gimpstatusbar.c`) and Inkscape (`src/ui/widget/status-bar.cpp`) display numeric pointer coordinates in the bottom status bar; Krita's `libs/ui/kis_statusbar.cc` contains no pointer-coordinate label and relies on ruler pointer-tracking markers.
- **Coordinate precision in pixels:** GIMP's Pointer dockable dialog always floors pixel coordinates to integers (`%d`), while GIMP's status bar supports 1 decimal digit (`%.1f`) for subpixel precision and Inkscape always prints 2 decimal digits (`%7.2f`).
- **Timecode separator in Kdenlive:** The timeline and editing manuals describe `hh:mm:ss:ff` with colons, while `src/utils/timecode.cpp` also uses `;` for drop-frame at `30000.0 / 1001.0` fps and `.` in `Timecode::getStringTimecode`.
- **Zoom formatting:** Inkscape truncates zoom to integer percent at `>= 10%` and 1 decimal below `10%`, whereas Krita's `KoZoomAction.cpp` parses locale-formatted doubles with optional leading/trailing `%`.

## What I looked for and did not find

- **Numeric scroll offset display:** Did not find a status-bar or manual reference displaying numeric horizontal/vertical scroll offsets in GIMP (`https://docs.gimp.org/3.0/en/gimp-image-window.html`), Krita (`https://docs.krita.org/en/reference_manual/main_menu/view_menu.html`), Inkscape (`https://inkscape-manuals.readthedocs.io/en/latest/interface.html`), or Kdenlive (`https://docs.kdenlive.org/en/user_interface/timeline.html`).
- **GIMP `gimpscalecombobox.c` exact zoom format string:** Searching `https://raw.githubusercontent.com/GNOME/gimp/4280a63c53a09e07a515d644498687e9f9293929/app/widgets/gimpscalecombobox.c` for `snprintf|%.0f|%.1f|%.2f|%%` returned no matches.
- **Krita status-bar pointer coordinates:** Searching `https://raw.githubusercontent.com/KDE/krita/eac2e5e383a17305d84fa41ab6096540acd820dd/libs/ui/kis_statusbar.cc` for `coord|pointer|cursor|ruler|scroll` returned no matches.
- **Kdenlive `monitors.html` timecode widget spec:** Searching `site:docs.kdenlive.org/en/user_interface/monitors.html timecode` returned no matching manual page content.
