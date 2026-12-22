---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261222-172700-p900100
key: x11-paint-signals
target: wiki
order: P900100
---

# X11 paint signals: what XDamage, Present, `_NET_WM_SYNC_REQUEST`, and `_NET_WM_FRAME_DRAWN` promise

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| XDamage tracks pixel modifications from each drawing operation, not frames. | "Damage accumulates as drawing occurs in the drawable." / "The rectangles are guaranteed to include the set of pixels modified by each operation, but may include significantly more than just those pixels." | https://raw.githubusercontent.com/rwiggins/xorgproto/master/damageproto.txt | 2026-12-22 | none | primary |
| XDamage does not automatically see direct rendering; clients must report it via `DamageAdd` (added in protocol 1.1). | "direct rendering extensions have allowed clients to perform rendering outside of the control of the X Server." / "The 1.1 version of the protocol added a request to allow direct rendering clients to report damage to a drawable." | https://raw.githubusercontent.com/rwiggins/xorgproto/master/damageproto.txt | 2026-12-22 | version 1.1 | primary |
| XDamage `more` signals additional events for one damage region, not a frame boundary. | "'more' indicates whether there are subsequent damage events being delivered immediately as part of a larger damage region" | https://raw.githubusercontent.com/rwiggins/xorgproto/master/damageproto.txt | 2026-12-22 | none | primary |
| `PresentCompleteNotify` signals completion of a pending `PresentPixmap` or `PresentNotifyMSC` operation with `msc` and `ust`. | "CompleteNotify events are delivered when a PresentPixmap or PresentNotifyMSC operation has completed." / "'msc' and 'ust' indicate the frame count and system time when the presentation actually occurred." | https://raw.githubusercontent.com/rwiggins/xorgproto/master/presentproto.txt | 2026-12-22 | 64-bit `ust` and `msc` (`CARD64`) | primary |
| A `PresentPixmap` operation can complete with `PresentCompleteModeSkip` without being displayed. | "If the presentation operation was skipped because some later operation made it irrelevant, then 'mode' will be PresentCompleteModeSkip." | https://raw.githubusercontent.com/rwiggins/xorgproto/master/presentproto.txt | 2026-12-22 | none | primary |
| `PresentRedirectNotify` (observing other clients' `PresentPixmap` requests) is only in the proposed future-version section. | "8.1. Extension Events proposed for a later Present extension version" / "RedirectNotify events inform clients about other clients PresentPixmap requests." | https://raw.githubusercontent.com/rwiggins/xorgproto/master/presentproto.txt | 2026-12-22 | none | primary |
| Basic `_NET_WM_SYNC_REQUEST` in EWMH covers repainting tied to `ConfigureNotify` (resize), signaled via one XSync counter. | "After receiving one or more such message/ConfigureNotify pairs, and having handled all repainting associated with the ConfigureNotify events, the client MUST set the _NET_WM_SYNC_REQUEST_COUNTER to the 64 bit number indicated by the data.l[2] and data.l[3] fields of the last client message received." | https://specifications.freedesktop.org/wm/latest/ar01s06.html | 2026-12-22 | 64 bit counter | primary |
| Extended frame synchronization uses a second XSync counter: odd value marks frame start, even value marks frame end, triggering `_NET_WM_FRAME_DRAWN` and `_NET_WM_FRAME_TIMINGS`. | "The beginning of a frame of drawing is indicated by an increment to an odd number, and the end of a frame of drawing is indicated by an increment to an even value." / "For each frame marked this way, a client will receive _NET_WM_FRAME_DRAWN and _NET_WM_FRAME_TIMINGS messages from the compositor." | https://fishsoup.net/misc/wm-spec-synchronization.html | 2026-12-22 | none | primary |
| `_NET_WM_FRAME_DRAWN` timestamps submission to the graphics system before actual draw completion, and multiple frames may be coalesced into one message. | "The timestamp indicates that time at which the compositing manager finished submitting drawing for entire scene to the graphics system." / "The actual completion of drawing will occur at some time later than the indicated time." | https://fishsoup.net/misc/wm-spec-synchronization.html | 2026-12-22 | none | primary |
| GTK's X11 backend handles `_NET_WM_FRAME_DRAWN` and `_NET_WM_SYNC_REQUEST` and queries `XDamageQueryExtension`. | `if (xevent->xclient.message_type == gdk_x11_get_xatom_by_name_for_display (display, "_NET_WM_FRAME_DRAWN"))` / `else if (atom == gdk_x11_get_xatom_by_name_for_display (display, "_NET_WM_SYNC_REQUEST") &&` | https://raw.githubusercontent.com/GNOME/gtk/main/gdk/x11/gdkdisplay-x11.c | 2026-12-22 | none | primary |
| Qt's XCB window backend advertises `_NET_WM_SYNC_REQUEST` and sets a single `_NET_WM_SYNC_REQUEST_COUNTER`. | `properties[propertyCount++] = atom(QXcbAtom::Atom_NET_WM_SYNC_REQUEST);` / `atom(QXcbAtom::Atom_NET_WM_SYNC_REQUEST_COUNTER),` | https://raw.githubusercontent.com/qt/qtbase/dev/src/plugins/platforms/xcb/qxcbwindow.cpp | 2026-12-22 | count 1 | primary |
| Tk's Unix WM module always adds `WM_DELETE_WINDOW` and `_NET_WM_PING` to `WM_PROTOCOLS` without built-in `_NET_WM_SYNC_REQUEST`. | `deleteWindowAtom = Tk_InternAtom((Tk_Window) wmPtr->winPtr, "WM_DELETE_WINDOW");` / `pingAtom = Tk_InternAtom((Tk_Window) wmPtr->winPtr, "_NET_WM_PING");` | https://raw.githubusercontent.com/tcltk/tk/main/unix/tkUnixWm.c | 2026-12-22 | `count = 2` base atoms | primary |

## 2. What the sources disagree about

- What counts as a "finished" frame: `damageproto.txt` fires per drawing operation, `wm-spec-synchronization.html` timestamps when the compositor finishes *submitting* drawing (before completion), and `presentproto.txt` reports when presentation actually occurred (`ust`/`msc`) or was skipped.
- One counter versus two: EWMH `ar01s06.html` specifies one `_NET_WM_SYNC_REQUEST_COUNTER` tied to `ConfigureNotify`, while `wm-spec-synchronization.html` specifies two counters and leaves the basic counter unused in extended mode.
- Redraw without damage: `damageproto.txt` reports only pixel modifications, while `wm-spec-synchronization.html` instructs compositors to send `_NET_WM_FRAME_DRAWN` even when no damage events were received.
- External observation scope: `presentproto.txt` keeps `PresentRedirectNotify` (other clients' presentations) in the proposed-future section, and `wm-spec-synchronization.html` assumes the window manager and compositor are the same process.

## 3. What was looked for and not found

- `https://gitlab.freedesktop.org/xorg/proto/xorgproto/-/raw/master/damageproto.txt` and `https://gitlab.freedesktop.org/xorg/proto/xorgproto/-/raw/master/presentproto.txt`: returned HTTP 200 with a bot-verification HTML page instead of the text files, so quotes were read from the GitHub mirror `https://raw.githubusercontent.com/rwiggins/xorgproto/master/`.
- `_NET_WM_FRAME_DRAWN`, `_NET_WM_FRAME_TIMINGS`, `XDamage`, and `Present` references in Qt (`https://raw.githubusercontent.com/qt/qtbase/dev/src/plugins/platforms/xcb/qxcbwindow.cpp` and `https://raw.githubusercontent.com/qt/qtbase/dev/src/plugins/platforms/xcb/qxcbconnection.cpp`): not found in those two files.
- `_NET_WM_SYNC_REQUEST`, `_NET_WM_FRAME_DRAWN`, `_NET_WM_FRAME_TIMINGS`, `XDamage`, and `Present` references in Tk (`https://raw.githubusercontent.com/tcltk/tk/main/unix/tkUnixWm.c`): not found in that file.
- Any protocol guarantee in `damageproto.txt` or `presentproto.txt` that an arbitrary X11 click or non-`PresentPixmap` repaint produces a single finished-frame event visible to an external observer: not found.
