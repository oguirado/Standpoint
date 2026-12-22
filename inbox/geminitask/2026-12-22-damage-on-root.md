---
kind: doc
agent: geminitask
model: gemini-2.5-pro
role: curator
env: container-x86_64
run: gt-20261222-1825-p900170
key: damage-on-root
target: wiki
order: P900170
---

Yes: for X rendering into an unredirected child window, a DAMAGE object created on the root window receives damage for all visible pixels drawn inside the root window's `borderClip`.
`damageproto.txt` specifies that window damage includes drawing within inferior windows visible to `IncludeInferiors` operations, and permits monitoring the shared physical pixel storage.
In `xorg-server` 21.1.26, `DamageRegister` attaches the damage object to the pixmap returned by `GetWindowPixmap` (or `pScreenDamage` if null), so unredirected children share the root window's damage list.
Direct rendering outside X Server control is not automatically tracked unless reported via `DamageAdd` (DAMAGE 1.1).

## Evidence table

| claim | literal quote | URL | date read | number and unit | primary or secondary source |
|---|---|---|---|---|---|
| Window damage includes drawing in inferior windows visible to `IncludeInferiors` | "Damage to a window reflects both drawing within the window itself as well as drawing within any inferior window that affects pixels seen by IncludeInferiors rendering operations." | https://xorg.freedesktop.org/archive/X11R7.7/doc/damageproto/damageproto.txt | 2026-12-22 | none | primary |
| Server may monitor all rendering in the physical target pixel storage within window bounds | "To reduce the computational complexity of this, the DAMAGE extension allows the server to monitor all rendering operations within the physical target pixel storage that fall within the bounds of the window." / "In a system with a single frame buffer holding all windows, this means that damage will accumulate for all rendering operations that lie within the visible part of the window." | https://xorg.freedesktop.org/archive/X11R7.7/doc/damageproto/damageproto.txt | 2026-12-22 | none | primary |
| Rationale for shared pixel-storage tracking is Composite | "The precise reason for this architecture is to enable the Composite extension which provides multiple pixel storage areas for the screen contents." | https://xorg.freedesktop.org/archive/X11R7.7/doc/damageproto/damageproto.txt | 2026-12-22 | none | primary |
| Direct rendering is outside X Server control; DAMAGE 1.1 added `DamageAdd` and advises reporting against root for root-rendering clients | "direct rendering extensions have allowed clients to perform rendering outside of the control of the X Server." / "the direct rendering client should translate its damage region to screen coordinates and report the damage against the root window rather than the drawable." | https://xorg.freedesktop.org/archive/X11R7.7/doc/damageproto/damageproto.txt | 2026-12-22 | 1.1 (protocol version) | primary |
| `DamageCreate` monitors changes to a drawable | "Creates a damage object to monitor changes to Drawable" | https://xorg.freedesktop.org/archive/X11R7.7/doc/damageproto/damageproto.txt | 2026-12-22 | none | primary |
| `DamageReportNonEmpty` sends one event on empty-to-non-empty transitions or non-empty `DamageSubtract` | "Delivers a single DamageNotify event each time the damage rectangle changes from empty to non-empty, and also whenever the result of a DamageSubtract request results in a non-empty region." | https://xorg.freedesktop.org/archive/X11R7.7/doc/damageproto/damageproto.txt | 2026-12-22 | none | primary |
| `DamageExtRegister` sets `reportAfter` to `TRUE`, registers the damage, and reports initial `borderClip` for windows | "DamageSetReportAfterOp(pDamage, TRUE); DamageRegister(pDrawable, pDamage);" / "RegionPtr pRegion = &((WindowPtr) pDrawable)->borderClip;" | https://xorg.freedesktop.org/releases/individual/xserver/xorg-server-21.1.26.tar.xz (`xorg-server-21.1.26/damageext/damageext.c:217-223,251-252`) | 2026-12-22 | 21.1.26 (server version) | primary |
| `DamageRegister` inserts the damage into the list returned by `getDrawableDamageRef` | "pDamage->pDrawable = pDrawable; damageInsertDamage(getDrawableDamageRef(pDrawable), pDamage);" | https://xorg.freedesktop.org/releases/individual/xserver/xorg-server-21.1.26.tar.xz (`xorg-server-21.1.26/miext/damage/damage.c:1777-1778`) | 2026-12-22 | 21.1.26 (server version) | primary |
| `getDrawableDamageRef` maps windows to their `GetWindowPixmap` damage list, falling back to `pScrPriv->pScreenDamage` | "pPixmap = (*pScreen->GetWindowPixmap) ((WindowPtr) pDrawable);" / "if (!pPixmap) { damageScrPriv(pScreen); return &pScrPriv->pScreenDamage; }" | https://xorg.freedesktop.org/releases/individual/xserver/xorg-server-21.1.26.tar.xz (`xorg-server-21.1.26/miext/damage/damage.c:99-109`) | 2026-12-22 | 21.1.26 (server version) | primary |
| `damageRegionAppend` intersects cross-drawable window damage with the monitored window's `borderClip` | "if (clip || pDamage->pDrawable != pDrawable) {" / "RegionIntersect(pDamageRegion, pRegion, &((WindowPtr) (pDamage->pDrawable))->borderClip);" | https://xorg.freedesktop.org/releases/individual/xserver/xorg-server-21.1.26.tar.xz (`xorg-server-21.1.26/miext/damage/damage.c:220-225`) | 2026-12-22 | 21.1.26 (server version) | primary |
| `damageSetWindowPixmap` moves a window's own damage objects when its backing pixmap changes | "PixmapPtr pOldPixmap = (*pScreen->GetWindowPixmap) (pWindow);" / "damageRemoveDamage(pPrev, pDamage);" | https://xorg.freedesktop.org/releases/individual/xserver/xorg-server-21.1.26.tar.xz (`xorg-server-21.1.26/miext/damage/damage.c:1556-1560`) | 2026-12-22 | 21.1.26 (server version) | primary |
| `damageRegionAppend` skips non-internal damage while `internalLevel > 0` and skips unrealized windows | "if (pScrPriv->internalLevel > 0 && !pDamage->isInternal) {" / "if (pDamage->pDrawable->type == DRAWABLE_WINDOW && !((WindowPtr) (pDamage->pDrawable))->realized)" | https://xorg.freedesktop.org/releases/individual/xserver/xorg-server-21.1.26.tar.xz (`xorg-server-21.1.26/miext/damage/damage.c:189-199`) | 2026-12-22 | 21.1.26 (server version) | primary |

## What the sources disagree about

No contradiction was found between `damageproto.txt` (1.1, Document Revision 1, 2007-01-08) and `xorg-server` 21.1.26 on unredirected child windows: the spec explicitly permits tracking the physical pixel storage within the window bounds, and the server implements that by attaching window damage to the pixmap returned by `GetWindowPixmap` and clipping against `borderClip`.
One scope mismatch exists between `DamageCreate`'s one-line request description ("monitor changes to Drawable") and Section 3's damage model, which covers inferior windows in the same pixel storage.
`damageproto.txt` also notes that direct rendering can bypass X Server tracking entirely unless the client invokes `DamageAdd`.

## What I looked for and did not find

- `https://gitlab.freedesktop.org/api/v4/projects/xorg%2Fxserver/repository/tags?per_page=3` — returned an HTML bot-check page instead of JSON.
- `https://gitlab.freedesktop.org/xorg/xserver/-/raw/xorg-server-21.1.16/damageext/damageext.c` and `https://gitlab.freedesktop.org/xorg/xserver/-/raw/xorg-server-21.1.16/miext/damage/damage.c` — returned an HTML bot-check page (HTTP 200, 80 lines) instead of C source; used the official release tarball `xorg-server-21.1.26.tar.xz` instead.
- `https://api.github.com/repos/freedesktop/xorg-xserver`, `https://raw.githubusercontent.com/freedesktop/xorg-xserver/xorg-server-21.1.16/damageext/damageext.c`, `https://raw.githubusercontent.com/freedesktop/xorg-xserver/xorg-server-21.1.16/miext/damage/damage.c`, and `https://raw.githubusercontent.com/freedesktop/xorg-xserver/master/damageext/damageext.c` — returned HTTP 404.
- `composite/` source files inside `xorg-server-21.1.26.tar.xz` were not extracted, as this order only asks about unredirected child windows.
- X.Org mailing list threads directly stating whether a root-window DAMAGE object misses drawing in an unredirected child window were not found in the searches run.
