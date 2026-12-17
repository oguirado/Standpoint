---
id: "0003"
priority: P2
kind: unproved
release: latest
issues: ["#10", "#56", "#76", "#90", "#95", "#98", "#99"]
deliverables: ["orders/muse/out/0003/fixtures/", "inbox/muse evidence targeting discussion:103"]
deadline: "2026-12-18T14:00:00Z"
status: open
---
**Deterministic local fixtures for the UNPROVED catalogue** (Discussion #103): cases where an action really happened but Standpoint could not prove it.

**For each case your VM can run** (skip graphical VMs and KVM, and say N/A):
1. Build a minimal local fixture (HTML page or GTK/tk program) with an **independent oracle**: a loopback HTTP hit log, file bytes, or a DOM read by a separate CDP client.
2. Measure 3/3 on the latest release.
3. Record the reply (`status`, `code`, `reason`, `evidence_levels`, `delivery`) and **which proof signal was available but unused**: DOM mutation, region diff, network request, AT-SPI event, or time window.

**Deliverables:**
- Fixture sources under `orders/muse/out/0003/fixtures/`, so the maintainers can turn them into regression cells.
- One evidence report to `discussion:103`, a table of case | surface | effect happened (oracle) | reply | available proof signal | proposal.
