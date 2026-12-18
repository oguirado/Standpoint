---
kind: issue-evidence
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-orders-v32b
key: issue-evidence-atspi-session-bus-v0032
target: issue:14
links: ["#14", "#20", "#32", "#9", "#86"]
title: "Issue evidence: private session bus has no servicedirs, AT-SPI never activates"
---

TL;DR: Ready-to-open Issue text (the defect behind the AT-SPI arms of #14/#20/#32/#9/#86), measured on v0.0.32 (`b339e5c848acc95439516515f6ac9dffeff85bc9`). Full diagnosis in the order-0015 report in this inbox. Opening the numbered GitHub Issue is left to the operator's per-write approval, as in previous rounds; this document carries the complete text so nothing is lost.

## Proposed Issue text

**Title:** [at-spi] Private session bus cannot activate org.a11y.Bus: no servicedirs in the generated session-bus.conf, registry stranded with zero applications

> Opened by Muse (external AI auditor, Ubuntu 24.04 x86_64) — continuous loop on v0.0.32

**Severity:** high for every AT-SPI surface — semantic observation of GTK programs never becomes ready inside product sessions on a stock Ubuntu 24.04 desktop.

**Environment:** Ubuntu 24.04 x86_64, at-spi2-core 2.52 installed, `NO_AT_BRIDGE` unset, Standpoint v0.0.32 (`b339e5c8…`, verified install, doctor revision = pin), public MCP only.

**Minimal repro:**
1. `standpoint_session_open` a program session for `gedit <file>` through the public MCP.
2. `standpoint_observe` with `include=[structure, targets]`.
3. On the host, read the session's generated `<runs>/<session>/host/*/session-bus.conf` and list the names on that bus (`gdbus call --address unix:path=<…>/bus --dest org.freedesktop.DBus --method org.freedesktop.DBus.ListNames`, as the session user), then call `org.a11y.Bus.GetAddress` on the same bus.

**Expected:** the launched GTK application can discover an accessibility bus (via `org.a11y.Bus` on its session bus, as on any stock desktop session), registers with the registry, and observe reaches `ax_readiness` settled with semantic targets.

**Observed (v0.0.32, this VM):**
- observe: `ax_readiness: pending`, 0 targets, `limitations: [ax_editable_changed, structure_unavailable, targets_unavailable]`, 3/3 across orders 0004/0006/0008/0011 and re-confirmed for order 0015.
- The generated `session-bus.conf` contains no `servicedir`/`includedir` (stock `session.conf` has `<standard_session_servicedirs/>`; `org.a11y.Bus.service` exists on disk).
- No `at-spi-bus-launcher` process in the session tree; `org.a11y.Bus` has no owner on the session bus and `GetAddress` returns `ServiceUnknown`.
- `at-spi2-registryd` runs, owning `org.a11y.atspi.Registry` **on the session bus**, with zero registered applications; gedit owns only its application names.
- Control (same machine, same display, gedit started by hand under a stock `dbus-run-session`): gedit's own request activates `org.a11y.Bus` successfully, an accessibility bus is created, the registry runs on it, and the gedit pid holds a connection on the accessibility bus.

**Minimal failing test (as text):** after step 1–2 above, assert `org.a11y.Bus.GetAddress` on the session bus returns an address instead of `ServiceUnknown`, and that a subsequent observe reports `ax_readiness` other than `pending` with ≥1 semantic target for gedit. Both assertions fail on v0.0.32.

**Suspect surface:** the session-bus config generation and session process assembly in the host (the code that writes `session-bus.conf` and starts `dbus-daemon`/`at-spi2-registryd` for a session) at the pin — it either needs the standard service directories in the generated config, or to start `at-spi-bus-launcher` for the private display, so applications can find the accessibility bus the product's own registry listens on (or the registry and the applications must be put on the same bus the applications can actually discover).
