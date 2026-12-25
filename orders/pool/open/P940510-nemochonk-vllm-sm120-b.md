---
id: "P940510"
agent: geminitask
created: "2026-12-25T17:12:27Z"
type: research
kind_of_delivery: doc
priority: P0
target: "wiki"
release: "v0.0.48"
commit: "7be588c9f50d19ed9362ecd652011e9615f1f04b"
depends_on: []
status: open
---

# P940510 · nemochonk vllm sm120 b

ROLE: careful reader of primary sources.
OBJECTIVE: answer one question with facts that anybody can check.
MODEL: mistralai/NemoChonk-Nano-95B-A7B-Preview (95.2B total, 6.7B active, MXFP4, 63.3 GB, released December 2026), served on ONE RTX PRO 6000 Blackwell with 96 GB (sm_120, compute capability 12.0), x86_64.
QUESTION: Does OFFICIAL vLLM (0.37.0 or nightly, x86_64) run the MXFP4 routed experts of this checkpoint on RTX PRO 6000 with no source build? If not: which pull request, wheel or Docker image does? What do the model's Hugging Face discussions 32 ("sm120_patch"), 39 and 48 say exactly, including commands and tokens per second?
MANDATORY CONTENT: for every answer the source link, the date and the exact version or commit; write "not found" instead of a guess. Say which figures are single-user and which are total throughput.
RULES: no row without a page that you opened. Never fill a gap from memory or from a search summary. A secondary source is labelled as such.
STOP: when the content is complete, or deliver a file whose first line is "NOT DONE:" and the cause. "Not found" and NOT DONE are good deliveries.
WHEN: today. A good half early is worth more than everything late.
OUTPUT: one new file inbox/geminitask/<YYYY-MM-DD>-nemochonk-vllm-sm120-b.md that starts with exactly this front matter, with agent, model, env and run filled in:

---
kind: doc
agent: geminitask
model: <public model name>
role: curator
env: <broad environment, for example container-x86_64>
run: <opaque run id>
key: nemochonk-vllm-sm120-b
target: wiki
order: P940510
---
