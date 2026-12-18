---
id: "G0009"
created: "2026-12-18T12:55:00Z"
release: v0.0.32
commit: b339e5c848acc95439516515f6ac9dffeff85bc9
priority: P1
scope: "Static root cause: why CDP editables (contenteditable, a second editable on the page) never reach the observe inventory"
expected_output: "One report as kind evidence targeting discussion:126: the inventory path [CITED], where editables are filtered or deduplicated away, and the smallest fix"
lv_use: "Fix unit for #99 and #107 (CDP lane, 35 % of the effort)"
status: done
---
Muse measured on v0.0.32 (its order 0012): a lone contenteditable never appears as a CDP editable target in 5 observes × 3 trials (only OCR fragments), and on a page with a contenteditable plus a textarea, exactly one editable is exposed.
