---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-20261222-1718z-p900080
key: hover-versus-effect
target: wiki
order: P900080
---

# Telling the effect of a click from hover and focus paint

## Evidence table

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| Playwright does not suppress hover styles automatically; its docs advise moving the pointer away before capture | "Screenshots capture any hover effects present in the page at the moment. To avoid hover effects, move the mouse to a position that does not trigger them, or hover an element that has no effects, before taking the screenshot: `await page.mouse.move(-1, -1);`" | https://playwright.dev/docs/test-snapshots | 2026-12-22 | none | primary |
| Playwright stops CSS animations, CSS transitions, and Web Animations and hides the text caret by default | "When set to \"disabled\" , stops CSS animations, CSS transitions and Web Animations. ... finite animations are fast-forwarded to completion ... infinite animations are canceled to initial state ... Defaults to \"disabled\"" / "When set to \"hide\" , screenshot will hide text caret. ... Defaults to \"hide\" ." | https://playwright.dev/docs/api/class-pageassertions | 2026-12-22 | none | primary |
| Playwright masks dynamic elements with a solid box and uses a YIQ color difference threshold | "Masked elements will be overlaid with a pink box #FF00FF (customized by maskColor) that completely covers its bounding box." / "An acceptable perceived color difference in the YIQ color space between the same pixel in compared images, between zero (strict) and one (lax) ... Defaults to 0.2 ." | https://playwright.dev/docs/api/class-pageassertions | 2026-12-22 | `0.2` YIQ color difference (0–1); `#FF00FF` mask | primary |
| Playwright waits for two matching consecutive screenshots before comparing against the baseline | "This function will wait until two consecutive page screenshots yield the same result, and then compare the last screenshot with the expectation." | https://playwright.dev/docs/api/class-pageassertions | 2026-12-22 | `2` consecutive screenshots | primary |
| Cypress disables JavaScript timers and CSS animations by default during capture, and blacks out selectors except on runner captures | "When true, prevents JavaScript timers ( setTimeout , setInterval , etc) and CSS animations from running while the screenshot is taken." / "Array of string selectors used to match elements that should be blacked out when the screenshot is taken. Does not apply to runner captures." | https://docs.cypress.io/api/cypress-api/screenshot-api | 2026-12-22 | none | primary |
| Percy freezes animated GIFs on the first frame and freezes most CSS animation and transition styles | "Freeze animated GIFs on the first frame." / "Freeze most CSS animation and transition styles." | https://www.browserstack.com/docs/percy/stabilize-screenshots/animations | 2026-12-22 | `1`st frame (GIFs) | primary |
| Applitools Eyes excludes mismatches inside ignore regions and exposes a `hideCaret` option in check settings | "The test will not report any mismatches in an ignore region." / "hideCaret" | https://applitools.com/docs/eyes/sdks/selenium-js/check-settings | 2026-12-22 | none | primary |
| BackstopJS hides or removes dynamic selectors via CSS and tolerates a default mismatch percentage | "Array of selectors set to visibility: hidden" / "The default setting is `0.1`, this may need to be adjusted based on the kinds of testing you're doing." | https://raw.githubusercontent.com/garris/BackstopJS/master/README.md | 2026-12-22 | `0.1` % (`0.00%`–`100.00%`) | primary |
| reg-suit defaults to zero pixel/ratio tolerance and can ignore anti-aliased pixels | "thresholdRate?: number;     // default 0" / "Enable antialias, so that anti-aliased pixels are detected and ignored when comparing images." | https://raw.githubusercontent.com/reg-viz/reg-suit/master/README.md | 2026-12-22 | `0` ratio (`0`–`1`); `0` pixels | primary |
| Loki disables all pointer events via CSS to prevent hover styles at the origin | "`* { pointer-events: none !important; }`" / "`// Disable pointer events to avoid having hover styles for elements at the 0 by 0 position.`" | https://raw.githubusercontent.com/oblador/loki/master/packages/browser/src/disable-pointer-events.js | 2026-12-22 | `(0, 0)` position | primary |
| Loki makes text carets transparent via injected CSS | "`* { caret-color: transparent !important; }`" / "`// Make blinking input carets transparent to avoid flakiness.`" | https://raw.githubusercontent.com/oblador/loki/master/packages/browser/src/disable-input-caret.js | 2026-12-22 | none | primary |
| Loki strips CSS transitions/animations and fast-forwards `requestAnimationFrame` with hard frame and settle limits | "`-webkit-transition: none !important; transition: none !important; -webkit-animation: none !important; animation: none !important;`" / "`const frameDuration = 16; const maxFrames = 1000;`" | https://raw.githubusercontent.com/oblador/loki/master/packages/browser/src/disable-animations.js | 2026-12-22 | `16` ms/frame; `1000` frames; `10x` speed; `50` ms quiet timer | primary |

## What the sources disagree about

- **Hover handling:** Playwright leaves hover paint in the capture and asks callers to move the pointer to `(-1, -1)`; Loki injects `pointer-events: none !important` globally to prevent hover at `(0, 0)`.
- **Finite vs. infinite animations:** Playwright fast-forwards finite animations to completion and cancels infinite animations to their initial state; Loki strips CSS transitions/animations outright and advances `requestAnimationFrame` up to `1000` frames before forcing a pause.
- **Default mismatch tolerance:** reg-suit defaults to `0` (`thresholdRate` and `thresholdPixel`), BackstopJS defaults to `0.1`%, and Playwright defaults to a per-pixel YIQ `threshold` of `0.2` with `maxDiffPixels` unset.
- **Dynamic element exclusion:** Playwright overlays `#FF00FF` mask boxes over bounding boxes, Cypress blacks out selectors (except `runner` captures), BackstopJS sets `visibility: hidden` or `display: none`, and Applitools drops mismatches in ignore regions.

## What I looked for and did not find

- **Automatic suppression or masking of CSS focus rings (`:focus` / `:focus-visible` outlines):** None of the seven reviewed tools documented built-in focus-ring suppression or masking on the pages read:
  - `https://playwright.dev/docs/test-snapshots`
  - `https://playwright.dev/docs/api/class-pageassertions`
  - `https://docs.cypress.io/api/cypress-api/screenshot-api`
  - `https://www.browserstack.com/docs/percy/stabilize-screenshots/animations`
  - `https://applitools.com/docs/eyes/sdks/selenium-js/check-settings`
  - `https://raw.githubusercontent.com/garris/BackstopJS/master/README.md`
  - `https://raw.githubusercontent.com/reg-viz/reg-suit/master/README.md`
  - `https://raw.githubusercontent.com/oblador/loki/master/packages/browser/src/disable-pointer-events.js`
  - `https://raw.githubusercontent.com/oblador/loki/master/packages/browser/src/disable-input-caret.js`
  - `https://raw.githubusercontent.com/oblador/loki/master/packages/browser/src/disable-animations.js`
- **Built-in hover, caret, or animation suppression in reg-suit:** `https://raw.githubusercontent.com/reg-viz/reg-suit/master/README.md` covers image-diff thresholds (`thresholdRate`, `thresholdPixel`, `matchingThreshold`) and `enableAntialias`, with no hover, focus, caret, or animation controls.
- **Automatic caret hiding or hover suppression in Cypress `Cypress.Screenshot`:** `https://docs.cypress.io/api/cypress-api/screenshot-api` covers `disableTimersAndAnimations` and `blackout`, with no built-in caret or hover option.
- **Caret or hover suppression on Percy's animations page:** `https://www.browserstack.com/docs/percy/stabilize-screenshots/animations` covers GIF, CSS, jQuery, SVG, Highcharts, Velocity, and Greensock animation freezing, with no caret or hover suppression rules.
