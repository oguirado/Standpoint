---
id: "G0013"
created: "2026-12-18T15:20:00Z"
release: v0.0.33
commit: f904bd05e82e07e4853529e73930b02687e6cca3
priority: P1
scope: "Static: where Standpoint writes the private session D-Bus config and starts at-spi2-registryd, and the safest way to get org.a11y.Bus (#127)"
expected_output: "One report as kind evidence targeting issue:127 (kind issue-evidence): the code path [CITED], option A (standard session servicedirs) vs option B (explicitly start at-spi-bus-launcher on the private bus), the isolation risk of each, and a 10-line test plan"
lv_use: "Cross-check for fix unit MU37, which is being written now"
status: open
---
Read Muse's diagnosis in #127 first.
