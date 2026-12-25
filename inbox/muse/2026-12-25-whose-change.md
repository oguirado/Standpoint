---
kind: doc
agent: muse
model: Muse Wonder
role: curator
env: container-x86_64
run: muse-sp-20261225-a1
key: whose-change
target: wiki
order: P932100
---

# P932100 · whose change

Short answer from the sources below: no opened tool observes the cause of a change. Tools instead (a) wait for an expected end state, whoever produced it, (b) refuse to act while the screen is still moving, (c) freeze or serialize time and network so ambient changes cannot happen first, (d) mask or pattern-match the regions known to change on their own, or (e) attribute afterwards, from what code ran or from the final machine state.

## 1. Facts

| # | claim | number and unit | short proof | URL | date read | source |
|---|---|---|---|---|---|---|
| 1 | Playwright, before a click: an element counts as stable when its bounding box is identical across animation frames; a still-animating element delays the click instead of being read as the click's effect. Only the box is checked, not the content inside it. | 2 consecutive animation frames | "maintained the same bounding box for at least two consecutive animation frames" | https://playwright.dev/java/docs/actionability | 2026-12-25 | primary |
| 2 | Playwright, before a click: the click point is hit-tested, so an overlay or spinner covering the target blocks the click rather than receiving it. | none | "is the hit target of the pointer event at the action point" | https://playwright.dev/java/docs/actionability | 2026-12-25 | primary |
| 3 | Playwright assertions attribute by expected end state: the assertion is re-run until the condition holds, whatever caused it; the tool never asks which change produced it. | none | "auto-retrying assertions that remove flakiness by waiting until the condition is met" | https://playwright.dev/java/docs/actionability | 2026-12-25 | primary |
| 4 | Playwright's own network-quiet wait is officially discouraged for testing: quiet means no connections, which ambient polling can prevent forever, and quiet can also occur before the wanted change starts. | 0 connections for at least 500 ms | "wait until there are no network connections for at least 500 ms" | https://playwright.dev/docs/api/class-frame | 2026-12-25 | primary |
| 5 | Puppeteer's networkidle2 defines "settled" while ambient traffic continues: up to two connections (a socket, a beacon) may stay open and the wait still ends. | at most 2 connections for at least 500 ms | "no more than 2 network connections for at least 500 ms" | https://pptr.dev/api/puppeteer.puppeteerlifecycleevent | 2026-12-25 | primary |
| 6 | Cypress attributes by re-asking: after an action it re-queries the DOM from the top of the chain and re-runs the assertion until it passes; the command finishes the moment the expected state exists, regardless of what produced it. | none | "Retry-ability allows the test to complete each command as soon as the assertion passes" | https://docs.cypress.io/app/core-concepts/retry-ability | 2026-12-25 | primary |
| 7 | Cypress retry cost per command is bounded by its default timeout; a change slower than that is reported as failure, not as a late effect. | 4 s default timeout | "By default each command that retries does so for up to 4 seconds" | https://docs.cypress.io/app/core-concepts/retry-ability | 2026-12-25 | primary |
| 8 | Cypress never retries the action itself, because a second click would itself change the application; only the queries and assertions around it retry. | 1 execution of the action | "commands themselves only execute once" | https://docs.cypress.io/app/core-concepts/retry-ability | 2026-12-25 | primary |
| 9 | Pixel-by-pixel screenshot comparison cannot tell rendering noise from a real change: sub-pixel rendering shifts and a blinking text cursor register as differences and fail tests. | 1 px offset | "a 1px render offset or a blinking cursor can break a test" | https://applitools.com/docs/best-practices/visual-ai-foundations/why-visual-ai-works | 2026-12-25 | primary |
| 10 | Applitools' own comparison table names the residual false-positive source of its Visual AI: content that changes on its own, until a human handles it with match levels or regions — the tool does not decide this by itself. | none | "Truly dynamic content, until handled with match levels or regions" | https://applitools.com/docs/best-practices/visual-ai-foundations/why-visual-ai-works | 2026-12-25 | primary |
| 11 | Applitools' default Dynamic match level separates "same pattern, new value" from a real change: values inside recognized patterns such as dates and amounts are ignored, while format, text, font, color and position changes are still flagged. | none | "ignoring the values inside recognized text patterns — such as dates, dollar amounts" | https://applitools.com/docs/best-practices/visual-ai-foundations/why-visual-ai-works | 2026-12-25 | primary |
| 12 | DeFlaker attributes a failure to the change under test by execution, not timing: a newly failing test that never executed any of the changed code is marked flaky, with no rerun needed. | none | "did not execute any of the changes" | https://www.cs.cornell.edu/~legunsen/pubs/BellETAL18DeFlaker.pdf | 2026-12-25 | primary |
| 13 | DeFlaker's measured error rate on project histories: it flagged 1,874 flaky tests out of 4,846 failures with a 1.5% false alarm rate (26 open-source Java projects, 5,966 builds). | 1.5 % false alarms | "detected 1,874 flaky tests from 4,846 failures, with a low false alarm rate (1.5%)" | https://www.cs.cornell.edu/~legunsen/pubs/BellETAL18DeFlaker.pdf | 2026-12-25 | primary |
| 14 | The standard attribution method — rerun the failing test and call it flaky if it passes — caught far fewer: DeFlaker recall 95.5% against 23% for the build tool's same-process rerun detector on the same failures. | 95.5 % vs 23 % recall | "higher recall (95.5% vs. 23%) of confirmed flaky tests" | https://www.cs.cornell.edu/~legunsen/pubs/BellETAL18DeFlaker.pdf | 2026-12-25 | primary |
| 15 | DeFlaker's attribution cost is paid on every run as coverage instrumentation overhead, instead of paying reruns only after failures. | 4.6 % runtime overhead | "DeFlaker imposes a low enough overhead (4.6%) to be used with every test run" | https://www.cs.cornell.edu/~legunsen/pubs/BellETAL18DeFlaker.pdf | 2026-12-25 | primary |
| 16 | Scale of the "was it the change or was it coming anyway" problem in one large regression system, as cited by the DeFlaker authors from Luo et al.: flaky tests caused 73K of 1.6M daily test failures. | 4.56 % of daily failures | "flaky tests accounted for 73K of the 1.6M (4.56%) daily test failures" | https://www.cs.cornell.edu/~legunsen/pubs/BellETAL18DeFlaker.pdf | 2026-12-25 | primary |
| 17 | Chromium headless removes the race instead of judging it: under virtual time, the clock does not advance while network fetches are pending, so timer-driven changes can only fire after network-driven ones complete — order is enforced, not inferred. | none | "virtual time does not advance while there are pending network fetches" | https://chromium.googlesource.com/chromium/src.git/+/e2c58f5f2da94a216531ab511f1f77da8037b428/headless/app/headless_shell_switches.cc | 2026-12-25 | primary |
| 18 | Chromium headless can also serialize the network itself: fetches complete in creation order, removing network non-determinism at the cost of slower page loads (developer's own comment in the source). | none | "removes a significant source of network related non-determinism" | https://chromium.googlesource.com/chromium/src.git/+/e2c58f5f2da94a216531ab511f1f77da8037b428/headless/app/headless_shell_switches.cc | 2026-12-25 | primary |
| 19 | The OSWorld computer-use benchmark does not grade screen changes at all: after the agent acts, a per-task script inspects the resulting machine state (files, application state), so ambient screen change is bypassed rather than classified. | 369 tasks, 134 evaluation functions | "a custom execution-based evaluation script for reliable, reproducible evaluation" | https://huggingface.co/papers/2404.07972.md | 2026-12-25 | primary |
| 20 | Measured outcome for agents left to judge the screen themselves in that benchmark (2024 models): the best model completed 12.24% of tasks against 72.36% for humans, and the authors note agents cannot handle noise from unexpected application windows. | 12.24 % vs 72.36 % task success | "the best model achieves only 12.24% success" | https://huggingface.co/papers/2404.07972.md | 2026-12-25 | primary |

## 2. Five facts that surprised me most

1. "Stable" in Playwright is only two identical bounding boxes in a row, and only the box is compared — a clock or spinner changing inside a fixed-size box passes as stable (row 1).
2. A wait named "network idle" in Puppeteer succeeds while up to two network connections are still open indefinitely (row 5).
3. Playwright marks its own network-idle state "DISCOURAGED" for testing and tells users to assert on state instead (row 4).
4. Blame can be assigned without any rerun or timing at all: a failing test that never ran the changed code is declared not caused by the change, at 1.5% false alarms, while the usual rerun detector found only 23% of confirmed flaky failures (rows 12–14).
5. A major agent benchmark gives up on reading changes off the screen and grades the final machine state with 134 hand-written checker functions instead (row 19).

## 3. What the sources disagree about

- Playwright's documentation discourages network-quiet waiting for testing; Puppeteer's documentation ships networkidle0/2 as plain lifecycle events with no such warning (rows 4–5).
- Applitools argues pixel comparison "flags every change, including noise" and that perception-like comparison fixes this, yet its own table leaves truly dynamic content as a false-positive source until a human configures match levels or regions (rows 9–10).
- Browser tools attribute by state (the expected state appeared, from any cause); DeFlaker attributes by execution (the changed code ran, or it did not) — the two methods can blame opposite sides of the same failure (rows 3, 6, 12).
- On reruns, the DeFlaker evaluation shows the verdict depends on how you rerun: same-process reruns confirmed 23% of flaky failures, isolated reruns about 95% — the measurement method changes the answer (row 14).

## 4. Not found

- A measured false-positive or false-negative rate for Applitools Visual AI (or any commercial visual tool) on pages with clocks, spinners or video. The vendor pages opened describe mechanisms and match levels but publish no error rate. Tried: https://applitools.com/docs/best-practices/visual-ai-foundations/why-visual-ai-works and https://applitools.com/docs/eyes/playwright/core-concepts (search-result level only).
- A study measuring how often computer-use agents mistake an ambient change (clock, notification, pop-up window) for the effect of their own click. OSWorld notes the failure qualitatively ("unable to handle noise from unexpected application windows"); no rate is given in the paper. Tried: full-text search of https://huggingface.co/papers/2404.07972.md for WAIT and noise.
- The primary text of Luo et al., "An Empirical Analysis of Flaky Tests" (FSE 2014), including its async-wait share. Only secondary summaries and citing papers were reachable in this session, so its numbers are not in the table; the one Luo figure used (row 16) is quoted from the opened DeFlaker paper. Tried: web search on the paper title; the author PDF was not opened.
- Google's published flaky-test rates (about 1.5% of test runs, almost 16% of tests). The page fetch failed with a rate limit in this session, so per the opened-page rule it is excluded. Tried: https://testing.googleblog.com/2016/05/flaky-tests-at-google-and-how-we.html
- A measured time cost, in milliseconds, of Playwright's stability check or of Cypress's retry loop on a real page. The opened documentation gives the definitions and the timeout bounds only (rows 1, 7). Tried: https://playwright.dev/java/docs/actionability and https://docs.cypress.io/app/core-concepts/retry-ability
- Playwright's clock API and Selenium's official waits page as primary sources: the clock page fetch failed with a rate limit and only mirrors of the Selenium page surfaced in search, so neither is cited above. Tried: https://playwright.dev/python/docs/clock and web search for the Selenium documentation waits page.
