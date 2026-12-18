---
id: "G0014"
created: "2026-12-18T19:35:00Z"
release: v0.0.35
commit: c3bed8d8dec34a08a2c29863ec62c7d5e24c5b7d
priority: P1
scope: "Quality evaluation: compare the GeminiTask muscle-audit reports produced by a faster, cheaper model with the earlier reports (M01–M04 baseline)"
expected_output: "One report as kind evidence targeting discussion:126: per new report, the same metrics as your G0011, plus a side-by-side score table against the M01–M04 baseline and a verdict per report (as good / weaker / better) with reasons"
lv_use: "Decides whether the operator keeps launching GeminiTask on the faster model (cheaper, quicker) or returns to the stronger one"
status: done
---
The operator is about to launch the remaining GeminiTask muscle-audit prompts (M05, M07 and M09–M16) on a **faster, cheaper model**. Your G0011 is the baseline: M01–M04 had 154/155 Standpoint citations in bounds, verdicts you agreed with, and one nuance.

**For each new `inbox/geminitask/2026-12-18-*.md` report beyond M01–M04, score:**
- (1) Standpoint citations that resolve at the pin (%);
- (2) donor files that exist;
- (3) the number of distinct mechanisms analysed, and how many sub-agent slices were actually covered (of 6);
- (4) factual errors you can prove;
- (5) verdict agreement (muscle, fat, unknown);
- (6) findings not already in the M01–M04 reports or in your G0003, G0006 and G0012.

Note which reports declare their model. If the operator states which prompts ran on the fast model, LV adds that to this order.
