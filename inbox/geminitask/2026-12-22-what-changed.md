---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261222-1653z-p900020
key: what-changed
target: wiki
order: P900020
---

# Knowing what changed on the screen, at almost no cost

## 1. Sources

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| Catacomb Abyss / id Software (`ID_RF.C`) sizes a fixed tile-update byte grid for two scrolling screens | `#define UPDATESCREENSIZE (UPDATEWIDE*PORTTILESHIGH+2)` / `// the update array must have enough space for two screens that can float up two two tiles each way` | https://raw.githubusercontent.com/CatacombGames/CatacombAbyss/master/ID_RF.C | 2026-12-22 | 310 bytes (`22*14+2` from `ID_RF.H`: `PORTTILESWIDE 21`, `UPDATEWIDE (PORTTILESWIDE+1)`, `PORTTILESHIGH 14`) | primary |
| Catacomb Abyss (`ID_RF.C`) forces the grid size even so one x86 `rep stosw` clears it, ending with a 2-byte sentinel | `// (PORTTILESWIDE+1)*PORTTILESHIGH must be even so the arrays can be cleared by word width instructions` / `asm mov cx,(UPDATESCREENSIZE-2)/2` ... `asm rep stosw` | https://raw.githubusercontent.com/CatacombGames/CatacombAbyss/master/ID_RF.C | 2026-12-22 | 154 words cleared + 2-byte `UPDATETERMINATE` (`0x0301`) | primary |
| Catacomb Abyss (`ID_RF.C`) marks dirty tiles with non-zero bytes and checks sprites only against those bytes | `// see if it's visable area covers any non 0 update tiles` / `// set the tiles it covers to 3, because those tiles are being updated` | https://raw.githubusercontent.com/CatacombGames/CatacombAbyss/master/ID_RF.C | 2026-12-22 | 1 byte per tile | primary |
| Prince of Persia Apple II (`EQ.S`, 1989) stores pending erases in five parallel fixed-length arrays | `maxwipe = 20 ;x5` / `wipeX ds maxwipe` ... `wipeCOL ds maxwipe` | https://raw.githubusercontent.com/jmechner/Prince-of-Persia-Apple-II/master/01%20POP%20Source/Source/EQ.S | 2026-12-22 | 100 bytes (`20 * 5`) | primary |
| Prince of Persia Apple II (`GRAFIX.S`, 1989) walks the wipe list and skips work immediately if empty | `*  Draw wipe list (using "fastblack")` / `lda wipeX ;# of images in list` / `beq ]rts ;list is empty` | https://raw.githubusercontent.com/jmechner/Prince-of-Persia-Apple-II/master/01%20POP%20Source/Source/GRAFIX.S | 2026-12-22 | none (22 lines `ADDWIPE`, 27 lines `DRAWWIPE` in `GRAFIX.S`) | primary |
| Abrash (*Graphics Programming Black Book*, Ch. 45) notes VGA display-memory reads are slow, driving off-screen dirty tracking | `Display memory reads tend to take longer, because coprocessing isn’t possible—one microsecond is a reasonable rule of thumb for VGA reads, although there’s considerable variation.` | https://www.phatcode.net/res/224/files/html/ch45/45-02.html | 2026-12-22 | 1 microsecond per VGA read (rule of thumb) | primary |
| Abrash (Ch. 45, Listing 45.1) shows uncoalesced dirty rectangles still animate smoothly on a 486/33 | `Also, Listing 45.1 doesn’t attempt to coalesce rectangles so as to perform a minimum number of display-memory accesses; instead, it copies each dirty rectangle to the screen, even if it overlaps with another rectangle` | https://www.phatcode.net/res/224/files/html/ch45/45-03.html | 2026-12-22 | 10 `11×11` images on a 486/33 | primary |
| Apple *Inside Macintosh: Basic QuickDraw* stores a rectangular or empty region in a 10-byte header with no scanline data | `For rectangular regions (or empty regions), the rgnSize field contains 10. The data for more complex regions is stored in a proprietary format.` | https://developer.apple.com/library/archive/documentation/mac/pdf/Imaging_With_QuickDraw/Basic_QuickDraw.pdf | 2026-12-22 | 10 bytes (rectangular/empty); 32 KB max (basic QuickDraw), 64 KB max (Color QuickDraw) | primary |
| MacTech Vol. 3 No. 5 (1987) documents QuickDraw's optional region data as horizontal slices terminated by `32767` | `Each slice starts with the y-coordinate followed by a series of x-coordinates and terminates with a 32767. After the last slice is another 32767.` | http://preserve.mactech.com/articles/mactech/Vol.03/03.05/PolygonsandRegions/index.html | 2026-12-22 | none | secondary |
| X v11 Sample Server Porting Layer Spec represents damaged/clipping regions as dynamically allocated YX-banded rectangles | `The sample server uses YX-banded rectangles.` / `The region code is found in Xserver/mi/miregion.c.` | https://xorg.freedesktop.org/releases/X11R7.6/doc/xorg-server/Xserver-spec.html | 2026-12-22 | none (unbounded list expanded with `Xrealloc()`) | primary |
| X v11 Sample Server Porting Layer Spec delegates unrestored exposed regions to clients via `Expose` events | `If DDX is unable to restore exposed regions, DIX generates expose events to the client. It is then the client's responsibility to paint the window parts that were exposed but not restored.` | https://xorg.freedesktop.org/releases/X11R7.6/doc/xorg-server/Xserver-spec.html | 2026-12-22 | none | primary |
| Microsoft Win32 `InvalidateRect` accumulates invalidated rectangles into the window's update region until `WM_PAINT` | `The invalidated areas accumulate in the update region until the region is processed when the next WM_PAINT message occurs or until the region is validated by using the ValidateRect or ValidateRgn function.` | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-invalidaterect | 2026-12-22 | none | primary |

## 2. What the sources disagree about

- **Fixed-size vs. unbounded storage.** The 1980s–1990s games use fixed, tiny static buffers (`100 bytes` in Prince of Persia `EQ.S`, `310 bytes` in Catacomb Abyss `ID_RF.C`), whereas X11 (`miregion.c`) and QuickDraw allow arbitrary dynamically allocated region lists (up to `32 KB` or `64 KB` in QuickDraw, unbounded via `Xrealloc()` in X11).
- **Coalescing vs. simple replay.** X11 (`YX-banded` rectangles) and Win32/QuickDraw accumulate and combine invalidated areas before repainting, while Abrash's Listing 45.1 copies overlapping dirty rectangles individually and Prince of Persia appends each erase to a flat list.
- **Who owns the saved pixels.** Abrash's dirty-rectangle loop keeps a full system-memory copy of display memory to avoid slow VGA reads, whereas X11 treats server-side backing store as optional and pushes redraw responsibility to the client via `Expose` events when pixels are not saved.

## 3. What was looked for and not found

- Amiga Hardware Reference Manual text on blitter/Bob background save-restore buffers via site search (`site:amigadev.elowar.com`) returned no results.
- X11 `miregion.c` source file directly on GitLab/GitHub (`site:gitlab.freedesktop.org OR site:github.com` for `"miregion.c" "Y-X banded"`) returned no results; used `https://xorg.freedesktop.org/releases/X11R7.6/doc/xorg-server/Xserver-spec.html` instead.
- Original Apple QuickDraw `Bitmaps.a` / `Regions.a` full source files (`https://raw.githubusercontent.com/jrk/QuickDraw/master/Bitmaps.a` and `https://raw.githubusercontent.com/jrk/QuickDraw/master/Regions.a`) and full `https://www.rfc-editor.org/rfc/rfc1013.txt` could not be downloaded after the sandbox shell stopped; used the official Apple `Basic_QuickDraw.pdf` and `https://www.rfc-editor.org/info/rfc1013/` summary/text via browser instead.
- Full-page quote check for `https://fabiensanglard.net/ega/` (secondary source on Commander Keen's Adaptive Tile Refresh) was skipped from the table because the excerpt truncated the sentence boundaries; primary `ID_RF.C` / `ID_RF.H` from id Software's shared tile-refresh engine were used instead.
