---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261222-p900120
key: work-in-progress-on-pages
target: wiki
order: P900120
---

**TL;DR:** WAI-ARIA defines `aria-busy`, `aria-live`, `role="log"`, `role="status"`, and `aria-disabled` to expose ongoing updates and inactive controls, but specification language uses `MAY` and treats politeness levels as overridable suggestions. Empirical testing (`a11ysupport.io`, TetraLogical) reports partial, inconsistent screen-reader support (`aria-busy` 14/22, `aria-live` 38/44), while Playwright explicitly discourages `networkidle` (500 ms quiet) in favor of assertions. No retrieved primary source directly benchmarked streaming, piece-by-piece text completion.

## 1. Sources and Literal Quotes

| claim | literal quote | URL | date read | number and unit | primary or secondary |
|---|---|---|---|---|---|
| `aria-busy` indicates an element is being modified and lets assistive technologies wait before exposing updates. | "Indicates an element is being modified and that assistive technologies MAY want to wait until the modifications are complete before exposing them to the user." | https://www.w3.org/TR/wai-aria-1.2/ | 2026-12-22 | none | primary |
| `aria-busy="true"` may defer owned-content updates until `aria-busy` becomes `false`. | "When aria-busy is true for an element, assistive technologies MAY ignore changes to content owned by that element and then process all changes made during the busy period as a single, atomic update when aria-busy becomes false ." | https://www.w3.org/TR/wai-aria-1.2/ | 2026-12-22 | none | primary |
| `aria-live` politeness values are suggestions that user agents, assistive technologies, or users may override. | "Politeness levels are essentially an ordering mechanism for updates and serve as a strong suggestion to user agents or assistive technologies. The value may be overridden by user agents, assistive technologies, or the user." | https://www.w3.org/TR/wai-aria-1.2/ | 2026-12-22 | none | primary |
| `role="log"` marks ordered, append-only updates (such as chat logs) with implicit `aria-live="polite"`. | "A type of live region where new information is added in meaningful order and old information may disappear." / "Elements with the role log have an implicit aria-live value of polite ." | https://www.w3.org/TR/wai-aria-1.2/ | 2026-12-22 | none | primary |
| `role="status"` marks advisory live-region updates not important enough for an alert. | "A type of live region whose content is advisory information for the user but is not important enough to justify an alert , often but not necessarily presented as a status bar." | https://www.w3.org/TR/wai-aria-1.2/ | 2026-12-22 | none | primary |
| `aria-disabled` marks an element perceivable but not operable, and advises a visual change. | "Indicates that the element is perceivable but disabled, so it is not editable or otherwise operable ." / "Disabled elements might not receive focus from the tab order." | https://www.w3.org/TR/wai-aria-1.2/ | 2026-12-22 | none | primary |
| WAI-ARIA APG prefers `aria-disabled` over HTML `disabled` when keeping the button in Tab order helps screen-reader users. | "Note: aria-disabled is preferable to the HTML disabled attribute because this is a circumstance where screen reader users benefit from the disabled button being included in the page Tab sequence." | https://www.w3.org/WAI/ARIA/apg/patterns/carousel/ | 2026-12-22 | none | primary |
| MDN advises pairing a progress bar describing a loading region with `aria-describedby` and `aria-busy="true"`. | "If the progress bar is describing the loading progress of a particular region of a page, include the aria-describedby attribute to reference the progress bar's status, and set the aria-busy attribute to true on the region until it is finished loading." | https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/progressbar_role | 2026-12-22 | none | secondary |
| `a11ysupport.io` rates `aria-busy` as partial; only JAWS conveyed `"true"` in its basic `div` test matrix. | "Screen Reader support level: partial (14/22)" / "Results across all tests for this feature range from 5 years ago to 7 years ago." | https://a11ysupport.io/tech/aria/aria-busy_attribute | 2026-12-22 | 14/22; 5 to 7 years old (last update 2021-07-15) | primary |
| `a11ysupport.io` rates `aria-live` as partial across screen readers (e.g., `assertive` interruption not supported on JAWS, Orca, or TalkBack). | "Screen Reader support level: partial (38/44)" / "Results across all tests for this feature range from 4 years ago to 6 years ago." | https://a11ysupport.io/tech/aria/aria-live_attribute | 2026-12-22 | 38/44; 4 to 6 years old (last update 2022-11-04) | primary |
| TetraLogical reports live regions are flaky and pre-populated non-`alert` live regions generally fail to announce initial content. | "Live regions have a reputation for being \"flaky\" and inconsistent." / "All of these approaches generally fail to produce the desired result." | https://tetralogical.com/blog/2024/05/01/why-are-my-live-regions-not-working/ | 2026-12-22 | none | primary |
| Playwright discourages `networkidle` (500 ms quiet); Puppeteer defines `networkidle0` and `networkidle2` using a 500 ms quiet window. | "'networkidle' - DISCOURAGED consider operation to be finished when there are no network connections for at least 500 ms." / "Waits till there are no more than 2 network connections for at least `500` ms." | https://playwright.dev/docs/api/class-page (and https://pptr.dev/api/puppeteer.puppeteerlifecycleevent) | 2026-12-22 | 500 ms; 0 or 2 connections | primary |

## 2. What the sources disagree about

- **`aria-busy="true"` reliability:** WAI-ARIA 1.2 and MDN specify setting `aria-busy="true"` to defer announcements during updates, while `a11ysupport.io` (14/22) reports only JAWS conveyed `"true"` in its test matrix (Narrator, NVDA, Orca, TalkBack, VoiceOver iOS/macOS all recorded `none`).
- **`aria-disabled` vs. HTML `disabled`:** WAI-ARIA 1.2 states disabled elements might not receive focus from the tab order; the APG Carousel Pattern recommends `aria-disabled` over HTML `disabled` where screen-reader users benefit from keeping the button in the Tab sequence.
- **`aria-live` consistency:** WAI-ARIA 1.2 defines `polite`/`assertive` ordering semantics, whereas `a11ysupport.io` (38/44) and TetraLogical document inconsistent browser/screen-reader behavior and note that spec vagueness contributes to divergence across implementations.
- **Network silence as a completion signal:** Puppeteer exposes `networkidle0` and `networkidle2` as lifecycle events (500 ms quiet window), whereas Playwright marks `networkidle` as `DISCOURAGED` and directs testers to rely on web assertions to assess readiness.

## 3. What I looked for and did not find

- **Streaming / piece-by-piece completion reliability:** No primary source among `https://www.w3.org/TR/wai-aria-1.2/`, `https://a11ysupport.io/tech/aria/aria-busy_attribute`, `https://a11ysupport.io/tech/aria/aria-live_attribute`, or `https://playwright.dev/docs/api/class-page` benchmarked whether these signals reliably detect the end of a streaming response that pauses mid-output; `https://playwright.dev/docs/api/class-page` contains 0 occurrences of `aria-busy`.
- **Recent (2024–2026) `aria-busy` test results:** `https://a11ysupport.io/tech/aria/aria-busy_attribute` explicitly warns that its test data is 5 to 7 years old (last test update `2021-07-15`).
- **Raw-HTML `aria-disabled` support score:** `https://a11ysupport.io/tech/aria/aria-disabled_attribute` returned HTTP 200, but the literal string `Screen Reader support level` was not present in the raw HTML returned to `curl`.
