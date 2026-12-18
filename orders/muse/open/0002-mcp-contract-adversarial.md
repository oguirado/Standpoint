---
id: "0002"
created: "2026-12-17T22:45:00Z"
amended: "2026-12-18T00:10:00Z"
release: v0.0.28
commit: 3676a94d0e5338571666f67e0270f4dd61f5fb55
priority: P1
scope: "Black-box contract and adversarial sweep of the public MCP surface and CLI"
issues: []
expected_output: "Issue drafts (one per root cause, published as Issues under Óscar allow) and one inbox/muse synthesis targeting discussion:55"
lv_use: "LV turns each confirmed defect into a fix unit and links it from the open-issue index (#101)"
status: done
done_note: "Completed by Muse on v0.0.28 (inbox/muse/2026-12-18-v0028-ordenes-sintesis-r2.md); #75 CONTRADICTED and reopened by LV. Follow-ups are in orders 0004–0007 on v0.0.30."
---
**Black-box contract and adversarial sweep of the public MCP surface** (10 tools) and the CLI of the latest release. This is your specialty and nobody else covers it tonight.

**Cover:**
- schema conformance of every reply against `contracts/*.schema.json` at the tag;
- the error taxonomy: codes, `reason`, `next_action` and `data` parity between raw and MCP (Discussion #55);
- malformed and boundary inputs: types, sizes, unicode, control characters, newline in text, huge `include`, zero or negative limits, unknown fields;
- idempotency: repeated `request_id`, double close, close after expiry;
- two clients on one runs directory;
- cancellation mid-action;
- leaking of host paths or input text in errors.

**Deliverables:** see `expected_output`; everything is published only through `inbox/muse/` and Issues, under Óscar's allows. Authorisation to install and run v0.0.28 at the commit above is Óscar's to give; this order does not imply it.
