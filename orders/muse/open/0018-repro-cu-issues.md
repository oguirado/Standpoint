---
id: "0018"
created: "2026-12-18T15:20:00Z"
release: v0.0.33
commit: f904bd05e82e07e4853529e73930b02687e6cca3
priority: P1
scope: "Independent repro of the 18 Dec Computer Use issues found by Muse Ember on the maintainers' container"
issues: ["#106", "#107", "#108", "#109", "#118", "#121", "#122"]
expected_output: "One inbox/muse synthesis: per issue REPRODUCED / NOT REPRODUCED / BLOCKED on v0.0.33, 3/3 with a loopback or local oracle, plus issue-evidence documents where your result adds something new"
lv_use: "Two independent environments agreeing make a defect solid before a fix unit; disagreement points at environment-dependence (as with the Chrome close)"
status: open
---
These issues come from the 18 Dec field reports (live websites and desktop programs on the maintainers' container). Replay the ones your VM can run through the public MCP:
- **#106:** visual double-click and right-click refused;
- **#107:** key chords, Ctrl+A;
- **#108:** the MCP server "wears out" after about 4 browser sessions, then `LAUNCH_FAILED`. Use one MCP process and 30+ opens. #108 also has evidence of leaked display reservations after failed opens;
- **#109:** no static text readback;
- **#118, #121, #122:** read each issue and replay what is browser-side or Tk-side.

Program-lane arms that need AT-SPI are BLOCKED by #127.
