---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: geminitask-p900210-20261222
key: unused-preload
target: wiki
order: P900210
---

## TL;DR

Chrome DevTools Protocol (`Preload` domain) and DevTools UI distinguish fetched-but-unused speculations (`PrefetchSuccessfulButNotUsed`, `PrefetchNotUsedCookiesChanged`, `TriggerDestroyed`, activation parameter mismatch) from speculations blocked before fetching (`PrefetchNotEligiblePreloadingDisabled`, `PreloadingDisabled`, `detailedStatusNotTriggered`), though the initiating page itself cannot read those statuses directly. The DevTools Speculative loads tabs do not cover `<link rel="preload">`, `<link rel="prefetch">`, or legacy `<link rel="prerender">`. Among opened primary sources, only Cloudflare Speed Brain published a prefetch hit rate (94% navigated to under conservative eagerness, implying ~6% unused); Ray-Ban and Monrif case studies reported LCP/engagement without waste shares.

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| CDP `PrefetchStatus` separates fetched-and-unused prefetch from preloading-disabled before fetch | "PrefetchSuccessfulButNotUsed" / "PrefetchNotEligiblePreloadingDisabled" | https://cdpstatus.reactnative.dev/devtools-protocol/tot/Preload | 2026-12-22 | none | secondary (CDP tip-of-tree mirror) |
| CDP `PrefetchStatus` separates cookie-changed discard after fetch from data-saver block before fetch | "PrefetchNotUsedCookiesChanged" / "PrefetchNotEligibleDataSaverEnabled" | https://cdpstatus.reactnative.dev/devtools-protocol/tot/Preload | 2026-12-22 | none | secondary (CDP tip-of-tree mirror) |
| CDP `PrerenderFinalStatus` distinguishes destroyed trigger from preloading disabled | "TriggerDestroyed" / "PreloadingDisabled" | https://cdpstatus.reactnative.dev/devtools-protocol/tot/Preload | 2026-12-22 | none | secondary (CDP tip-of-tree mirror) |
| DevTools UI states when a prerender was blocked before starting vs. fetched and unused at activation | "The prerender was not performed because the user disabled preloading in their browser settings." / "The prerender was not used because during activation time, different navigation parameters (e.g., HTTP headers) were calculated than during the original prerendering navigation request." | https://chromium.googlesource.com/devtools/devtools-frontend/+/f96058a6745d1bdd1eb7070f48e8b674571472d8/front_end/panels/application/preloading/components/PreloadingDetailsReportView.ts | 2026-12-22 | none | primary |
| DevTools UI status labels separate not-triggered attempts from ready-for-navigation attempts | "Preloading attempt is not yet triggered." / "Preloading finished and the result is ready for the next navigation." | https://chromium.googlesource.com/devtools/devtools-frontend/+/f96058a6745d1bdd1eb7070f48e8b674571472d8/front_end/panels/application/preloading/components/PreloadingDetailsReportView.ts | 2026-12-22 | none | primary |
| DevTools Speculative loads tabs do not cover `<link rel="preload">`, `<link rel="prefetch">`, or legacy `<link rel="prerender">` | "These tabs cannot be used to debug subresource preloading using <link rel=\"preload\"> , subresource prefetching using <link rel=\"prefetch\"> , nor the older <link rel=\"prerender\"> no-state prefetching." | https://developer.chrome.com/docs/devtools/application/debugging-speculation-rules | 2026-12-22 | none | primary |
| Initiating page cannot directly inspect whether speculation attempts ran, succeeded, or were held back | "Unfortunately, the page initiating the speculations is not able to directly see the status of speculation attempts. Additionally, attempts cannot presumed to have been triggered since the browser may hold back speculations in certain circumstances." | https://developer.chrome.com/docs/web-platform/implementing-speculation-rules | 2026-12-22 | none | primary |
| Chrome's omnibox triggers prerender only above 50% prediction confidence | "For a greater than 30% confidence level (shown in amber), Chrome proactively preconnects to the domain, but does not prerender the page. For a greater than 50% confidence level (shown in green), Chrome will prerender the URL." | https://developer.chrome.com/docs/web-platform/prerender-pages | 2026-12-22 | >30% (preconnect), >50% (prerender) | primary |
| Chrome discards anonymous cross-origin prefetch responses when the user has cookies for the target site | "Chrome will still send the anonymous prefetch request (without cookies) so the site (Google Search in this case) is unable to know the user has cookies for a third-party site, but the prefetch response will be discarded." | https://developer.chrome.com/blog/search-speculation-rules | 2026-12-22 | none | primary |
| Cloudflare Speed Brain reported 94% navigation-hit accuracy with conservative prefetching (July 2024 experiment) | "We found that we were able to prefetch the correct content, content that would in fact be navigated to by the users, 94% of the time." | https://blog.cloudflare.com/introducing-speed-brain/ | 2026-12-22 | 94% correct | primary |
| Cloudflare reported navigational prefetches at roughly 1% of daily HTML requests on Speed Brain sites | "Around 1% of those requests are for navigational prefetching made by the visitors." | https://blog.cloudflare.com/introducing-speed-brain/ | 2026-12-22 | ~1% of HTML requests | primary |

## 2. What the sources disagree about

- **Visibility of discarded prefetches:** Google Search's post notes that for cross-origin anonymous prefetches when cookies exist, Chrome still sends the network request and discards the response (preventing the initiating site from knowing cookies exist), whereas Chrome's DevTools `Preload` domain exposes `PrefetchNotEligibleUserHasCookies` and `PrefetchNotUsedCookiesChanged` locally in DevTools.
- **Cost of wrong guesses:** Cloudflare's blog cites "94% of the time" hit accuracy under conservative eagerness (touch/click down), while Chrome's implementation guide warns generally that "the more aggressive the speculation strategy, the higher risk of wastage" without publishing a single fleet-wide wrong-guess share across eagerness levels.
- **Scope of "preload" diagnostics:** Chrome's debugging guide explicitly restricts Speculative loads tabs to Speculation Rules navigations, excluding `<link rel="preload">` / `<link rel="prefetch">`, which share the word "preload" with the CDP `Preload` domain.

## 3. What I looked for and did not find

- **Hit rate / wrong-guess share in Chrome's own Speculation Rules case studies:**
  - `https://web.dev/case-studies/rayban-speculation-rules` — opened; reports LCP and conversion/bfcache metrics, no prefetch/prerender hit rate or wasted-speculation percentage.
  - `https://web.dev/case-studies/monrif-cwv` — opened; reports LCP improvement and prerender volume peaks, no unused or wrong-guess share.
- **Secondary blog post with moderate/conservative hit-rate figures (85% / 60% in search snippet):**
  - `https://medium.com/@coders.stop/i-tested-the-speculation-rules-api-in-a-real-project-cc3b48775de4` — paywalled (`URL_FETCH_STATUS_PAYWALLED`); excluded from table per rules.
- **Official `chromedevtools.github.io` host for CDP `Preload` spec:** not returned in search results; used `https://cdpstatus.reactnative.dev/devtools-protocol/tot/Preload` and labeled it secondary.
- **Published wrong-guess shares for `<link rel="preload">` ("was preloaded using link preload but not used"):** searched (`"unused preload" OR "was preloaded using link preload but not used" Chrome DevTools`); only Q&A threads returned, no primary measurement dataset.
