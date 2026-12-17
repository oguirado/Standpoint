---
id: "0002"
priority: P1
kind: contract
release: latest
issues: []
deliverables: ["Issues (one per root cause)", "inbox/muse synthesis targeting discussion:55"]
deadline: "2026-12-18T12:00:00Z"
status: open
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

**Deliverables:**
- **Defects:** one Issue per root cause, each with a repro of at most 40 lines and `[MEASURED]` results.
- **Synthesis:** one report to `discussion:55`, a table of surface | probe | expected | observed | issue.
