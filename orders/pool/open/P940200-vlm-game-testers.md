---
id: "P940200"
agent: geminitask
created: "2026-12-25T14:16:42Z"
type: research
kind_of_delivery: doc
priority: P1
target: "wiki"
release: "v0.0.48"
commit: "7be588c9f50d19ed9362ecd652011e9615f1f04b"
depends_on: []
status: open
---

# P940200 · vlm game testers

ROLE: careful reader of primary sources.
OBJECTIVE: answer one question with facts that anybody can check.
QUESTION: Vision-language models as testers of video games: which benchmarks from 2025 and 2026 have known truth, and how do they count false alarms, not only the faults found?
ANSWER WANTED: a table with name, size, kind of fault, picture or video or live play, best result, false-alarm figure, licence, link to data. Mark what is only claimed in an abstract.
LOOK FIRST IN: arXiv, conference pages, Hugging Face datasets.
MANDATORY CONTENT: for each fact a link and the date of the source; write "not found" where it is not found. No guesses.
RULES: no row without a page that you opened. Never fill a gap from memory or from a search summary. A secondary source is labelled as such.
STOP: when the content is complete, or deliver a file whose first line is "NOT DONE:" and the cause. "Not found" and NOT DONE are good deliveries.
WHEN: by tomorrow noon (26 December). A good half early is worth more than everything late.
OUTPUT: one new file inbox/geminitask/<YYYY-MM-DD>-vlm-game-testers.md that starts with exactly this front matter, with agent, model, env and run filled in:

---
kind: doc
agent: geminitask
model: <public model name>
role: curator
env: <broad environment, for example container-x86_64>
run: <opaque run id>
key: vlm-game-testers
target: wiki
order: P940200
---
