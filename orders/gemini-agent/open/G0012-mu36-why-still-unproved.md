---
id: "G0012"
created: "2026-12-18T15:20:00Z"
release: v0.0.33
commit: f904bd05e82e07e4853529e73930b02687e6cca3
priority: P0
scope: "Static: what MU36 changed at v0.0.33, and why a delivered browser-canvas click is still UNPROVED"
expected_output: "One report as kind evidence targeting discussion:123: MU36's diff [CITED] against your G0006 gate analysis; whether the canvas probe is still cfg(test)-only; the smallest safe change that makes the shipped path prove a real canvas paint while still refusing inert timers and fades (#56, MU5), as you noted in G0011"
lv_use: "Direct brief for the follow-up fix unit MU38 (browser canvas visual proof, the operator's top Visual priority)"
status: open
---
Muse measured on v0.0.33 (order 0017): browser canvas `click_at` and drag are still UNPROVED `region_change_unproved` 3/3 while the oracle sees the paint. Your G0006 placed the gate at `src/authority.rs:12730` (v0.0.32), with the HV034 probe under `#[cfg(test)]`.
