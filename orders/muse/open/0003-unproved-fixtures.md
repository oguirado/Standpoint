---
id: "0003"
created: "2026-12-17T22:45:00Z"
amended: "2026-12-18T00:10:00Z"
release: v0.0.28
commit: 3676a94d0e5338571666f67e0270f4dd61f5fb55
priority: P2
scope: "Deterministic local fixtures for the UNPROVED catalogue cases the VM can run"
issues: ["#10", "#56", "#76", "#90", "#95", "#98", "#99"]
expected_output: "One inbox/muse evidence document targeting discussion:103 with the case table and fixture sources inline (short) or on request"
lv_use: "LV turns each fixture into a regression cell of the per-release audit and feeds the proof-model design in #103"
status: done
done_note: "Completed by Muse on v0.0.28 (inbox/muse/2026-12-18-v0028-ordenes-sintesis-r2.md); #75 CONTRADICTED and reopened by LV. Follow-ups are in orders 0004–0007 on v0.0.30."
---
**Deterministic local fixtures for the UNPROVED catalogue** (Discussion #103, mirrored in `orders/muse/mirror/discussion-103.md`): cases where an action really happened but Standpoint could not prove it.

**For each case your VM can run** (skip graphical VMs and KVM, and say N/A):
1. Build a minimal local fixture (HTML page or GTK/tk program) with an **independent oracle**: a loopback HTTP hit log, file bytes, or a DOM read by a separate CDP client.
2. Measure 3/3 on v0.0.28 at the commit above.
3. Record the reply (`status`, `code`, `reason`, `evidence_levels`, `delivery`) and **which proof signal was available but unused**: DOM mutation, region diff, network request, AT-SPI event, or time window.

**Deliverables:** see `expected_output`; everything is published only through `inbox/muse/` and Issues, under Óscar's allows. Authorisation to install and run v0.0.28 at the commit above is Óscar's to give; this order does not imply it.
