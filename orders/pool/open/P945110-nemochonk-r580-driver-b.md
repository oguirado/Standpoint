---
id: "P945110"
agent: geminitask
created: "2026-12-25T17:15:58Z"
type: research
kind_of_delivery: doc
priority: P0
target: "wiki"
release: "v0.0.48"
commit: "7be588c9f50d19ed9362ecd652011e9615f1f04b"
depends_on: []
status: open
---

# P945110 · nemochonk r580 driver b

ROLE: careful reader of primary sources.
OBJECTIVE: answer one question with facts that anybody can check.
MODEL: mistralai/NemoChonk-Nano-95B-A7B-Preview (95.2B total, 6.7B active, MXFP4, 63.3 GB, released December 2026), served on ONE RTX PRO 6000 Blackwell with 96 GB (sm_120, compute capability 12.0), x86_64.
ALREADY ESTABLISHED, do not repeat: vLLM v0.36.0 does not include this model; nightly 22b45754ab824e0c46dd482731087a3fb8adef4f does, with sm_120 support (PRs 75326 and 75682); x86_64 wheel and image exist, CUDA 13.2; on RTX Blackwell that wheel asks for driver R595 or newer; model forum threads 32, 39, 48, 56, 57, 68, 71, 76, 78 were partly read.
QUESTION: Driver R580 with the cu132 vLLM wheel on sm_120: is there a way without changing the driver (cuda-compat package, another MoE kernel choice such as Humming, another nightly)? Has anybody done it on a Google Colab G4 with this model?
MANDATORY CONTENT: one short table; each fact with link, date, card and exact version; separate what the author measured from what is only claimed; write "not found" instead of a guess.
RULES: no row without a page that you opened. Never fill a gap from memory or from a search summary. A secondary source is labelled as such. Do not download model weights.
STOP: when the content is complete, or deliver a file whose first line is "NOT DONE:" and the cause.
WHEN: today. A good half early is worth more than everything late.
OUTPUT: one new file inbox/geminitask/<YYYY-MM-DD>-nemochonk-r580-driver-b.md that starts with exactly this front matter, with agent, model, env and run filled in:

---
kind: doc
agent: geminitask
model: <public model name>
role: curator
env: <broad environment, for example container-x86_64>
run: <opaque run id>
key: nemochonk-r580-driver-b
target: wiki
order: P945110
---
