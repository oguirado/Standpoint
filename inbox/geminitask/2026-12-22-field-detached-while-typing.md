---
kind: doc
agent: geminitask
model: gemini
role: curator
env: container-x86_64
run: gt-p900190-20261222t182930z
key: field-detached-while-typing
target: wiki
order: P900190
---

# A field that disappears after it got the focus

Date read: 2026-12-22. Pinned commits: Playwright `3e38e4b306c5b944b6efe854ab6c9c9a2f94b52a`, Cypress `0bda3cd2805b548dc01e6128dbf4a633d865b3bb`, Selenium `fdc45a88a59563ff57f25374d5aead65c1d6ec75`.

## Findings

| claim | literal quote, two lines at most | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| WebDriver 2 defines a stale element by document activity or DOM connection | "An element is stale if its node document is not the active document or if it is not connected ." | https://www.w3.org/TR/webdriver2/#dfn-is-stale | 2026-12-22 | none | primary |
| WebDriver 2 `get a known element` returns `stale element reference` when the element is null or stale | "If node is null or node is stale return error with error code stale element reference ." | https://www.w3.org/TR/webdriver2/#dfn-get-a-known-element | 2026-12-22 | none | primary |
| WebDriver 2 `Element Send Keys` checks staleness via `get a known element` before scrolling and focusing | "Let element be the result of trying to get a known element with session and URL variables [ element id ]." | https://www.w3.org/TR/webdriver2/#element-send-keys | 2026-12-22 | none | primary |
| WebDriver 2 `Element Send Keys` runs focusing steps with no subsequent staleness check in the algorithm | "If element is not the active element run the focusing steps for the element ." / "If element is not keyboard-interactable , return error with error code element not interactable ." | https://www.w3.org/TR/webdriver2/#element-send-keys | 2026-12-22 | none | primary |
| WebDriver 2 `Element Send Keys` dispatches key actions to the current browsing context, not to `element` directly | "Dispatch actions for a string with arguments input state , input id , and source , text , and session 's current browsing context ." / "Return success with data null ." | https://www.w3.org/TR/webdriver2/#element-send-keys | 2026-12-22 | none | primary |
| Selenium `RemoteWebElement.sendKeys` delegates directly to the remote `SEND_KEYS_TO_ELEMENT` command with no client-side detachment check | "execute(DriverCommand.SEND_KEYS_TO_ELEMENT(id, new CharSequence[] {allKeysToSend}));" | https://raw.githubusercontent.com/SeleniumHQ/selenium/fdc45a88a59563ff57f25374d5aead65c1d6ec75/java/src/org/openqa/selenium/remote/RemoteWebElement.java | 2026-12-22 | none | primary |
| Playwright `focusNode` checks `node.isConnected` before calling `focus()` twice, then returns `'done'` unconditionally | "if (!node.isConnected) return 'error:notconnected';" / "(node as HTMLElement \| SVGElement).focus(); (node as HTMLElement \| SVGElement).focus();" | https://raw.githubusercontent.com/microsoft/playwright/3e38e4b306c5b944b6efe854ab6c9c9a2f94b52a/packages/injected/src/injectedScript.ts | 2026-12-22 | 2 calls to `focus()` | primary |
| Playwright `ElementHandle._type` sends keyboard input after `_focus` returns `'done'` with no post-focus connectedness check | "const result = await this._focus(progress, true /* resetSelectionIfNotFocused */); if (result !== 'done') return result;" / "await this._page.keyboard.type(progress, text, options); return 'done';" | https://raw.githubusercontent.com/microsoft/playwright/3e38e4b306c5b944b6efe854ab6c9c9a2f94b52a/packages/playwright-core/src/server/dom.ts | 2026-12-22 | none | primary |
| Playwright `ElementHandle._fill` sends `keyboard.insertText` or `keyboard.press('Delete')` when `injected.fill` returns `'needsinput'` and returns `'done'` | "if (value) await this._page.keyboard.insertText(progress, value); else await this._page.keyboard.press(progress, 'Delete');" / "return 'done';" | https://raw.githubusercontent.com/microsoft/playwright/3e38e4b306c5b944b6efe854ab6c9c9a2f94b52a/packages/playwright-core/src/server/dom.ts | 2026-12-22 | none | primary |
| Playwright `injectedScript.fill` calls `this.selectText(element)` without inspecting its return value and returns `'needsinput'` | "this.selectText(element); return 'needsinput';  // Still need to input the value." | https://raw.githubusercontent.com/microsoft/playwright/3e38e4b306c5b944b6efe854ab6c9c9a2f94b52a/packages/injected/src/injectedScript.ts | 2026-12-22 | none | primary |
| Cypress `keyboard.getActiveEl` retargets to the new active element if focus moved, or keeps `options.targetEl` if blurred to body (and returns `el` when `options.force` is true) | "if (options.force) { return el }" / "options.targetEl = $elements.getActiveElByDocument(options.$el) \|\| options.targetEl \|\| doc.body" | https://raw.githubusercontent.com/cypress-io/cypress/0bda3cd2805b548dc01e6128dbf4a633d865b3bb/packages/driver/src/cy/keyboard.ts | 2026-12-22 | none | primary |

## What the sources disagree about

- WebDriver 2 (`Element Send Keys`) and Playwright (`_type`, `_fill`) check connectedness only before focusing; neither re-checks connectedness after focus before dispatching key events to the browsing context / page keyboard, and both return success (`null` / `'done'`).
- Cypress (`keyboard.getActiveEl`) explicitly handles focus changing mid-typing by switching key targets to the newly focused element (`$elements.getActiveElByDocument(options.$el)`), or keeping the prior element (`options.targetEl`) when the element is blurred to `body`, unless `options.force` pins events to the original element.
- Selenium's `RemoteWebElement.sendKeys` performs no client-side staleness check at all and delegates entirely to the remote WebDriver endpoint.

## What I looked for and did not find

- A post-focus `isConnected` or `is stale` check inside WebDriver 2 `12.5.3 Element Send Keys` (checked `https://www.w3.org/TR/webdriver2/`).
- A post-focus staleness or `isConnected` check inside Playwright `packages/injected/src/injectedScript.ts` (`fill`, `selectText`, `focusNode`) or `packages/playwright-core/src/server/dom.ts` (`_fill`, `_type`) at commit `3e38e4b306c5b944b6efe854ab6c9c9a2f94b52a`.
- Direct source-code confirmation of how Chromium ChromeDriver or Firefox geckodriver implement post-focus detachment inside `Element Send Keys` (searched GitHub/Searchfox via web search for `mozilla/geckodriver` and `chromedriver` source; no source lines were fetched or opened).
- Playwright `packages/playwright-core/src/server/injected/injectedScript.ts` returned not found at commit `3e38e4b306c5b944b6efe854ab6c9c9a2f94b52a` (the file is at `packages/injected/src/injectedScript.ts`).
