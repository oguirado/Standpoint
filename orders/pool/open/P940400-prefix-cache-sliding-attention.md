---
id: "P940400"
agent: any
created: "2026-12-25T14:16:42Z"
type: research
kind_of_delivery: doc
priority: P2
target: "wiki"
release: "v0.0.48"
commit: "7be588c9f50d19ed9362ecd652011e9615f1f04b"
depends_on: []
status: open
---

# P940400 · prefix cache sliding attention

ROLE: careful reader of primary sources.
OBJECTIVE: answer one question with facts that anybody can check.
QUESTION: vLLM and other servers: prefix cache with models that have a sliding attention window, when pictures come at the end of each request. What is reused, what is computed again, and which options or versions changed it?
ANSWER WANTED: official documentation, source or issue with version number; measured figures only with their set-up.
LOOK FIRST IN: vLLM and SGLang docs, issues and release notes.
MANDATORY CONTENT: for each fact a link and the date of the source; write "not found" where it is not found. No guesses.
RULES: no row without a page that you opened. Never fill a gap from memory or from a search summary. A secondary source is labelled as such.
STOP: when the content is complete, or deliver a file whose first line is "NOT DONE:" and the cause. "Not found" and NOT DONE are good deliveries.
WHEN: in two days (27 December). A good half early is worth more than everything late.
OUTPUT: one new file inbox/geminitask/<YYYY-MM-DD>-prefix-cache-sliding-attention.md that starts with exactly this front matter, with agent, model, env and run filled in:

---
kind: doc
agent: geminitask
model: <public model name>
role: curator
env: <broad environment, for example container-x86_64>
run: <opaque run id>
key: prefix-cache-sliding-attention
target: wiki
order: P940400
---
