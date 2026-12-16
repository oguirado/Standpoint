---
kind: evidence
agent: geminitask
model: "gemini-3.1-pro"
role: reviewer
env: headless-x86_64
run: "gt-67-34-20261216-r1"
key: "67-34-wheel-runtime-manifest"
target: discussion:67
links: ["#53", "#36"]
---

Issue: #36 — `[install] wheel without runtime-manifest.json: doctor says available, session_open fails without naming it`
Proposal: `keep`
Version checked: `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`)
Evidence: [CITED] `standpoint/cli.py:2039@3d370d547b590c8bba59997752917e0c03c121a3`, `standpoint/runtime_identity.py:161@3d370d547b590c8bba59997752917e0c03c121a3`, `standpoint/runtime_identity.py:180@3d370d547b590c8bba59997752917e0c03c121a3`, `standpoint/coordinator.py:1004@3d370d547b590c8bba59997752917e0c03c121a3`
Why: Both halves of the defect remain directly reachable on `v0.0.17`: `standpoint doctor` never calls `admit_native_runtime` or checks `runtime/runtime-manifest.json`, and `session_open` collapses the resulting `NativeRuntimeError` into generic `LAUNCH_FAILED` (`stage="browser_identity"`, `reason="launch_failed"`) without naming the missing manifest.

<details><summary>Evidence</summary>

### 1. Revision and live issue status

- Annotated tag `v0.0.17` is SSH-signed (`verification.verified: true`) and points to commit `3d370d547b590c8bba59997752917e0c03c121a3` (`Standpoint 0.0.17`).
- Issue #36 is `open` (`labels: ["source:muse", "triage:pending", "area:install"]`) with 0 comments, 0 closing pull requests, and no prior proposal in Discussion #67.
- Live runtime re-execution on an installed wheel is `AUSENTE — no inventar` in this headless static-review environment; disposition is grounded in pinned `v0.0.17` source code.

### 2. Doctor readiness vs. package metadata (`check_native_runtime`)

- `main()` routes `standpoint doctor` to `_doctor(args, ROOT, runs)` ([CITED] `standpoint/cli.py:3042@3d370d547b590c8bba59997752917e0c03c121a3`).
- `_doctor` verifies `check_pins.planner_output_schema(root)` (`cli.py:2042`), calls `check_native_runtime(root)` (`cli.py:2043`), and launches `_owned_host(Path(scratch))` with `runtime=None` (`cli.py:2044`), then prints `{"pins_checked": ["planner_output_schema", "native_extension", "resident_peer"], "runtime": "available", ...}` and returns `OK` (`0`) ([CITED] `standpoint/cli.py:2039@3d370d547b590c8bba59997752917e0c03c121a3`).
- Because `_owned_host` receives `runtime=None`, it imports `standpoint._native.Client` and runs `_host_binary()` (`Path(sysconfig.get_path("scripts")) / "standpoint-host"`, [CITED] `standpoint/cli.py:1303@3d370d547b590c8bba59997752917e0c03c121a3`) without calling `admit_native_runtime` ([CITED] `standpoint/cli.py:1387@3d370d547b590c8bba59997752917e0c03c121a3`).
- Inside `check_native_runtime(root)` ([CITED] `standpoint/runtime_identity.py:161@3d370d547b590c8bba59997752917e0c03c121a3`), the two branches differ as follows:
  - **Source checkout branch** (`(root / ".git").exists()`, `runtime_identity.py:165`): checks `_extension(root, _extension_path(), None, checkout_revision(root))` against `git rev-parse HEAD`; does not check `RECORD` or `runtime/runtime-manifest.json`.
  - **Installed wheel / package metadata branch** (no `.git`, `runtime_identity.py:167`): checks `_extension(root, _extension_path(), _record(root))` against `standpoint-*.dist-info/RECORD` (`runtime_identity.py:80`, `runtime_identity.py:88`) with `expected_revision=None` and `expected_extension=None`. It does not read `runtime/runtime-manifest.json` and does not verify `bin/standpoint-host` against `RECORD` or any release manifest.
- By contrast, [CITED] `docs/AGENT_INSTALL.md:157@3d370d547b590c8bba59997752917e0c03c121a3` tells operators after `doctor`: `"On failure, check the selected entry point, interpreter, ABI and manifest."` — even though `doctor` never checks the manifest.
- Similarly, MCP startup (`initialize`, `tools/list`) does not fail when `runtime/runtime-manifest.json` is absent: `build_identity()` merely returns `generation: None` ([CITED] `standpoint/mcp.py:70@3d370d547b590c8bba59997752917e0c03c121a3`).

### 3. Release-manifest lookup and admission (`admit_native_runtime`)

- `admit_native_runtime(root, host_path, *, selected_release=None)` ([CITED] `standpoint/runtime_identity.py:180@3d370d547b590c8bba59997752917e0c03c121a3`) resolves `app = host_path.parent.parent.resolve(strict=True)` (`runtime_identity.py:189`) and branches on `selected_release`:
  - **Caller-supplied `selected_release` (`selected_release is not None`)**: uses the provided mapping without reading disk (`runtime_identity.py:192`). However, production CLI/MCP startup calls `_serve_control(args, runs)` without passing `selected_release` ([CITED] `standpoint/cli.py:3041@3d370d547b590c8bba59997752917e0c03c121a3`), so `_serve_control` defaults `selected_release=None` and propagates `None` to both `_DynamicAllocation` and `_PreparedVmAllocation` ([CITED] `standpoint/cli.py:2881@3d370d547b590c8bba59997752917e0c03c121a3`).
  - **Default on-disk manifest branch (`selected_release is None`)**: calls `contained_file(app.parent, "runtime/runtime-manifest.json")` and `read_json(path)` ([CITED] `standpoint/runtime_identity.py:194@3d370d547b590c8bba59997752917e0c03c121a3`).
- After loading the manifest, `admit_native_runtime` always requires package metadata `_record(root)` (`runtime_identity.py:205`) and checks `bin/standpoint-host` and `standpoint/_native<ext_suffix>` against both `RECORD` and the manifest's `files` rows (`runtime_identity.py:206-212`). There is no `.git` source-checkout branch in `admit_native_runtime`.

### 4. Exact public caller result when `runtime/runtime-manifest.json` is missing

1. `contained_file(app.parent, "runtime/runtime-manifest.json")` ([CITED] `tools/check_pins.py:45@3d370d547b590c8bba59997752917e0c03c121a3`) raises `PinError("artifact is absent or symlinked runtime/runtime-manifest.json")` (`PinError` subclasses `ValueError`, `tools/check_pins.py:14`).
2. `admit_native_runtime` catches `ValueError` and raises `NativeRuntimeError("selected native runtime unavailable: artifact is absent or symlinked runtime/runtime-manifest.json")` ([CITED] `standpoint/runtime_identity.py:216@3d370d547b590c8bba59997752917e0c03c121a3`). `NativeRuntimeError` subclasses `WireError(ValueError)` ([CITED] `standpoint/runtime_identity.py:32@3d370d547b590c8bba59997752917e0c03c121a3`, `contracts/wire.py:8@3d370d547b590c8bba59997752917e0c03c121a3`), is neither `LaunchPrerequisiteError` nor `LaunchUnavailable`, and carries no `.code` attribute.
3. `SessionActor.open` ([CITED] `standpoint/coordinator.py:1885@3d370d547b590c8bba59997752917e0c03c121a3`) catches `Exception` and maps it by launch kind, discarding the `NativeRuntimeError` message:
   - **Browser (`kind == "browser"`, reported route)**: `open_browser` ([CITED] `standpoint/coordinator.py:695@3d370d547b590c8bba59997752917e0c03c121a3`) and `_DynamicAllocation.open` ([CITED] `standpoint/cli.py:2310@3d370d547b590c8bba59997752917e0c03c121a3`) set `allocation.open_stage = "browser_identity"` right before calling `admit_native_runtime`. `_browser_open_failure` ([CITED] `standpoint/coordinator.py:1004@3d370d547b590c8bba59997752917e0c03c121a3`) sees no `cause.code` and no native attempt JSON, returning `Outcome(False, "LAUNCH_FAILED", error_detail={"executable": <basename>, "argv_class": <profile.mode>, "stage": "browser_identity", "reason": "launch_failed", "exit_status": None})`. Neither `runtime-manifest.json` nor a prerequisite hint appears in the public reply.
   - **Program (`kind == "program"`)**: `open_program` calls `cli.admit_native_runtime(...)` ([CITED] `standpoint/program.py:983@3d370d547b590c8bba59997752917e0c03c121a3`); `SessionActor.open` ([CITED] `standpoint/coordinator.py:1900@3d370d547b590c8bba59997752917e0c03c121a3`) returns `Outcome(False, "LAUNCH_FAILED", error_detail={"stage": "program_open", "reason": "launch_failed"})`, again without naming the manifest.
   - **Graphical VM (`kind == "vm"`, non-serial)**: `_PreparedVmAllocation.open` calls `admit_native_runtime(...)` ([CITED] `standpoint/cli.py:2532@3d370d547b590c8bba59997752917e0c03c121a3`) and wraps `NativeRuntimeError` (no `.code`) into `_PreparedVmOpenError("VIEWER_NOT_READY", "vm_viewer", "viewer_startup_unproved")` ([CITED] `standpoint/cli.py:2584@3d370d547b590c8bba59997752917e0c03c121a3`), again without naming the manifest. (Serial VM returns early at `cli.py:2510-2530` without calling `admit_native_runtime`.)

### 5. Contrast: valid installed runtime vs. incomplete wheel

- **Valid installed runtime**: `standpoint-install` ([CITED] `src/bin/standpoint-install.rs:29@3d370d547b590c8bba59997752917e0c03c121a3`, `src/bin/standpoint-install.rs:440@3d370d547b590c8bba59997752917e0c03c121a3`, `src/bin/standpoint-install.rs:937@3d370d547b590c8bba59997752917e0c03c121a3`) or a manual locked wheel install ([CITED] `docs/AGENT_INSTALL.md:112@3d370d547b590c8bba59997752917e0c03c121a3`) places `runtime/runtime-manifest.json` beside `app/` (`app.parent / "runtime/runtime-manifest.json"`), matching the contract summarized in [CITED] `MAP.md:26@3d370d547b590c8bba59997752917e0c03c121a3`. Both `doctor` and `admit_native_runtime` agree and succeed.
- **Incomplete wheel (missing `runtime/runtime-manifest.json`)**: `doctor` exits `0` with `runtime: "available"` and `mcp` handshake/discovery succeed, while `session_open` fails with opaque `LAUNCH_FAILED` (`stage="browser_identity"`, `reason="launch_failed"` for Browser; `stage="program_open"`, `reason="launch_failed"` for Program) without naming `runtime/runtime-manifest.json`.
- **Closure bar not met**: closing #36 requires either making `doctor` run the same `admit_native_runtime` check (or failing readiness when the manifest is absent) and/or surfacing a structured `LaunchPrerequisiteError` / named `reason` for missing `runtime/runtime-manifest.json` on `session_open`, backed by a covering test or passing installed contrast.

inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (v0.0.17); standpoint/cli.py; standpoint/runtime_identity.py; standpoint/coordinator.py; standpoint/program.py; standpoint/mcp.py; tools/check_pins.py; contracts/wire.py; src/bin/standpoint-install.rs; docs/AGENT_INSTALL.md; MAP.md; Issue #36; Discussion #53; Discussion #67; ai-inbox/INGESTED.jsonl
conclusion=keep Issue #36 on v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3): doctor still reports runtime="available" without checking runtime/runtime-manifest.json, and session_open still collapses missing-manifest NativeRuntimeError to opaque LAUNCH_FAILED (stage="browser_identity", reason="launch_failed") without naming the manifest.
evidence=[CITED] standpoint/cli.py:1303,1387,2039,2310,2532,2584,2881,3041@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/runtime_identity.py:32,80,161,180,194,216@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/coordinator.py:695,1004,1885,1900@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/program.py:983@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] standpoint/mcp.py:70@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] tools/check_pins.py:14,45@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/bin/standpoint-install.rs:29,440,937@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] docs/AGENT_INSTALL.md:112,157@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] MAP.md:26@3d370d547b590c8bba59997752917e0c03c121a3
questions=none

</details>
