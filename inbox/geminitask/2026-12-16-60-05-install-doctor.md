---
kind: evidence
agent: geminitask
model: "Gemini"
role: reviewer
env: headless-x86_64
run: "gt-60-05-20261216-a7f2"
key: "60-05-install-doctor"
target: discussion:60
links: ["#53"]
---

**TL;DR (new delta on Discussion #60 item A24, pinned `v0.0.17` @ `3d370d547b590c8bba59997752917e0c03c121a3`):**
- `standpoint doctor` advertises `"runtime": "available"` and exits `0` without calling `admit_native_runtime`, skipping `runtime-manifest.json` and `bin/standpoint-host` identity checks that `standpoint_session_open` later enforces [CITED].
- `standpoint mcp` `initialize` checks only manifest file existence, deferring missing/mismatched manifest or host failures until session open and forcing wasted agent setup turns [CITED].
- Necessary artifact/mode/ELF checks should stay (**Class A — keep**), while redundant full-tree re-hashing in `stage()`, `_bootstrap()`, and per-open `admit_native_runtime()` is avoidable friction (**Class C — deduplicate/cache**) [CITED].
- Latency and cost impact: `AUSENTE — no inventar`.

<details><summary>Evidence</summary>

inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (tag v0.0.17); standpoint/cli.py:1374-1455,2039-2057,2312,2532-2538@3d370d547b590c8bba59997752917e0c03c121a3; standpoint/runtime_identity.py:51-58,161-217@3d370d547b590c8bba59997752917e0c03c121a3; standpoint/mcp.py:54-77@3d370d547b590c8bba59997752917e0c03c121a3; install/linux/release.py:74-110,126-132,331-379,803-817,961-1024@3d370d547b590c8bba59997752917e0c03c121a3; src/bin/standpoint-install.rs:380-492,639-661,1174-1384,1801-1830@3d370d547b590c8bba59997752917e0c03c121a3; docs/RUNBOOK.md:87-99@3d370d547b590c8bba59997752917e0c03c121a3; Discussion #53; Discussion #60 (A24)
conclusion=Extend Discussion #60 item A24 with the verified doctor-vs-open admission split and redundant re-verification map at v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3): keep artifact identity gates (Class A), align doctor with admit_native_runtime and redacted prerequisite codes, and deduplicate repeated tree/binary hashing (Class C) after matched measurement.
evidence=Static review of pinned v0.0.17 release assets and source files at 3d370d547b590c8bba59997752917e0c03c121a3; latency and cost AUSENTE — no inventar.
questions=none

### Relation to Existing Discussion #60 Material

Discussion #60 Comment #1 (Sol 6.2 audit) lists **A24** ("Install/runtime parity and input dependencies") as a high-level Class A item recommending one-time verification and an actionable doctor result. This note adds the concrete pinned `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`) mechanism showing **where readiness is advertised before manifest/host admission can succeed** and **which successful-path checks are redundant versus necessary**.

### Highest-Impact New Item: Doctor-to-Open Admission Split

- **What:**
  1. `_doctor` (`[CITED] standpoint/cli.py:2039@3d370d547b590c8bba59997752917e0c03c121a3`) calls `check_native_runtime(root)` (`[CITED] standpoint/cli.py:2043@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/runtime_identity.py:161@3d370d547b590c8bba59997752917e0c03c121a3`), which validates only `standpoint/_native*.so` against `RECORD` (or git `HEAD`). It never reads `runtime/runtime-manifest.json` and never verifies `bin/standpoint-host` against `RECORD` or the release manifest.
  2. `_doctor` then spawns `_owned_host(Path(scratch))` (`[CITED] standpoint/cli.py:2044@3d370d547b590c8bba59997752917e0c03c121a3`) with `runtime=None`, bypassing `runtime.host.check_current()` (`[CITED] standpoint/cli.py:1392@3d370d547b590c8bba59997752917e0c03c121a3`) and `runtime.host.check_running(proc.pid)` (`[CITED] standpoint/cli.py:1442@3d370d547b590c8bba59997752917e0c03c121a3`), and prints `{"runtime": "available", ...}` with exit `0` (`[CITED] standpoint/cli.py:2054@3d370d547b590c8bba59997752917e0c03c121a3`).
  3. `build_identity()` used by MCP `initialize` (`[CITED] standpoint/mcp.py:70@3d370d547b590c8bba59997752917e0c03c121a3`) checks only `(generation / "runtime/runtime-manifest.json").is_file()` (`[CITED] standpoint/mcp.py:75@3d370d547b590c8bba59997752917e0c03c121a3`), not manifest schema, digest, or host parity.
  4. In contrast, both `_DynamicAllocation.open` (`[CITED] standpoint/cli.py:2312@3d370d547b590c8bba59997752917e0c03c121a3`) and `_PreparedVmAllocation.open` (`[CITED] standpoint/cli.py:2532@3d370d547b590c8bba59997752917e0c03c121a3`) enforce `admit_native_runtime(ROOT, _host_binary(), selected_release=...)` (`[CITED] standpoint/runtime_identity.py:180@3d370d547b590c8bba59997752917e0c03c121a3`), requiring `runtime/runtime-manifest.json`, `schema == "standpoint.native-release/v1"`, `platlib`/`soabi`/`ext_suffix` parity, and `RECORD` + manifest digest/size agreement for both `bin/standpoint-host` and `standpoint/_native*.so`.
  5. `_doctor` also omits `Xvfb` and `dbus-daemon` from `capabilities` (`[CITED] standpoint/cli.py:2046@3d370d547b590c8bba59997752917e0c03c121a3`), even though `_PreparedVmAllocation.open` requires both (`[CITED] standpoint/cli.py:2536@3d370d547b590c8bba59997752917e0c03c121a3`), and `_doctor` does not invoke `standpoint-host --discover-dependencies` (only `_doctor_ocr` in bootstrap does, `[CITED] install/linux/release.py:803@3d370d547b590c8bba59997752917e0c03c121a3`).
- **Effect on the AI:** Agents that gate setup on `standpoint doctor` (exit `0`, `"runtime": "available"`) or MCP `initialize` receive a false green signal when `runtime/runtime-manifest.json` or `bin/standpoint-host` cannot be admitted, or when `Xvfb`/`dbus-daemon` are absent. They only discover the refusal on `standpoint_session_open`, triggering redundant setup/re-install loops. Additionally, `admit_native_runtime` wraps raw `OSError` strings (`[CITED] standpoint/runtime_identity.py:216@3d370d547b590c8bba59997752917e0c03c121a3`), which can leak local install paths rather than emitting a clean prerequisite code. Measured turns/latency lost: `AUSENTE — no inventar`.
- **Class:** **Class A** for aligning `_doctor` with `admit_native_runtime` and keeping artifact identity verification (correctness that prevents wasted agent setup retries); **Class C** for redundant re-hashing on already-verified successful paths (see separation below).
- **Proposed change:** **Keep** artifact/manifest/mode/ELF identity checks; update `_doctor` to run `admit_native_runtime` (passing the admitted `runtime` into `_owned_host`) and report missing `Xvfb`/`dbus-daemon` via redacted prerequisite codes (e.g., `missing_runtime_manifest`, `host_manifest_mismatch`, `host_record_mismatch`, `missing_xvfb`, `missing_dbus_daemon`) without echoing local paths. Separately, **cache** the admitted `NativeRuntime` per MCP process and re-verify via `NativeArtifact.check_current()` + `check_running()` (`[CITED] standpoint/runtime_identity.py:51@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/runtime_identity.py:55@3d370d547b590c8bba59997752917e0c03c121a3`) rather than re-hashing binaries on every session open, and collapse duplicate post-stage full-tree walks in `stage()` / `_bootstrap()` (opt-in `--reverify` when needed).
- **Risk if removed:** Removing manifest/host admission (`admit_native_runtime`, `verify_artifacts`, `check_artifact_mode`) would allow ABI drift, tampered or mismatched `standpoint-host` binaries, or unsafe mode bits (`0o6022`) to silently invalidate action proof (`docs/RUNBOOK.md:87-89@3d370d547b590c8bba59997752917e0c03c121a3`). Caching `NativeRuntime` within one MCP process while retaining `check_current()` (device, inode, mode, size, mtime_ns, ctime_ns) and `check_running()` (live process exe stat) preserves in-place tamper detection; risk is limited to filesystem timestamp/inode reuse attacks without changing stat tuple.

### Verified Matching Release vs. Missing/Mismatched Asset Contrast

- **Verified matching release (`v0.0.17` @ `3d370d547b590c8bba59997752917e0c03c121a3`):**
  - Tag `v0.0.17` resolves to commit `3d370d547b590c8bba59997752917e0c03c121a3`.
  - Public release assets verified present for both `aarch64` and `x86_64`, including:
    - `runtime-manifest.json` (`sha256:98151fa4e71d2a72ee48f12d0758ced31804852aaf566189f9e06bba7986fc21`)
    - `runtime-manifest-x86_64.json` (`sha256:22b05ae722cb83745c480ae3d2f430c176977b39bd802792389ed76892aff89b`)
    - `standpoint-install` (`sha256:6e6b96d8a08b49e1c0199cc6a788bbdc8406a6315851a272064bcb1ac7e917f9`)
    - `standpoint-install-x86_64` (`sha256:6b9d396b1d051006c3f0e8e31d84578b2c5b948e32eca88b401d2b2656e40d04`)
    - `standpoint-0.0.17-cp312-cp312-linux_aarch64.whl` (`sha256:86d02e823fbaa1a66a84160f72d46de590add7932a4c77c312ad966e4360952a`)
    - `standpoint-0.0.17-cp312-cp312-linux_x86_64.whl` (`sha256:54be5b8ebc3be1ec0b4b45604bf9ac54dedbaf8bc71e847598ef137b0654dd82`)
    - `SHA256SUMS` (`sha256:efc1aeb328ff58fde93934372e6abc30fc25bf80f4d07536693a16f8ec88c62d`)
    - `SHA256SUMS-x86_64` (`sha256:2e8176e5cf0507ffe41ddcd6745d16eea0ab1415c989fbb4041c65d42b658a2f`)
  - Under this matched set, `manifest()` (`[CITED] install/linux/release.py:74@3d370d547b590c8bba59997752917e0c03c121a3`), `_release_manifest()` (`[CITED] install/linux/release.py:331@3d370d547b590c8bba59997752917e0c03c121a3`), `check_artifact_mode()` (`[CITED] src/bin/standpoint-install.rs:380@3d370d547b590c8bba59997752917e0c03c121a3`), `verify_artifacts()` (`[CITED] src/bin/standpoint-install.rs:440@3d370d547b590c8bba59997752917e0c03c121a3`), and `admit_native_runtime()` (`[CITED] standpoint/runtime_identity.py:180@3d370d547b590c8bba59997752917e0c03c121a3`) agree.
- **Missing or mismatched required asset contrast:**
  - Missing `runtime/runtime-manifest.json` or drifted `bin/standpoint-host` row: `standpoint doctor` still returns `OK` (`"runtime": "available"`) and `mcp initialize` still succeeds; failure surfaces only at `standpoint_session_open` via `NativeRuntimeError`.
  - Prohibited mode bits (`setuid`/`setgid`/`group-write`/`other-write`): refused deterministically at install/release check by `check_artifact_mode` (`[CITED] src/bin/standpoint-install.rs:380@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] install/linux/release.py:361@3d370d547b590c8bba59997752917e0c03c121a3`) with `artifact_mode`.
  - Missing wheel/helper/member or SHA-256 drift during install: refused by `verify_artifacts` (`[CITED] src/bin/standpoint-install.rs:440@3d370d547b590c8bba59997752917e0c03c121a3`) with `missing_product_file` or `artifact_drift`.

### Necessary Identity Checks vs. Redundant Successful-Path Work

- **Necessary artifact identity checks (Keep — Class A):**
  - Pinned manifest and installer SHA-256 verification (`[CITED] install/linux/release.py:331@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] src/bin/standpoint-install.rs:411@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] src/bin/standpoint-install.rs:1801@3d370d547b590c8bba59997752917e0c03c121a3`).
  - Artifact mode-bit gate (`[CITED] src/bin/standpoint-install.rs:380@3d370d547b590c8bba59997752917e0c03c121a3`) and staged native ELF/SHA-256 verification (`[CITED] src/bin/standpoint-install.rs:440@3d370d547b590c8bba59997752917e0c03c121a3`).
  - Initial `admit_native_runtime` (`[CITED] standpoint/runtime_identity.py:180@3d370d547b590c8bba59997752917e0c03c121a3`) and live process exe check (`[CITED] standpoint/runtime_identity.py:55@3d370d547b590c8bba59997752917e0c03c121a3`).
- **Redundant successful-path work (Deduplicate/Cache — Class C):**
  - `stage()` walks and SHA-256-hashes the entire generation tree twice (`[CITED] src/bin/standpoint-install.rs:1336@3d370d547b590c8bba59997752917e0c03c121a3` via `check_inventory` -> `inventory()` at line `1183`, then a second full `inventory()` at `[CITED] src/bin/standpoint-install.rs:1370@3d370d547b590c8bba59997752917e0c03c121a3`) and ELF-checks the helper three times (`[CITED] src/bin/standpoint-install.rs:1817@3d370d547b590c8bba59997752917e0c03c121a3`, `1273`, `462`).
  - `_bootstrap()` runs a third full-tree `verify()` (`reopen_verified`, `[CITED] src/bin/standpoint-install.rs:639@3d370d547b590c8bba59997752917e0c03c121a3`) immediately after a fresh `install` + `doctor` + `_smoke` (`[CITED] install/linux/release.py:988@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] install/linux/release.py:1007@3d370d547b590c8bba59997752917e0c03c121a3`).
  - `_DynamicAllocation.open` and `_PreparedVmAllocation.open` (`[CITED] standpoint/cli.py:2312@3d370d547b590c8bba59997752917e0c03c121a3`, `[CITED] standpoint/cli.py:2532@3d370d547b590c8bba59997752917e0c03c121a3`) call `admit_native_runtime` from scratch on every session open, re-reading `runtime-manifest.json`, re-parsing `RECORD`, and re-hashing `standpoint-host` and `standpoint/_native*.so` instead of reusing a process-cached `NativeRuntime` guarded by `check_current()`.

### Proposed Matched Measurement

- **Scope:** Fresh `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`) native-generation install on Linux `x86_64` and `aarch64` (`n >= 10` paired runs per path), comparing:
  1. Baseline (`3d370d547b590c8bba59997752917e0c03c121a3`) vs. candidate (`_doctor` aligned to `admit_native_runtime`, redacted prerequisite codes, cached `NativeRuntime` with `check_current()`/`check_running()`, and single-pass post-install verification).
  2. Metrics: wall-clock `ms` for `bootstrap`, `doctor`, and 20 sequential `standpoint_session_open`/`close` cycles; and zero-retry diagnosis rate on pre-flight failure.
- **Failure contrast (planted faults):**
  1. Remove or corrupt `runtime/runtime-manifest.json` -> baseline `doctor` exits `0` (`"runtime": "available"`) and `session_open` fails; candidate `doctor` exits non-zero with `missing_runtime_manifest` / `invalid_runtime_manifest` and zero local paths in stderr/JSON.
  2. Mutate 1 byte of `bin/standpoint-host` after admission -> candidate `check_current()` / `check_running()` still refuses session open with `native_host_changed`.
  3. Hide `Xvfb` from `PATH` -> candidate `doctor` reports `missing_xvfb` before `session_open`.

</details>
