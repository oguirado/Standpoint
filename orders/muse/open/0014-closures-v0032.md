---
id: "0014"
created: "2026-12-18T12:55:00Z"
release: v0.0.32
commit: b339e5c848acc95439516515f6ac9dffeff85bc9
priority: P0
scope: "Closure replays for the fixes that shipped in v0.0.32"
issues: ["#28", "#93", "#9"]
expected_output: "One inbox/muse synthesis: per issue, every arm 3/3 with a negative control, and the verdict PASS/FAIL/BLOCKED/N/A"
lv_use: "LV closes the issues whose every arm passes, and archives them in #100"
status: open
---
**Units shipped in v0.0.32:** HV033 (owned tab shortcuts and local documents), HV034 (canvas action proof), HV035 (partial program trees), MU25 (endpoint viewer runtime pin), MU35 and MU33.
- **#28:** back/forward already passed; replay the **`tab_url`** half, which HV033 targets.
- **#93:** the saved-VNC endpoint route with a viewer that needs a runtime library directory (MU25). N/A is fine if your VM has no VNC endpoint you can stand up without KVM; say exactly why.
- **#9:** the Gtk half, only if your AT-SPI lane works after order 0015's diagnosis; otherwise BLOCKED.
