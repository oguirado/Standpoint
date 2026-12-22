---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-231130-p560200-b7f
key: hands-gimp
target: wiki
order: P560200
---

# Exact work by hand and keyboard in GIMP 2.10 and 3.0

TL;DR: Verified from the official GIMP 2.10 and 3.0 English manuals (`docs.gimp.org`) read on 2026-12-22. Twelve rows cover the requested exact tasks with verbatim quotes, URLs, numbers, and units. Where the downloaded manual pages did not state a default key binding (such as the 100 % zoom shortcut or `From Path` shortcut) or raw GitLab source files returned errors, those gaps are listed in Section 3 with every URL tried.

## 1. Exact task table (GIMP 2.10 and 3.0, Linux factory settings)

| Goal | Keys or menu path in order | Where the number is typed | What the screen shows when it worked | Literal quote (two lines at most) | URL | Date read | Number and unit | Source type |
|---|---|---|---|---|---|---|---|---|
| Select by rectangle | `Tools → Selection Tools → Rectangle Select` or `R` | Tool Options (see row 4) | Dotted line ("marching ants") outlines the selection | "by using the keyboard shortcut R ." / "When the mouse button is relaxed, a dotted line (“marching ants”) outlines the selection." | https://docs.gimp.org/2.10/en/gimp-tool-rect-select.html | 2026-12-22 | none | primary |
| Select by colour | `Tools → Selection Tools → By Color Select` or `Shift+O`, click image pixel | Drag after click adjusts threshold; Tool Options `Threshold` | Selected non-contiguous pixel regions outlined | "By pressing the Shift + O keyboard shortcut." / "You can move the selection outline with the arrow keys, not with the mouse." | https://docs.gimp.org/3.0/en/gimp-tool-by-color-select.html | 2026-12-22 | none | primary |
| Select by path | `Tools → Paths` or `B`, then `Selection from Path` button (Tool Options) or `Paths to Selection` button (Paths dialog) | none (anchors placed by clicks) | Path converted into a selection | "By pressing the B keyboard shortcut." / "You can use the Selection from Path button or the Path to Selection button in the Paths dialog to convert the path to a Selection." | https://docs.gimp.org/3.0/en/gimp-tool-path.html | 2026-12-22 | none | primary |
| Set exact size and position of a selection | Activate `Rectangle Select` (`R`), open `Windows → Dockable Windows → Tool Options`, edit fields, press `Enter` (or click inside selection) | `Position` (X, Y) and `Size` (W, H) text fields in Tool Options | Selection updates and exits editing mode on commit | "These two text fields contain the current horizontal and vertical coordinates of the upper left corner of the selection." / "After creating and modifying the selection, you will have to exit this editing mode (and commit any changes). You can do this with a single click inside the selection or by pressing the Enter key." | https://docs.gimp.org/3.0/en/gimp-tool-rect-select.html | 2026-12-22 | none (default ruler unit is `pixels` per `gimp-image-window.html`) | primary |
| Move a layer or a selection by exact pixels | Selection: Move tool (`M`), `Arrow` keys (or `Shift+Arrow`). Layer content: `Layer → Transform → Offset…` or `Shift+Ctrl+O` | `Offset X, Y` text boxes in the `Offset` dialog (for layer content); arrow keys for selection | Selection center cross and outline shift; layer content shifts right/down for positive X/Y | "You can also use the arrow keys to move selections precisely. Then, holding down the Shift key moves then by increments of 25 pixels." / "You can access this command from the main menu through Layer → Transform → Offset… . You can also access it by using the keyboard shortcut Shift + Ctrl + O ." | https://docs.gimp.org/2.10/en/gimp-tool-move.html / https://docs.gimp.org/3.0/en/gimp-layer-offset.html | 2026-12-22 | `25 pixels` (Move tool `Shift+Arrow`); default unit `pixels` (`Offset`) | primary |
| Fill with the foreground colour | `Edit → Fill with FG Color` or `Ctrl+,` | none (uses active foreground colour) | Selection fills with Toolbox foreground solid colour (proportional if feathered) | "Edit → Fill with FG Color , or by using the keyboard shortcut Ctrl + , ." / "The Fill with FG Color command fills the image's selection with the solid color shown in the foreground part of the Color Area of the Toolbox." | https://docs.gimp.org/3.0/en/gimp-edit-fill-fg.html | 2026-12-22 | none | primary |
| Set a colour by its hex value | `Windows → Dockable Dialogs → Colors` (or click FG/BG swatch in Toolbox) | `HTML Notation` text box | Colour dialog updates FG or BG colour; last used colours grid shows 12 buttons | "From the main menu: Windows → Dockable Dialogs → Colors" / "This is a text field with six characters. See HTML notation." | https://docs.gimp.org/3.0/en/gimp-dialogs-content.html | 2026-12-22 | `six characters` (3.0 manual) | primary |
| Paint a straight line between two points | Paintbrush (`P`), click start point, hold `Shift`, click end point | none (click start and end points; brush size per row 9) | Straight line rendered from previous click point to current pointer location | "By pressing the P keyboard shortcut." / "Holding Shift while clicking Button 1 will generate a straight line. Consecutive clicks will continue drawing straight lines that originate from the end of the last line." | https://docs.gimp.org/3.0/en/gimp-tool-paintbrush.html | 2026-12-22 | none | primary |
| Choose brush size by number | With a paint tool active, open `Windows → Dockable Windows → Tool Options`, focus `Size` | `Size` field (also `Arrow` keys or `Page-Up`/`Page-Down`) | Brush outline and `Size` value update | "This option lets you to modify precisely the size of the brush. You can use the arrow keys to vary by ±0.01 or the Page-Up and Page-Down keys to vary by ±1.00." | https://docs.gimp.org/3.0/en/gimp-tools-paint.html | 2026-12-22 | `±0.01` (`Arrow` keys); `±1.00` (`Page-Up`/`Page-Down`); unit not stated | primary |
| Zoom to 100 % and to the selection | `View → Zoom` (choose `1:1 (100%)` or `Zoom to Selection` or `Other zoom factor…`), or bottom Zoom Button box | Zoom Button text box at bottom of image window, or `Other zoom factor…` dialog | `View → Zoom` label shows current zoom factor (e.g., `Zoom (100%)`); current preset marked with a dot | "Note that the “Zoom” label on the “View” menu shows the current zoom factor, for example, Zoom (100%) ." / "This command zooms the image so that the selection fits the smallest dimension of the image window." / "You can directly enter a zoom level in the text box for precise control." | https://docs.gimp.org/3.0/en/gimp-view-zoom.html / https://docs.gimp.org/3.0/en/gimp-image-window.html | 2026-12-22 | `1:256 (0.39%)` to `256:1 (25600%)` (`Other zoom factor…`) | primary |
| Undo | `Edit → Undo` or `Ctrl+Z` (Redo: `Ctrl+Shift+Z`) | none | Image returns to previous state | "You can access this command from the main menu through Edit → Undo , or by using the keyboard shortcut Ctrl + Z" / "This command can be executed by using the keyboard shortcut Ctrl + Shift + Z ." | https://docs.gimp.org/3.0/en/gimp-edit-undo.html | 2026-12-22 | none | primary |
| Export | `File → Export As…` or `Shift+Ctrl+E` (or `File → Export` / `Overwrite filename.extension` for imported images) | Export dialog filename/format fields (not detailed on `gimp-file-export-as.html`) | Image written in non-XCF format (or original imported format for `Overwrite`) | "You can access this command from the main menu through File → Export As… , or by using the keyboard shortcut Shift + Ctrl + E ." / "When the opened image was imported, this command is called “Overwrite filename.extension”." | https://docs.gimp.org/3.0/en/gimp-file-export-as.html / https://docs.gimp.org/3.0/en/gimp-file-export.html | 2026-12-22 | none | primary |

Additional screen readout for coordinates and units (`https://docs.gimp.org/3.0/en/gimp-image-window.html`, read 2026-12-22): "When the pointer (mouse cursor, if you are using a mouse) is within the image boundaries, the rectangular area in the lower left corner of the window displays the current pointer coordinates. The units are the same as for the rulers." and "The default unit is pixels, but you can quickly change to inches, cm, or several other possibilities using this menu."

## 2. Differences between GIMP 2.10 and 3.0, and traps

- **Differences (2.10 vs 3.0):**
  1. `Paths` dialog button is named `Path to Selection` in 2.10 (`gimp-path-dialog.html`) and plural `Paths to Selection` in 3.0 (`gimp-path-dialog.html`); in Tool Options, 2.10 says `Create selection from path` and 3.0 says `Selection from Path`.
  2. `Layer → Transform → Offset` explicitly states in 3.0 that `"This command only works on a single layer."` and adds `By width/2` alongside `By width/2, height/2` (2.10 calls it `Offset by x/2, y/2`).
  3. `FG/BG Color` dialog in 3.0 describes `HTML Notation` as `"a text field with six characters"`, whereas 2.10 omits that sentence.
  4. `View → Zoom` names the custom dialog `Other` in 2.10 and `Other zoom factor…` in 3.0 (`gimp-view-zoom.html`).
  5. `gimp-tutorial-straight-lines.html` exists in 2.10 and returned HTTP 404 in 3.0; 3.0 documents `Shift` straight-line mode inside `gimp-tool-paintbrush.html` and `gimp-tool-pencil.html`.
- **Traps:**
  - `Rectangle Select` stays in editing mode after creating/modifying a selection until you commit with `Enter`, click inside the selection, or switch to a non-selection tool.
  - `Select by Color` moves the selection outline with arrow keys only, `"not with the mouse"`.
  - The `Pointer Coordinates` readout at the lower left only updates when the pointer is `"within the image boundaries"`.
  - In `Move` tool (`M`), the `Shift+Arrow` step is `25 pixels` (not 10 px), and the tool stays active until changed.
  - In `Offset` (`Shift+Ctrl+O`), anything shifted outside the layer boundary is cropped unless wrapped/filled according to Edge Behavior.

## 3. Looked for and did not find

- `https://docs.gimp.org/2.10/en/gimp-color-dialog.html` — HTTP 404 Not Found.
- `https://docs.gimp.org/3.0/en/gimp-color-dialog.html` — HTTP 404 Not Found.
- `https://docs.gimp.org/3.0/en/gimp-tutorial-straight-lines.html` — HTTP 404 Not Found.
- `https://docs.gimp.org/2.10/en/gimp-selection-from-path.html` — read timed out (could not verify 2.10/3.0 `From Path` default shortcut from open page).
- `https://docs.gimp.org/3.0/en/gimp-selection-from-path.html` — read timed out.
- `https://docs.gimp.org/2.10/en/gimp-toolbox-color-area.html` and `https://docs.gimp.org/3.0/en/gimp-toolbox-color-area.html` — HTTP 404 Not Found.
- `https://docs.gimp.org/2.10/en/gimp-key-reference-view.html` / `https://docs.gimp.org/2.10/en/key-reference-view.html` — read timed out.
- `https://docs.gimp.org/3.0/en/key-reference-view.html` — HTTP 503 Service Unavailable.
- `https://gitlab.gnome.org/GNOME/gimp/-/raw/gimp-2-10/app/actions/view-actions.c` — HTTP 406 Not Acceptable (could not verify default `view-zoom-1-1` / `view-zoom-selection` key bindings from source).
- `https://gitlab.gnome.org/GNOME/gimp/-/raw/gimp-3-0/app/actions/view-actions.c` — HTTP 406 Not Acceptable.
- `https://docs.gimp.org/2.10/en/gimp-view-zoom-selection.html` and `https://docs.gimp.org/3.0/en/gimp-view-zoom-selection.html` — HTTP 404 Not Found.
