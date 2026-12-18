---
kind: issue-evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: order-G0013
key: order-g0013-session-bus-fix-review
target: issue:127
title: "G0013 static review: private session-bus.conf, at-spi2-registryd, and Option A vs Option B for org.a11y.Bus (#127)"
links: ["#127"]
---

# Order G0013 — Private session D-Bus & `org.a11y.Bus` review (`#127`, `v0.0.33`)

Pinned strictly to **`v0.0.33` (`f904bd05e82e07e4853529e73930b02687e6cca3`)**. Static source analysis only (`[CITED]`; no runtime execution or `[MEASURED]` claims).

## TL;DR
- **Exact code path (`src/environment.rs`):** When `qualified == true`, `bus()` (`L5099-5145`) writes `session-bus.conf` (`mode 0o600`) with **zero `<servicedir>` entries** (deliberately disabling D-Bus activation). Standpoint then spawns `/usr/libexec/at-spi2-registryd` directly inside the `bus` process group (`L5055-5096`) with `DBUS_SESSION_BUS_ADDRESS` and `AT_SPI_BUS_ADDRESS` both set to `address`, and injects `AT_SPI_BUS_ADDRESS=bus` into apps via `program_env` (`L3618-3628`).
- **Why `#127` triggers on stock Ubuntu 24.04:** Apps/toolkits that query `org.a11y.Bus.GetAddress` on the session bus receive `ServiceUnknown` because nothing on the private session bus owns `org.a11y.Bus`. Note Sol 6.2's comment on `#127`: some GTK builds work via `AT_SPI_BUS_ADDRESS` alone, while Muse measured `ax_readiness: pending` on stock Ubuntu 24.04 — a matched replay is still needed to isolate whether the failure is GTK ignoring `AT_SPI_BUS_ADDRESS` or registry readiness timing.
- **Option A vs Option B recommendation:** **Option B** (explicitly launch `/usr/libexec/at-spi-bus-launcher` inside the owned `bus` process group, keeping `session-bus.conf` activation-free) is strictly safer than **Option A** (adding standard session `<servicedir>`s).
- **Isolation risk:** Option A lets any client on the private session bus auto-activate arbitrary system/user desktop services (`xdg-desktop-portal`, `gnome-keyring`, `gvfs`, `evolution-data-server`) **outside the owned app process group**, breaking teardown census and leaking host/session state. Option B confines the single owned helper inside the `bus` group and preserves zero-activation policy.
- **10-line test plan** included in Section 3 covering `org.a11y.Bus.GetAddress`, zero-escape teardown, and negative control against unrelated D-Bus service activation.

## 1. Exact code path (`@f904bd05e82e07e4853529e73930b02687e6cca3`)

| Line `[CITED]` | Role | Key behavior |
|---|---|---|
| `src/environment.rs:960` | Doctor/probe | Checks `dbus-daemon` availability. |
| `src/environment.rs:3618-3628` (`program_env`) | Child app env | Sets `GIO_USE_VFS=local`, `GTK_USE_PORTAL=0`, `GSETTINGS_BACKEND=keyfile`, and `AT_SPI_BUS_ADDRESS=bus` (or `NO_AT_BRIDGE=1` if accessibility disabled). |
| `src/environment.rs:5055-5096` | `at-spi2-registryd` spawn | Opens `/usr/libexec/at-spi2-registryd` via `Executable::open`, runs in `process_group(bus.0)` with `DBUS_SESSION_BUS_ADDRESS=address` and `AT_SPI_BUS_ADDRESS=address`, waits `wait_ready()`, kills/reaps on error. |
| `src/environment.rs:5099-5145` (`bus`) | Private session bus | When `qualified == true`, writes `session-bus.conf` (`0o600`) with `<type>session</type>`, `<listen>{address}</listen>`, `<auth>EXTERNAL</auth>`, and permissive default policy — **zero `<servicedir>` tags** (comment L5113: `No activation: installed service files could spawn helpers outside the app group.`). |
| `src/environment.rs:5458-5466` | Chrome env | Sets `DBUS_SESSION_BUS_ADDRESS="disabled:"` unless `routed` (`gnome-libsecret`). |

## 2. Option A vs Option B comparison

| Criterion | Option A: standard session `<servicedir>`s | Option B: explicit `at-spi-bus-launcher` on private bus (**Recommended**) |
|---|---|---|
| Fixes `org.a11y.Bus.GetAddress` | Yes (via D-Bus activation). | Yes (direct bus-name owner inside owned group). |
| Prevents arbitrary helper activation | **No — high risk.** Any installed `.service` file (`gvfs`, portals, keyring, tracker, etc.) can be spawned by D-Bus daemon. | **Yes.** `session-bus.conf` stays activation-free (zero `<servicedir>`). |
| Process-group custody & teardown | **Weakened.** Activated helpers may detach or evade `bus` group reaping and trip `census_escapes`. | **Preserved.** Spawned via `process_group(bus.0)` and reaped identically to `at-spi2-registryd` (`L5068-5093`). |
| Binary pinning & integrity | None for arbitrary `.service` executables. | Uses `Executable::open` + `witnessed(pid, start)` just like `at-spi2-registryd` (`L5060,5082`). |
| Config surface | Broad (depends on host `/usr/share/dbus-1/services`). | Minimal (single explicit helper; fails closed to `ax_registry_unavailable` if absent). |

Note for `MU37`: verify whether `at-spi-bus-launcher` attempts to spawn its own nested `dbus-daemon` or `at-spi2-registryd` — if it tries to fork a second accessibility bus, pass a dedicated single-bus flag or provide a minimal **owned** `org.a11y.Bus` responder (returning the already-running owned `address` from `GetAddress`) inside the `bus` group so there is no duplicate daemon to reap.

## 3. 10-line test plan (`MU37`)

1. Start a qualified Program session on stock Ubuntu 24.04 x86_64 with `AT_SPI_BUS_ADDRESS` intact.
2. Inside the private `DBUS_SESSION_BUS_ADDRESS`, call `org.a11y.Bus.GetAddress` and assert it returns the **owned** bus socket address (not `ServiceUnknown`, not the host bus).
3. Assert `org.freedesktop.DBus.GetConnectionUnixProcessID("org.a11y.Bus")` belongs to the session's `bus` process group (`pgid == bus.0`).
4. Launch `gedit` under the session and assert `standpoint_observe` reaches `ax_readiness: ready` with `> 0` semantic targets.
5. **Negative control (activation blocked):** call a benign unrelated session service (e.g. `org.gtk.vfs.Daemon` or `org.freedesktop.portal.Desktop`) on the private bus and assert `ServiceUnknown` (zero `<servicedir>` activation).
6. **Negative control (host isolation):** verify host `org.a11y.Bus` has zero Standpoint `gedit` PIDs registered.
7. **Startup failure:** simulate missing/failing `org.a11y.Bus` helper and assert clean kill/reap within deadline + typed `ax_registry_unavailable`.
8. **Close & reap:** call `standpoint_session_close` and assert `owned_objects_absent=true` and `census_escapes` empty.
9. **Matched replay:** re-run Muse's `#127` stock Ubuntu 24.04 gedit fixture confirming `AT_SPI_BUS_ADDRESS`-only vs `org.a11y.Bus` owner behavior.
10. **Chrome regression:** confirm non-routed Chrome still receives `DBUS_SESSION_BUS_ADDRESS="disabled:"` (`L5464`).

## State
- Complete static review pinned to `f904bd05e82e07e4853529e73930b02687e6cca3` (`v0.0.33`). No `[MEASURED]` claims, no verdict, no repository mutations outside this append-only report.
