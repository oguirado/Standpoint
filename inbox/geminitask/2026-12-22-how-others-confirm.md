---
kind: doc
agent: geminitask
model: Gemini
role: curator
env: container-x86_64
run: gt-20261222-1731-p900130
key: how-others-confirm
target: wiki
order: P900130
---

Most inspected computer-use and browser tools do not verify a click's semantic effect with deterministic pixel or DOM diffing inside the action call itself. They either wait a fixed delay or for network quiet and return a new screenshot/page state for the model to judge, or (Playwright) check pre-action actionability only. The main exception in the inspected code is Skyvern's deterministic custom-select/autocomplete readback, which fails the click (`terminal_unverified_click`) when post-click state cannot be verified. None of the inspected codebases or docs reported a failure rate specifically for post-action confirmation.

## 1. Evidence table

| claim | literal quote | URL | date read | number and unit | source type |
|---|---|---|---|---|---|
| OSWorld `step()` waits a fixed pause and returns a fresh observation without checking whether the action achieved its intended effect `[CITED] desktop_env/desktop_env.py:530@c357695dc49cef6aef5c9fd80fd47e3dcc65764d`. | `"def step(self, action, pause=2):"` / `"observation = self._get_obs()"` | https://github.com/xlang-ai/OSWorld/blob/c357695dc49cef6aef5c9fd80fd47e3dcc65764d/desktop_env/desktop_env.py#L530-L575 | 2026-12-22 | `2 s` (`pause=2`) | primary |
| OSWorld's observation dictionary exposes screenshot plus optional accessibility tree and terminal output `[CITED] desktop_env/desktop_env.py:452@c357695dc49cef6aef5c9fd80fd47e3dcc65764d`. | `"We provide screenshot, accessibility_tree (optional), terminal (optional), and instruction."` | https://github.com/xlang-ai/OSWorld/blob/c357695dc49cef6aef5c9fd80fd47e3dcc65764d/desktop_env/desktop_env.py#L451-L459 | 2026-12-22 | none | primary |
| Anthropic `computer-use-demo` sleeps a fixed delay after `shell()` commands when `take_screenshot=True`, then captures a new screenshot `[CITED] computer-use-demo/computer_use_demo/tools/computer.py:99@9089c6a3c9cee90dcc882aacad5a7b79589d890d`. | `"_screenshot_delay = 2.0"` / `"await asyncio.sleep(self._screenshot_delay)"` | https://github.com/anthropics/anthropic-quickstarts/blob/9089c6a3c9cee90dcc882aacad5a7b79589d890d/computer-use-demo/computer_use_demo/tools/computer.py#L99-L271 | 2026-12-22 | `2.0 s` | primary |
| Anthropic `loop.py` asks the model to confirm GUI launches via screenshot and aborts remaining calls in a batch after an earlier tool error `[CITED] computer-use-demo/computer_use_demo/loop.py:44@9089c6a3c9cee90dcc882aacad5a7b79589d890d`. | `"Take a screenshot to confirm it did."` / `"Not executed: an earlier computer action in this turn failed."` | https://github.com/anthropics/anthropic-quickstarts/blob/9089c6a3c9cee90dcc882aacad5a7b79589d890d/computer-use-demo/computer_use_demo/loop.py#L44-L75 | 2026-12-22 | none | primary |
| OpenAI's computer-use guide tells the model to inspect the screen after a short group of actions. | `"Use screenshot coordinates and check the screen after a short group of actions."` | https://developers.openai.com/api/docs/guides/tools-computer-use.md | 2026-12-22 | none | primary |
| OpenAI's integration recipe explicitly warns to verify asynchronous file saves independently of the screenshot. | `"Saving is asynchronous; check the file independently of the screenshot."` | https://developers.openai.com/api/docs/guides/tools-computer-use-integration.md | 2026-12-22 | none | primary |
| Playwright verifies element actionability *before* clicking, not the post-click effect; post-action checks are separate `expect()` assertions. | `"Playwright performs a range of actionability checks on the elements before making actions to ensure these actions behave as expected."` | https://playwright.dev/docs/actionability | 2026-12-22 | `2` consecutive animation frames (`Stable`) | primary |
| Stagehand waits for document readiness and network quiet before returning from `act()` handling, without checking semantic effect `[CITED] packages/extension/handlers/handlerUtils/actHandlerUtils.ts:492@ac32c0fec8a0cd1484cb4a1e66cc012c47da709d`. | `"if (inflight.size === 0 && !quietTimer) quietTimer = setTimeout(() => resolveDone(), 500);"` | https://github.com/browserbase/stagehand/blob/ac32c0fec8a0cd1484cb4a1e66cc012c47da709d/packages/extension/handlers/handlerUtils/actHandlerUtils.ts#L444-L492 | 2026-12-22 | `500 ms` quiet window; `5000 ms` default `overallTimeout` | primary |
| `browser-use` provides a CDP network-idle helper for actions that trigger XHR/fetch without a visible DOM change `[CITED] browser_use/repl/network_idle.py:15@68dd14f0b5203a086dac0f50acee6b3322e4bd7f`. | `"Wait until all in-flight requests finish and no Network.* events arrive for idle_ms ms."` | https://github.com/browser-use/browser-use/blob/68dd14f0b5203a086dac0f50acee6b3322e4bd7f/browser_use/repl/network_idle.py#L14-L18 | 2026-12-22 | `timeout=10.0 s`, `idle_ms=500 ms` | primary |
| `browser-use` runs a separate end-of-run LLM judgement over the trace and final screenshots; a judge failure does not fail the run `[CITED] browser_use/agent/service.py:239@68dd14f0b5203a086dac0f50acee6b3322e4bd7f`. | `"after each run one more request to the same llm judges it against the task: result.judgement"` / `"A failure is logged and leaves result.judgement None: the judge never fails a run."` | https://github.com/browser-use/browser-use/blob/68dd14f0b5203a086dac0f50acee6b3322e4bd7f/browser_use/agent/service.py#L239-L641 | 2026-12-22 | none | primary |
| Skyvern runs explicit post-click readback verification for custom-select options and emits `terminal_unverified_click` when unverified `[CITED] skyvern/webeye/actions/handler.py:15966@645f87f745d3190f83964f17611baddba9b178f9`. | `"verified, verify_branch = await _verify_custom_select_option_with_settle("` / `"emit(CustomSelectFamilyOutcome.terminal_unverified_click)"` | https://github.com/Skyvern-AI/skyvern/blob/645f87f745d3190f83964f17611baddba9b178f9/skyvern/webeye/actions/handler.py#L15966-L16036 | 2026-12-22 | none | primary |

## 2. What the sources disagree about

- **Who confirms the effect:** Anthropic's demo and OpenAI's guide leave confirmation to the model inspecting a new screenshot; Playwright leaves it to explicit caller assertions; Skyvern performs deterministic post-click readback inside specific handlers.
- **When to check:** `browser-use`'s judge checks once at the end of the run, OpenAI's guide checks after a short batch of actions, and OSWorld / Anthropic `computer.py` / Skyvern custom-select check after individual steps.
- **Screenshot sufficiency:** Anthropic `loop.py` instructs the model to confirm via screenshot, whereas OpenAI's integration recipe explicitly warns to verify asynchronous side effects independently of the screenshot.

## 3. What I looked for and did not find

- **Reported failure rates for post-action confirmation specifically** (separate from overall task success rates) in all five repositories and official docs listed in the table above.
- **Full-page primary text of WebArena and OSWorld-Pro papers**, which could not be fetched live through the browsing tool and were therefore excluded rather than quoted from search snippets:
  - `https://arxiv.org/html/2307.13854v4` (fetch blocked: not available in search index)
  - `https://arxiv.org/html/2609.24890v1` (fetch blocked: not available in search index)
- **A deterministic post-click pixel-diff confirmation gate** or hover/focus-ring filtering rule in `browser-use`, `stagehand`, `anthropic-quickstarts`, `OSWorld`, or Playwright docs.
