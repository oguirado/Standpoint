---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-1727z-a288
key: toolkit-redraw-after-input
target: wiki
order: P900110
---

# When a toolkit repaints after an input

Question: In Tk, GTK 3, GTK 4 and Qt, in which order do the press, the release, the callback and the repaint of a button happen, and what can put time between them?

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| Tk button changes relief to sunken on mouse button 1 press and restores it on release | "A button's relief is changed to sunken whenever mouse button 1 is pressed over the button, and the relief is restored to its original value when button 1 is later released." | https://www.tcl-lang.org/man/tcl9.0/TkCmd/button.html | 2026-12-22 | none | primary |
| Tk button invokes `-command` when mouse button 1 is pressed and later released over the button | "If mouse button 1 is pressed over a button and later released over the button, the button is invoked." / "This command is typically invoked when mouse button 1 is released over the button window." | https://www.tcl-lang.org/man/tcl9.0/TkCmd/button.html | 2026-12-22 | none | primary |
| Tk `flash` redisplays the button several times alternating active and normal background colors | "This is accomplished by redisplaying the button several times, alternating between the configured activebackground and background colors." | https://www.tcl-lang.org/man/tcl9.0/TkCmd/button.html | 2026-12-22 | none | primary |
| Tk defers most display updates and layout calculations to idle callbacks in the event loop | "Most display updates are performed as idle callbacks, so update idletasks will cause them to run." / "This causes operations that are normally deferred, such as display updates and window layout calculations, to be performed immediately." | https://www.tcl-lang.org/man/tcl8.4/TclCmd/update.htm | 2026-12-22 | none | primary |
| GTK 3 emits `GtkButton::clicked` after the button is pressed and released | "Emitted when the button has been activated (pressed and released)." | https://docs.gtk.org/gtk3/signal.Button.clicked.html | 2026-12-22 | none | primary |
| GTK 3 `GdkFrameClock` stays idle until a frame phase is requested, then processes the frame later | "A frame clock is idle until someone requests a frame with gdk_frame_clock_request_phase()." / "At some later point that makes sense for the synchronization being implemented, the clock will process a frame and emit signals for each phase that has been requested." | https://docs.gtk.org/gdk3/class.FrameClock.html | 2026-12-22 | none | primary |
| GTK 3 `GdkFrameClock` may sync to vertical refresh or a timer; `paint` runs third and emits expose events turned into `GtkWidget::draw` | "This may be synced to the vertical refresh rate of the monitor, for example. Even when the frame clock uses a simple timer rather than a hardware-based vertical sync, the frame clock helps because it ensures everything paints at the same time" / "GDK normally handles this internally and produces expose events, which are turned into GTK+ GtkWidget::draw signals." | https://docs.gtk.org/gdk3/class.FrameClock.html | 2026-12-22 | none | primary |
| GTK 4 emits `GtkButton::clicked` after the button is pressed and released | "Emitted when the button has been activated (pressed and released)." | https://docs.gtk.org/gtk4/signal.Button.clicked.html | 2026-12-22 | none | primary |
| GTK 4 `GdkFrameClock` runs `update` first, `layout` second, and `paint` third after a requested frame phase | "Emitted as the first step of toolkit and application processing of the frame." / "Emitted as the second step of toolkit and application processing of the frame." / "Emitted as the third step of toolkit and application processing of the frame." | https://docs.gtk.org/gdk4/class.FrameClock.html | 2026-12-22 | none | primary |
| Qt 6 emits `pressed()` on press, `released()` on release, and `clicked()` after press and release | "pressed() is emitted when the left mouse button is pressed while the mouse cursor is inside the button." / "released() is emitted when the left mouse button is released." / "clicked() is emitted when the button is first pressed and then released" | https://doc.qt.io/qt-6/qabstractbutton.html | 2026-12-22 | none | primary |
| Qt 6 `animateClick()` inserts a delay between press and release | "Performs an animated click: the button is pressed immediately, and released 100ms later." | https://doc.qt.io/qt-6/qabstractbutton.html | 2026-12-22 | 100 ms | primary |
| Qt 6 `update()` defers painting to the main event loop and coalesces calls, whereas `repaint()` calls `paintEvent()` immediately | "This function does not cause an immediate repaint; instead it schedules a paint event for processing when Qt returns to the main event loop." / "Repaints the widget directly by calling paintEvent() immediately, unless updates are disabled or the widget is hidden." | https://doc.qt.io/qt-6/qwidget.html | 2026-12-22 | none | primary |

## What the sources disagree about

- None of the opened pages contradict each other on button activation order: Tk, GTK 3, GTK 4, and Qt 6 all require press followed by release before invoking the click callback.
- The toolkits differ in what gates the repaint afterward: Tk defers display updates to idle callbacks until the event loop runs, GTK 3 and GTK 4 wait for `GdkFrameClock` phases (which may be synced to monitor vertical refresh or a timer), and Qt 6 `update()` schedules a coalesced paint event for the next return to the main event loop (unlike `repaint()`).
- In Qt 6, `QWidget::update()` explicitly says calling it several times normally produces one `paintEvent()`, while `GdkFrameClock` combines multiple `request_phase()` calls into a single frame.

## What I looked for and did not find

- Exact C/C++ call ordering inside `GtkButton`'s release handler (whether `clicked` runs before or after queueing a redraw) was not stated in the opened API docs: `https://docs.gtk.org/gtk3/signal.Button.clicked.html`, `https://docs.gtk.org/gtk4/signal.Button.clicked.html` (and a GitLab search only returned an issue stack trace at `https://gitlab.gnome.org/GNOME/gtk/-/issues/3077`, not `gtkbutton.c` source).
- Exact C++ call ordering inside `QAbstractButton::mouseReleaseEvent` (between state reset, `released()`, `clicked()`, and `update()`) was not documented on `https://doc.qt.io/qt-6/qabstractbutton.html`.
- Numeric timer or refresh-interval defaults for Tk `flash` or `GdkFrameClock` timer fallback were not given on `https://www.tcl-lang.org/man/tcl9.0/TkCmd/button.html`, `https://docs.gtk.org/gdk3/class.FrameClock.html`, or `https://docs.gtk.org/gdk4/class.FrameClock.html`.
