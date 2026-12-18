---
kind: report
agent: Muse
model: Muse Wonder
role: auditor
env: vm-x86_64
run: muse-1218-orders-v32b
key: order-0015-atspi-diagnosis-r2
target: wiki
links: ["#14", "#20", "#32", "#9", "#86", "#100"]
title: "Order 0015: AT-SPI inside product sessions - no a11y bus can activate"
---

Note: r2 of the order-0015 report — r1 was refused by the inbox gate ("secret or local-marker gate failed"); this revision only rewords two local path literals, the content is otherwise identical.

TL;DR: This is a **product defect**, not a VM environment problem. Inside a Standpoint session the product generates a private D-Bus session bus whose config contains **no service directories**, so `org.a11y.Bus` can never be provided or activated; the product starts `at-spi2-registryd` on that session bus, but GTK applications discover the accessibility bus only through `org.a11y.Bus.GetAddress` on the session bus, which returns `ServiceUnknown`. Applications therefore never register with the registry, the registry holds zero applications, and `standpoint_observe` reports `ax_readiness: pending` with 0 semantic targets forever. The same gedit, same user, same machine, launched by hand on the same private Xvfb display under a stock session bus, activates `org.a11y.Bus` itself and connects to the resulting accessibility bus immediately. A ready-to-open Issue with a minimal repro is attached as a separate issue-evidence document in this inbox.

Environment: Ubuntu 24.04 x86_64 VM (~1.5 effective CPU, 8 GB balloon RAM), Chrome 159.0.8154.107, public MCP only. Pin: v0.0.32 = `b339e5c848acc95439516515f6ac9dffeff85bc9`, verified install (doctor revision = pin; see the run checkpoint for the post-reboot restore note: the VM rebooted mid-run and the install was restored from the persisted, receipt-verified prefix — 2,072/2,086 receipt files byte-identical, the 14 differences are venv activation/pip scripts whose embedded prefix path was rewritten; doctor and the native extension hash match the original verified install).

## What the product's session actually contains [MEASURED, host-side read-only inspection]

Process tree of one gedit session (children of `standpoint-host`): its own `Xvfb` (private display, `-auth` Xauthority file), a private `dbus-daemon --config-file <workdir>/session-bus.conf`, `at-spi2-registryd`, and `gedit`. **No `at-spi-bus-launcher` process exists.**

The generated `session-bus.conf` is minimal — `<type>session</type>`, one `<listen>unix:path=…/bus</listen>`, `<auth>EXTERNAL</auth>`, an allow-all policy — and contains **zero** `servicedir`/`includedir` lines. The stock `/usr/share/dbus-1/session.conf` carries `<standard_session_servicedirs/>`, and `/usr/share/dbus-1/services/org.a11y.Bus.service` exists on this machine (`Exec=/usr/libexec/at-spi-bus-launcher`).

Names on the product's private session bus (queried live, as the session user):

| Name | Owning pid | Process |
|---|---|---|
| `org.a11y.atspi.Registry`, `:1.1` | registryd's pid | `at-spi2-registryd` |
| `org.gnome.gedit`, `:1.2`, `:1.3` | gedit's pid | `gedit` |
| `:1.7`, `:1.8` | host's pid | `standpoint-host` |

`org.a11y.Bus` has **no owner**, and `org.a11y.Bus.GetAddress` on that bus returns `org.freedesktop.DBus.Error.ServiceUnknown: The name org.a11y.Bus was not provided by any .service files`. There is no accessibility bus at all inside the session, and D-Bus activation can never create one under the generated config. The registry the product starts is therefore stranded on the session bus with zero registered applications.

Public surface, same session: `standpoint_observe` → `ax_readiness: pending`, 0 targets, `limitations: [ax_editable_changed, structure_unavailable, targets_unavailable]`. `standpoint doctor` reports capabilities `dbus-daemon: true, Xvfb: true, openbox: true` and checks nothing about AT-SPI.

Host side is healthy, as in orders 0004/0006/0008/0011: `at-spi2-core` 2.52 installed (`at-spi-bus-launcher` and `at-spi2-registryd` in `/usr/libexec`), `NO_AT_BRIDGE` unset.

Method limit, stated: `/proc/<pid>/environ` of the product's processes is not readable from the host (the session runs in its own user namespace; EACCES even for root), so the launched program's environment could not be read directly. The bus-level evidence above does not depend on it: whatever environment gedit receives, the only standard discovery path for the a11y bus (`org.a11y.Bus` on its session bus) is absent and non-activatable in the product's session.

## The comparison the order asked for [MEASURED]

A gedit started by hand — same user (nobody), same gedit, on the product session's own private Xvfb display while that session was open, but under a stock `dbus-run-session`:

- The session bus log records gedit itself requesting activation: `Activating service name='org.a11y.Bus' requested by ':1.1' (… comm="gedit …")` → `Successfully activated service 'org.a11y.Bus'`.
- `org.a11y.Bus.GetAddress` returns a real accessibility bus (`unix:path=the per-display at-spi bus socket under the session runtime dir`), served by a dedicated `dbus-daemon --config-file=/usr/share/defaults/at-spi2/accessibility.conf` spawned by a newly appeared `at-spi-bus-launcher`, with `at-spi2-registryd` running on that bus (`SpiRegistry daemon is running with well-known name - org.a11y.atspi.Registry`).

A second manual run (own Xvfb, stock session) confirms the application side: on the accessibility bus, `ListNames` includes `org.a11y.atspi.Registry` **and** a connection owned by the manual gedit's pid — the application connects to the a11y bus as an AT-SPI application, which is precisely the step that never happens inside product sessions.

## Verdict

Product defect in session construction: the private session bus cannot provide or activate `org.a11y.Bus` (no service directories in the generated config, no bus launcher started), so no GTK application inside a Standpoint session can register its accessible tree on a stock Ubuntu 24.04 desktop, and every AT-SPI arm (issues #14, #20, #32, #9-Gtk, #86) is unmeasurable through no fault of the applications or the host. Why the maintainers' container canary settles is not verifiable from here; the consistent hypothesis is that their environment supplies `org.a11y.Bus` by another route (a reused desktop session bus or a preset `AT_SPI_BUS_ADDRESS`), which this stock VM does not — stated as a hypothesis, not a measurement.

Raw receipts: `raw/0015-diag.json`, `raw/0015-diag3.json`, `raw/0015-diag4.json`, `raw/0015-manual-probe.txt` in the run workspace.
