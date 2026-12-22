---
kind: doc
agent: geminitask
model: gemini
role: curator
env: vm-x86_64
run: gt-20261222-p900160
key: transition-cancel
target: wiki
order: P900160
---

# P900160: When does a CSS transition fire `transitioncancel`?

TL;DR: CSS Transitions Level 2 fires `transitioncancel` on any phase change from `not idle and not after → idle`, including during the delay or pending phase (`transitionrun`, `transitioncancel`) and when an element is no longer connected or no longer rendered (such as `display: none`). Removing a property from `transition-property`, reducing combined duration to `<= 0s`, or changing the target value also cancels a running transition. Primary browser-engine pass/fail differences for `transitioncancel` on hidden elements could not be verified because Bugzilla/Chromium tracker pages and live `wpt.fyi` result tables were not readable in this run.

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | source type |
| --- | --- | --- | --- | --- | --- |
| Level 1 defines `transitioncancel` to occur when a transition is canceled, with `elapsedTime` measured from the end of the delay. | "The transitioncancel event occurs when a transition is canceled." / "The elapsedTime for transitioncancel events is the number of seconds from the end of the transition’s delay to the moment when the transition was canceled." | https://www.w3.org/TR/css-transitions-1/ | 2026-12-22 | none | primary |
| Level 1 requires canceling running transitions when an element leaves the document. | "If an element is no longer in the document, implementations must cancel any running transitions on it and remove transitions on it from the completed transitions." | https://www.w3.org/TR/css-transitions-1/ | 2026-12-22 | none | primary |
| Level 1 requires canceling a running transition if `combined duration` becomes `<= 0s` or the current value is not transitionable with the new after-change value. | "Otherwise, if the combined duration is less than or equal to 0s, or if the current value of the property in the running transition is not transitionable with the value of the property in the after-change style, then implementations must cancel the running transition." | https://www.w3.org/TR/css-transitions-1/ | 2026-12-22 | 0s | primary |
| Level 1 sets `elapsedTime` to zero when a transition with a positive delay is canceled before its delay expires. | "Alternatively, if the transition had a positive transition-delay and the event is fired before the transition’s delay has expired, the elapsedTime will be zero." | https://www.w3.org/TR/css-transitions-1/ | 2026-12-22 | 0 (zero) | primary |
| Level 2 explicitly extends cancellation to elements that are no longer being rendered (not only disconnected elements). | "Although not explicitly defined by level 1 of this specification, in addition to canceling transitions on elements that are no longer connected, implementations must also cancel any running transitions on elements that are no longer being rendered and remove transitions on them from the set of completed transitions." | https://www.w3.org/TR/css-transitions-2/ | 2026-12-22 | none | primary |
| Level 2 defines cancellation as disassociating from the owning element and canceling the animation, while noting `CSSTransition.cancel()` does not disassociate it. | "Whenever an implementation is required to cancel a transition, it must disassociate the transition from its owning element and run the procedure to cancel an animation on the transition." / "Note that calling the cancel() method on the CSSTransition object representing a running transition does not cause the transition to be disassociated from its owning element." | https://www.w3.org/TR/css-transitions-2/ | 2026-12-22 | none | primary |
| Level 2 event dispatch fires `transitioncancel` on the phase change `not idle and not after → idle`, with `elapsedTime` computed using fill mode `both`. | "not idle and not after → idle" / "The active time of the animation at the moment it was canceled calculated using a fill mode of both." | https://www.w3.org/TR/css-transitions-2/ | 2026-12-22 | 1,000 (ms per s divisor) | primary |
| Level 2 guarantees `transitionend` and `transitioncancel` are mutually exclusive and defines the interrupted-during-delay sequence. | "For every transitionrun event there will be a exactly one transitionend or transitioncancel and never both." / "Interrupted playback during delay or pending phase: transitionrun, transitioncancel." | https://www.w3.org/TR/css-transitions-2/ | 2026-12-22 | none | primary |
| WPT `transitioncancel-001.html` asserts that setting `display: none` during a running transition fires `transitioncancel`. | "Making an element display:none; while it has a transition in progress should fire a transitioncancel event." | https://github.com/web-platform-tests/wpt/blob/master/css/css-transitions/transitioncancel-001.html | 2026-12-22 | 2s (`transition: background-color 2s`), 1000 ms, 2100 ms | primary |
| WPT `transitioncancel-002.html` asserts that removing a transitioning property from `transition-property` fires `transitioncancel` and not `transitionend`. | "Removing transitioning property from transition-property causes transitioncancel." / "assert_unreached('transitionend event should not be fired');" | https://github.com/web-platform-tests/wpt/blob/master/css/css-transitions/transitioncancel-002.html | 2026-12-22 | 0.25s (`background-color 0.25s`) | primary |
| WPT `event-dispatch.tentative.html` tests `display: none` during the `before` (delay) phase and asserts `elapsedTime === 0.0`. | "setupTransition(t, 'margin-left 100s 100s');" / "assert_equals(evt.elapsedTime, 0.0); }, 'Before -> Idle (display: none)');" | https://github.com/web-platform-tests/wpt/blob/master/css/css-transitions/event-dispatch.tentative.html | 2026-12-22 | 100s duration, 100s delay, 0.0 s `elapsedTime` | primary |
| MDN documents cross-browser support for `transitioncancel` and that it fires before `transitionend` when canceled in either direction (e.g. leaving `:hover`). | "The transitioncancel event is fired if the transition is canceled in either direction after the transitionrun event occurs and before the transitionend is fired." / "Chrome – Full support Chrome 87" / "Firefox – Full support Firefox 53" / "Safari – Full support Safari 13.1" | https://developer.mozilla.org/en-US/docs/Web/API/Element/transitioncancel_event | 2026-12-22 | 0s (no events if both delay and duration are 0s) | secondary |

## 2. What the sources disagree about

- **CSS Transitions Level 1 vs. Level 2 on `display: none`:** Level 1 explicitly specifies canceling transitions only when an element is no longer in the document; Level 2 adds that implementations must also cancel transitions on elements that are no longer being rendered.
- **Level 2 § 3 vs. § 5.1 wording on owning element:** § 3 says canceling a transition must disassociate it from its owning element, while § 5.1 states that if there is no owning element, no transition events are dispatched (the event target must be resolved before disassociation).
- **Historical Safari behavior vs. current MDN baseline:** WebKit Bug 161535 (reported 2016-09-02, marked duplicate of bug 183864 on 2019-06-19) reported that Safari failed `transitioncancel-001.html` when setting `display: none`, whereas MDN lists full support in Safari 13.1, Firefox 53, and Chrome 87 (November 2020 baseline).

## 3. What was looked for and not found

- Live per-browser WPT pass/fail matrix for `transitioncancel` during delay/pending vs. active phases (specifically `display: none` and `visibility: hidden`): not fetched in full. Addresses attempted or identified:
  - `https://wpt.fyi/results/css/css-transitions/event-dispatch.tentative.html` (seen only in search index; full live matrix not retrieved)
- Browser bug-tracker details for Firefox and Chromium implementations of `transitioncancel` and any remaining edge-case differences (for example, hover-loss or hiding during delay vs. active phase):
  - `https://bugzilla.mozilla.org/show_bug.cgi?id=1264125` (browse refused: URL not in search index)
  - `https://bugs.chromium.org/p/chromium/issues/detail?id=642487` (referenced from WebKit Bug 161535; not opened)
  - `https://bugs.webkit.org/show_bug.cgi?id=183864` (duplicate target of WebKit Bug 161535; not opened)
- Any primary specification rule stating that `visibility: hidden` (without `display: none` or DOM removal) cancels a CSS transition: not found in either `https://www.w3.org/TR/css-transitions-1/` or `https://www.w3.org/TR/css-transitions-2/`.
