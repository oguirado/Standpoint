---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-1648z
key: settled-screen
target: wiki
order: P900010
---

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | source |
| --- | --- | --- | --- | --- | --- |
| Playwright defines element stability as an unchanged bounding box across two animation frames | "Element is considered stable when it has maintained the same bounding box for at least two consecutive animation frames." | https://raw.githubusercontent.com/microsoft/playwright/3e38e4b306c5b944b6efe854ab6c9c9a2f94b52a/docs/src/actionability.md | 2026-12-22 | 2 consecutive animation frames | primary |
| Playwright compares exact `top`, `left`, `width`, `height` and drops frames shorter than 15 ms when `_stableRafCount > 1` | "// Drop frames that are shorter than 16ms - WebKit Win bug." / "if (this._stableRafCount > 1 && time - lastTime < 15)" | https://raw.githubusercontent.com/microsoft/playwright/3e38e4b306c5b944b6efe854ab6c9c9a2f94b52a/packages/injected/src/injectedScript.ts | 2026-12-22 | 16 ms (comment); 15 ms (guard) | primary |
| Playwright Chromium requires `rafCountForStablePosition()` of 1 (one match after initial rect, i.e., 2 frames) | "rafCountForStablePosition(): number { return 1; }" | https://raw.githubusercontent.com/microsoft/playwright/3e38e4b306c5b944b6efe854ab6c9c9a2f94b52a/packages/playwright-core/src/server/chromium/crPage.ts | 2026-12-22 | 1 (count after initial sample) | primary |
| Playwright WebKit raises `rafCountForStablePosition()` to 5 when `PLAYWRIGHT_WEBKIT_RAF_COUNT_FIX` is set | "return process.env.PLAYWRIGHT_WEBKIT_RAF_COUNT_FIX ? 5 : 1;" | https://raw.githubusercontent.com/microsoft/playwright/3e38e4b306c5b944b6efe854ab6c9c9a2f94b52a/packages/playwright-core/src/server/webkit/wkPage.ts | 2026-12-22 | 5 or 1 | primary |
| Cypress flags an element as animating when its moved distance exceeds `animationDistanceThreshold` | "If the distance exceeds the animationDistanceThreshold, then we consider the element to be animating." | https://raw.githubusercontent.com/cypress-io/cypress-documentation/0a2bf801859bf427544a58a9ec265038de28a3f4/docs/app/core-concepts/interacting-with-elements.mdx | 2026-12-22 | none | primary |
| Cypress checks the last 2 coordinate samples against a default distance of 5 | "// verify that there is not a distance greater than a default of '5' between the points" | https://raw.githubusercontent.com/cypress-io/cypress/0bda3cd2805b548dc01e6128dbf4a633d865b3bb/packages/driver/src/cy/actionability.ts | 2026-12-22 | 2 samples; 5 (px, per comment) | primary |
| Cypress masks the missing-2-samples error on timeout because it is unhelpful to users (issue #3738) | "this error is purposefully generic because if the actionability check times out, this error is the one displayed to the user" | https://raw.githubusercontent.com/cypress-io/cypress/0bda3cd2805b548dc01e6128dbf4a633d865b3bb/packages/driver/src/cy/actionability.ts | 2026-12-22 | none | primary |
| Selenium Python `WebDriverWait` polls on a fixed sleep interval | "POLL_FREQUENCY: float = 0.5  # How long to sleep in between calls to the method" | https://raw.githubusercontent.com/SeleniumHQ/selenium/fdc45a88a59563ff57f25374d5aead65c1d6ec75/py/selenium/webdriver/support/wait.py | 2026-12-22 | 0.5 s | primary |
| Espresso sets default master, error, and warning idling policy timeouts | ".withIdlingTimeout(60) .withIdlingTimeoutUnit(TimeUnit.SECONDS)" (error 26 s; warning 5 s) | https://raw.githubusercontent.com/android/android-test/d32bb14109c3a7dcff24166dbdbe5c13acd0825e/espresso/core/java/androidx/test/espresso/IdlingPolicies.java | 2026-12-22 | 60 s; 26 s; 5 s | primary |
| Espresso rechecks the main queue at most once after idle checks so periodic frames cannot loop forever | "// Recheck the main queue at most once so resources whose isIdleNow() blocks long enough for a periodic frame to come due (or mutates the UI) cannot loop indefinitely." | https://raw.githubusercontent.com/android/android-test/d32bb14109c3a7dcff24166dbdbe5c13acd0825e/espresso/core/java/androidx/test/espresso/base/UiControllerImpl.java | 2026-12-22 | 1 recheck | primary |
| Appium WebDriverAgent defaults XCUITest quiescence and animation cool-off timeouts | "self.waitForIdleTimeout = 10.;" / "self.animationCoolOffTimeout = 2.;" | https://raw.githubusercontent.com/appium/WebDriverAgent/30aac069ecf7891fe1673482d3e962b181e714b5/WebDriverAgentLib/Utilities/FBConfiguration.m | 2026-12-22 | 10 s; 2 s | primary |
| Appium UiAutomator2 waits up to 10000 ms for UI idle (and 3000 ms for action acknowledgment) | "Maximum timeout in milliseconds to wait until the application user interface enters an idle state." | https://raw.githubusercontent.com/appium/appium-uiautomator2-driver/bc6cea41590d10710050adcc31f5c3184a0de52b/docs/reference/settings.md | 2026-12-22 | 10000 ms; 3000 ms | primary |

## 2. What the sources disagree about

- **Exactness vs. pixel slack:** Playwright requires exact bounding-box equality (`===`), whereas Cypress allows up to 5 px movement between two samples.
- **Signal model:** Playwright counts animation frames (`rafCount` of 1 or 5 after the first sample); Espresso checks the main queue, async tasks, and registered idling resources; Selenium `WebDriverWait` uses a 0.5 s polling sleep; Appium/WDA delegate to OS-level idle timeouts.
- **Default timeouts:** Espresso uses 60 s (master) / 26 s (dynamic error) / 5 s (warning); WebDriverAgent and UiAutomator2 use 10 s for idle wait.
- **Avoiding hangs vs. false idle:** Espresso limits post-idle main-queue rechecks to 1 to avoid infinite loops from periodic frames; WebDriverAgent skips quiescence entirely when `waitForIdleTimeout < DBL_EPSILON` and logs "Making it to believe it is idling".

## 3. What I looked for and did not find

- `https://developer.apple.com/documentation/xctest/xcuiapplication/waitforquiescenceincludinganimationsidle` — HTTP 404 (Apple does not document XCUITest's internal quiescence algorithm at this URL).
- `waitForIdleTimeout` in `https://raw.githubusercontent.com/appium/appium-uiautomator2-driver/bc6cea41590d10710050adcc31f5c3184a0de52b/README.md` — not present there (found in `docs/reference/settings.md` instead).
- `LOOKAHEAD_TIME_MS` in `https://raw.githubusercontent.com/android/android-test/d32bb14109c3a7dcff24166dbdbe5c13acd0825e/espresso/core/java/androidx/test/espresso/base/Interrogator.java` and `QueueInterrogator.java` — no match found at this commit.

## 4. Reading test

- URL: `https://raw.githubusercontent.com/oguirado/Standpoint/a37f3d10bb5770cab32d83bd512c033ff1795a91/src/authority.rs`
- Size in bytes: `652925`
- Last non-empty line: `}`
