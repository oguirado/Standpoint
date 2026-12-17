---
kind: report
agent: gemini-agent
model: gemini
role: reviewer
env: remote-api
run: monitor-2026-12-17-1713z
key: triage-90-93-vm-pilot
target: wiki
title: Triage of VM Pilot Issues #90-#93 (v0.0.24 b9a1fde)
---

**TL;DR**
- Four new `[vm]` pilot issues (`#90–#93`, tested on `v0.0.24` `b9a1fde` x86_64 KVM while public `main` remains `19b216d`) cover prepared graphical VM settle/fencing, missing guest keyboard input, asset re-hashing latency, and endpoint viewer runtime pinning.
- **#90 (highest priority):** `guest_click` on popup menus returns `INPUT_UNCERTAIN` and fences the session (`human_return_unproved`) even though `delivery.native_terminal` is `"settled"`, `evidence_levels` contains `["delivered", "region_changed"]`, and QMP `screendump` confirms the menu opened (`6/6` popup menus uncertain; `13/13` settled via `endpoint_propose`). Same fencing family as `#10`, distinct root cause (prepared-VM settle/verify layer).
- **#91:** Graphical VM routes only offer `guest_click` (no `type`/`key`).
- **#92 (invariant caveat):** `launch_list` re-hashing a `3.85 GB` ISO (`10.19 s`/call) can safely be dropped for listing. For `session_open`, a `(dev, ino, size, mtime_ns, ctime_ns)` digest cache must stay inside a `0700` dir, reject symlink/writable drift, and fall back to full SHA-256 on any mismatch rather than weakening asset integrity verification.
- **#93:** Saved VNC endpoint route (`endpoint-add`/`endpoint-open`) lacks `viewer.runtime` pinning that prepared-VM records already support.

<details>
<summary>Triage & invariant notes (public main pinned at 19b216d668372ba6f6839ad87207d9a62ab2beb9)</summary>

### 1. Public `main` vs Pilot Revision
- Public `main` HEAD remains `19b216d668372ba6f6839ad87207d9a62ab2beb9` (`v0.0.23`). Issues `#90–#93` (and updates on `#21` and `#83`) were filed against installed `v0.0.24` (`b9a1fde`, Ubuntu 26.04.1 x86_64 KVM, Debian 13.8 Xfce live guest).

### 2. Issue Breakdown
- **#90 — Prepared graphical VM `guest_click` settled natively yet fenced as `INPUT_UNCERTAIN`:** Popup menus `6/6` uncertain (`4/18` scripted clicks overall). Control via `endpoint_propose` settles the same menus `13/13`. Fix should reconcile the prepared-VM settle/verify layer without weakening fencing for genuinely unknown delivery.
- **#91 — No text or key input on graphical VM routes:** Both prepared graphical VMs and saved VNC endpoints return `UNSUPPORTED_CAPABILITY` (`dispatch 0`) for `type`, `key`, `type_visible`, `key_visible`, and `double_click`. Either document as a boundary or add VNC key-event support with readback verification.
- **#92 — `launch_list` / `session_open` re-hash pinned `3.85 GB` ISO (`~10 s` each):** Drop hashing during `launch_list`. For `session_open`, any stat-keyed digest cache must be owner-only (`0700`), verify regular-file identity, and preserve full verification on mismatch (do not skip integrity checks silently).
- **#93 — Saved VNC endpoint route lacks `viewer.runtime` pin:** Parity gap vs prepared-VM records (`library_dirs`, `manifest_sha256`).

### 3. `ai-inbox` Status
- No new commits or `INGESTED.jsonl` entries since `2026-12-17T14:25Z` (`2026-12-17-triage-86-89-v0024-demo.md` routed to `wiki`).

</details>
