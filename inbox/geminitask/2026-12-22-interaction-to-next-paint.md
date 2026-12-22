---
kind: doc
agent: geminitask
model: gemini-2.5-pro
role: curator
env: container-x86_64
run: gt-20261222-p900090
key: interaction-to-next-paint
target: wiki
order: P900090
---

**TL;DR:** Event Timing assigns a paint to every finished (`!active`) entry waiting in `pending Event Timing entries` when `[PAINT-TIMING]` runs `mark paint timing`, and flushes them in FIFO order once `interactionId` resolves. When a task is believed to have no visible rendering effect and has no animation frame callbacks, Event Timing records a `fallback render time` at `taskEndTime` instead (leaving `paintTime`/`renderTime` at `0` and `presentationTime` at `null`). `duration` is `max(0, endTime - startTime)` rounded to the nearest `8ms` (default buffer threshold `104ms`, minimum `durationThreshold` `16ms`). Event Timing exposes hover/focus/mouse/pointer/touch/keyboard/drag events (excluding continuous events like `mousemove`, `pointermove`, `touchmove`, `wheel`, `drag`), while `interactionId`/INP further restrict to discrete click, tap, and keyboard interactions.

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| `mark paint timing` attaches pending non-active Event Timing entries to the next paint | "For each timingEntry of window ’s pending Event Timing entries : If window ’s active Event Timing entries contains timingEntry , break." / "Queue a paint-timed PerformanceEntry given timingEntry ." | https://www.w3.org/TR/event-timing/ | 2026-12-22 | none | primary |
| Painted and fallback-timed entries flush strictly in FIFO order, stalling on unresolved `interactionId` | "The first loop moves newly flushed painted entries from the front of pending Event Timing entries into ready Event Timing entries , and the second loop drains any immediately following fallback-timed entries (stopping at active, unpainted, or unflushed painted entries)." | https://www.w3.org/TR/event-timing/ | 2026-12-22 | none | primary |
| No-visible-effect tasks receive a fallback render time at `taskEndTime` | "If the user agent believes that updating the rendering of doc ’s node navigable would have no visible effect and doc ’s map of animation frame callbacks is empty , run the following steps: Let fallbackTime be the relative high resolution time given taskEndTime and doc ’s relevant global object ." | https://www.w3.org/TR/event-timing/ | 2026-12-22 | none | primary |
| Fallback-timed entries leave paint timestamps at 0 / null | "Fallback-timed entries leave paintTime and renderTime at 0 and presentationTime at null." | https://www.w3.org/TR/event-timing/ | 2026-12-22 | 0 | primary |
| `duration` uses `renderTime` or `fallback render time`, rounded to nearest 8 ms | "Let endTime be this ’s renderTime if this ’s paint timing info is not null; otherwise this ’s fallback render time ." / "Return the maximum of 0 and endTime minus this ’s startTime , rounded to the nearest 8ms." | https://www.w3.org/TR/event-timing/ | 2026-12-22 | 8ms | primary |
| Default buffer cutoff is 104 ms and minimum `durationThreshold` is 16 ms | "If options is not present or if options ’s durationThreshold is not present, let minDuration be 104. Otherwise, let minDuration be the maximum between 16 and options ’s durationThreshold value." | https://www.w3.org/TR/event-timing/ | 2026-12-22 | 104ms, 16ms | primary |
| Rationale for 8 ms granularity and 104 ms cutoff | "In an effort to expose the minimal amount of new information that is useful, we decided to pick 8 milliseconds as the granularity. This allows relatively precise timing even for 120Hz displays." / "The choice of 104ms as the default cutoff value for the duration is just the first multiple of 8 greater than 100ms." | https://www.w3.org/TR/event-timing/ | 2026-12-22 | 8ms, 120Hz, 104ms, 100ms | primary |
| Continuous events are excluded from Event Timing | "mousemove , pointermove , pointerrawupdate , touchmove , wheel , and drag are excluded because these are \"continuous\" events." | https://www.w3.org/TR/event-timing/ | 2026-12-22 | none | primary |
| `interactionId` is assigned only to discrete interaction event types (non-matching types return 0) | "If type is not one among keydown , keyup , compositionstart , input , pointerdown , pointercancel , pointerup , click , or contextmenu , return 0." | https://www.w3.org/TR/event-timing/ | 2026-12-22 | 0 | primary |
| INP observes only click, tap, and keyboard; excludes hover, zoom, and scroll | "As the purposes of INP, only the following interaction types are observed: Clicking with a mouse. Tapping on a device with a touchscreen. Pressing a key on either a physical or onscreen keyboard." / "Users may also interact with the page in other ways, like hovering, zooming, or scrolling. These interactions are not observed for the purposes of INP." | https://web.dev/articles/inp | 2026-12-22 | none | secondary |
| Compositor-driven scrolling produces a "next paint" before Event Timing dispatches and measures it | "Scrolling is typically driven by the compositor thread, without the need for main thread scheduling. The “default action” of scrolling produces a “next paint” before the event is dispatched and measured by Event Timing." | https://chromium.googlesource.com/chromium/src/+/main/docs/speed/metrics_changelog/2025_02_inp.md | 2026-12-22 | none | primary |
| Nearest-8 ms rounding can make `duration` shorter than `processingEnd - processingStart` on events without a next paint | "I've seen this on Chromium as well, but you won't see if with events that need presentation time because that extra latency masks the issue. If you test events that dont need next paint, then it happens ~half the time." | https://github.com/w3c/event-timing/issues/168 | 2026-12-22 | 8ms | primary |

## 2. What the sources disagree about

- **Event exposure vs. INP scope:** The W3C Event Timing API explicitly exposes hover and pointer-enter/leave events (`mouseenter`, `mouseover`, `pointerover`, `pointerenter`, etc.) and notes use cases like hover effects, whereas `web.dev/articles/inp` states hovering, zooming, and scrolling are not observed for INP.
- **Duration rounding consistency:** The W3C spec (`2026-11-13` Working Draft) rounds `duration` to the nearest `8ms` while keeping `processingStart`/`processingEnd` at `performance.now()` precision; Issue #168 notes this can make `duration` less than `processingEnd - processingStart` (e.g., `96ms` vs `100ms`), and Chromium has only *considered* switching to `ceil()` or removing rounding after `PaintTimingMixin` ships.
- **No-paint interactions:** The W3C Working Draft formally specifies a `fallback render time` at `taskEndTime` (leaving `paintTime`/`renderTime` at `0` and `presentationTime` at `null`), whereas `web.dev/articles/inp` summarizes this informally as "in rare cases there may be no frame to paint but the interaction ends when the browser would be able to paint a frame."
- **Pointer-down flushing:** The W3C Working Draft warns that an orphaned entry in `pending pointerdown map` stalls subsequent Event Timing entries from flushing until resolved (e.g., on page hide), citing `w3c/event-timing#169`, which is not mentioned in `web.dev/articles/inp`.

## 3. What was looked for and not found

- Blink C++ source implementations (`responsiveness_metrics.cc`, `event_timing.cc`, `window_performance.cc`): searched `site:chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/core/timing/` for `responsiveness_metrics.cc`, `event_timing.cc`, and `window_performance.cc` with `"EventTiming"`; search returned zero matching Chromium source pages.
- Direct check of `w3c/event-timing` README (`https://github.com/w3c/event-timing`): not opened directly in this run, so excluded from the table.
- W3C issue threads referenced inside the Working Draft (`w3c/event-timing#129` on non-render fallback triggers like modal dialogs/native context menus, and `w3c/event-timing#169` on orphaned `pointerdown` entries): referenced by the spec text, not opened separately in this run.
