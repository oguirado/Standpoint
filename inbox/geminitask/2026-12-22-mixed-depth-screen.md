---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: run-20261222-1826-p900180
key: mixed-depth-screen
target: wiki
order: P900180
---

# Windows of depth 32 on a screen of depth 24 in Xvfb

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | primary or secondary |
|---|---|---|---|---|---|
| Default Xvfb screen depth is 24 (`hw/vfb/InitOutput.c:73`, xorg-server 21.1.16) | `"#define VFB_DEFAULT_DEPTH        24"` | https://www.x.org/archive/individual/xserver/xorg-server-21.1.16.tar.xz | 2026-12-22 | 24 (depth) | primary |
| `vfbScreenInit` accepts depths through 30 and returns `FALSE` for depth 32 (`hw/vfb/InitOutput.c:910-919`) | `"case 30:"` / `"default: return FALSE;"` | https://www.x.org/archive/individual/xserver/xorg-server-21.1.16.tar.xz | 2026-12-22 | 30 (depth) | primary |
| `Render` defaults to `TRUE`; `-render` disables both `Render` and `COMPOSITE` (`hw/vfb/InitOutput.c:126,336-340`) | `"static Bool Render = TRUE;"` / `"Render = FALSE;"` / `"noCompositeExtension = TRUE;"` | https://www.x.org/archive/individual/xserver/xorg-server-21.1.16.tar.xz | 2026-12-22 | none | primary |
| When `Render` is `TRUE`, Xvfb enables pixmap depth 32 (`hw/vfb/InitOutput.c:969-982`) | `"if (Render) {"` / `"vfbPixmapDepths[32] = TRUE;"` | https://www.x.org/archive/individual/xserver/xorg-server-21.1.16.tar.xz | 2026-12-22 | 32 (pixmap depth) | primary |
| `-pixdepths` adds extra pixmap depths from 1 to 32 (`Xvfb(1)` Debian testing `xvfb 2:21.1.25-2`) | `"This option specifies a list of pixmap depths that the server should support in addition to the depths implied by the supported screens."` | https://manpages.debian.org/testing/xvfb/Xvfb.1.en.html | 2026-12-22 | 1 to 32 (pixmap depth) | primary |
| `COMPOSITE` defaults to enabled in xorg-server (`os/utils.c:120`, `mi/miinitext.c:140`) | `"Bool noCompositeExtension = FALSE;"` / `"{CompositeExtensionInit, \"COMPOSITE\", &noCompositeExtension},"` | https://www.x.org/archive/individual/xserver/xorg-server-21.1.16.tar.xz | 2026-12-22 | none | primary |
| Server-wide `-extension` / `+extension` disable or enable named extensions (`Xserver(1)`) | `"-extension extensionName disables named extension."` / `"+extension extensionName enables named extension."` | https://manpages.debian.org/testing/xserver-common/Xserver.1.en.html | 2026-12-22 | none | primary |
| `CompositeExtensionInit` disables Composite when Render is not initialized (`composite/compext.c:547-551`) | `"Ensure that Render is initialized, which is required for automatic compositing."` / `"if (GetPictureScreenIfSet(pScreen) == NULL) return;"` | https://www.x.org/archive/individual/xserver/xorg-server-21.1.16.tar.xz | 2026-12-22 | none | primary |
| Composite adds the alternate ARGB32 visual even when root depth is 24 (`composite/compinit.c:246,263-264`) | `"{32, PICT_a8r8g8b8},"` / `"if (alt->depth >= pScreen->rootDepth && alt->depth != 32) return FALSE;"` | https://www.x.org/archive/individual/xserver/xorg-server-21.1.16.tar.xz | 2026-12-22 | 32 (depth) | primary |
| `CreateWindow` allows `InputOutput` children whose depth differs from parent (`x11protocol.txt`) | `"For class InputOutput, the visual type and depth must be a combination supported for the screen (or a Match error results). The depth need not be the same as the parent"` | https://www.x.org/releases/current/doc/xproto/x11protocol.txt | 2026-12-22 | none | primary |
| `GetImage` leaves visible regions of inferiors of a different depth undefined (`x11protocol.txt`) | `"Also undefined are the returned contents of visible regions of inferiors of different depth than the specified window."` | https://www.x.org/releases/current/doc/xproto/x11protocol.txt | 2026-12-22 | none | primary |
| `GetImage` returns the queried drawable's own depth and raises `Match` if unviewable or out of bounds (`x11protocol.txt`) | `"The returned depth is as specified when the drawable was created"` / `"the specified rectangle of the window would be fully visible on the screen and wholly contained within the outside edges of the window (or a Match error results)."` | https://www.x.org/releases/current/doc/xproto/x11protocol.txt | 2026-12-22 | none | primary |

Note on source cell formatting: in row 3, `Render = FALSE;` and `noCompositeExtension = TRUE;` appear across lines 337–339 inside `#ifdef COMPOSITE`; in row 9, `{32, PICT_a8r8g8b8},` is from `altVisuals[]` and the guard is from `compAddAlternateVisual`.

## 2. What the sources disagree about

- `Xvfb(1)` (`hw/vfb/man/Xvfb.man` in xorg-server 21.1.16 and Debian `xvfb 2:21.1.25-2`) does not document `+render` or `-render`, while `hw/vfb/InitOutput.c:331-342` implements both and ties `-render` to `noCompositeExtension = TRUE`.
- `Xvfb(1)` describes `-screen screennum WxHxD` as setting the screen depth `D` without stating the supported upper bound, whereas `hw/vfb/InitOutput.c:910-919` stops at `case 30:` and returns `FALSE` for depth 32.
- The X11 core protocol leaves `GetImage` contents undefined over inferiors of another depth, whereas Composite (`composite/compinit.c:313-314`) tracks alternate-depth visuals (such as ARGB32 on a depth-24 root) as implicitly redirected windows.

## 3. What was looked for and not found

- Direct raw file access on GitLab `xorg/xserver` returned a bot-challenge HTML page (~7.5 KB) instead of C source:
  - `https://gitlab.freedesktop.org/xorg/xserver/-/raw/xorg-server-21.1.16/hw/vfb/InitOutput.c`
  - `https://gitlab.freedesktop.org/xorg/xserver/-/raw/xorg-server-21.1.16/hw/vfb/man/Xvfb.man`
  - `https://gitlab.freedesktop.org/xorg/xserver/-/raw/xorg-server-21.1.16/composite/compinit.c`
- Direct plain file access on `cgit.freedesktop.org` returned HTTP 418:
  - `https://cgit.freedesktop.org/xorg/xserver/plain/hw/vfb/InitOutput.c?h=xorg-server-21.1.16`
- Mirror paths returned HTTP 404:
  - `https://raw.githubusercontent.com/freedesktop/xorg-xserver/xorg-server-21.1.16/hw/vfb/InitOutput.c`
  - `https://raw.githubusercontent.com/freedesktop/xorg-xserver/master/hw/vfb/InitOutput.c`
  - `https://raw.githubusercontent.com/XQuartz/xorg-server/xorg-server-21.1.16/hw/vfb/InitOutput.c`
  - `https://git.ajattix.org/hashirama/xserver/raw/commit/bd0dbe12a849f9023747c5a520081188e499811c/composite/compinit.c`
- Toolkit bug tracker issues specifically documenting Xvfb depth-32 `GetImage` output bugs were not retrieved in full during this run.
