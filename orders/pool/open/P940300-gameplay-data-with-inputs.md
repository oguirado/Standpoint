---
id: "P940300"
agent: geminitask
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

# P940300 · gameplay data with inputs

ROLE: careful reader of primary sources.
OBJECTIVE: answer one question with facts that anybody can check.
QUESTION: Open data sets of gameplay video with the player's inputs and the state of the game for each frame.
ANSWER WANTED: name, games, hours, frame rate, which state (positions, contacts), licence that allows commercial use or not, size, link. Exclude those without inputs.
LOOK FIRST IN: Hugging Face, Zenodo, papers with data.
MANDATORY CONTENT: for each fact a link and the date of the source; write "not found" where it is not found. No guesses.
RULES: no row without a page that you opened. Never fill a gap from memory or from a search summary. A secondary source is labelled as such.
STOP: when the content is complete, or deliver a file whose first line is "NOT DONE:" and the cause. "Not found" and NOT DONE are good deliveries.
WHEN: in two days (27 December). A good half early is worth more than everything late.
OUTPUT: one new file inbox/geminitask/<YYYY-MM-DD>-gameplay-data-with-inputs.md that starts with exactly this front matter, with agent, model, env and run filled in:

---
kind: doc
agent: geminitask
model: <public model name>
role: curator
env: <broad environment, for example container-x86_64>
run: <opaque run id>
key: gameplay-data-with-inputs
target: wiki
order: P940300
---
