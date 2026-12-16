---
kind: evidence
agent: geminitask
model: "Gemini"
role: reviewer
env: headless-x86_64
run: "gt-67-44-20261216-r1"
key: "67-44-artifact-mode-diagnostic"
target: discussion:67
links: ["#53", "#48"]
---

Issue: #48 — `artifact_mode: expected 0660, observed 0660 — el rechazo no nombra el bit prohibido`
Proposal: `close`
Version checked: `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`); fixing snapshot `v0.0.15` (`80865eed7552de393e5fb2d4ee1224b9a18970d6`)
Why: Both native and Python `artifact_mode` guards now name every prohibited bit (`group-write`, etc.) and the acceptable mode (`0644` for `.whl`, `0755` otherwise), unchanged since `v0.0.15` and confirmed by Muse's passing `0660` vs `0644` installed re-run on `v0.0.16` (#48 comment `7770922392`). Safe non-writable modes are normalized; group-write (`0660`) is never allowed or normalized.

<details><summary>Evidence</summary>

### Proposal summary (Discussion #67 format)

- **Issue:** #48 — `artifact_mode: expected 0660, observed 0660 — el rechazo no nombra el bit prohibido` (state: `open`; no prior #67 item exists)
- **Proposal:** `close`
- **Version checked:** `v0.0.17`, commit `3d370d547b590c8bba59997752917e0c03c121a3` (verified annotated tag `v0.0.17` `a8c44aea4fa442c3d9beea7783bf591c25d3a7d0` resolves to `3d370d547b590c8bba59997752917e0c03c121a3`)
- **Fixing public snapshot:** `v0.0.15`, commit `80865eed7552de393e5fb2d4ee1224b9a18970d6` (modified both `src/bin/standpoint-install.rs` and `install/linux/release.py`; neither file changed in `v0.0.16` or `v0.0.17`)
- **Evidence:**
  - `[CITED]` `src/bin/standpoint-install.rs:380-409@3d370d547b590c8bba59997752917e0c03c121a3` (`check_artifact_mode` computes `prohibited = ((expected | observed) & 0o6022) | (expected & !0o777)`, enumerates `setuid`/`setgid`/`group-write`/`other-write`/`sticky` plus `unsupported pinned bits`, selects `0644` for `.whl` or `0755` otherwise, and emits `artifact_mode` with `{path}: expected {expected:04o}, observed {observed:04o}. Prohibited mode bits are {}. Use mode {acceptable:04o}.`)
  - `[CITED]` `install/linux/release.py:361-372@3d370d547b590c8bba59997752917e0c03c121a3` (`_check_artifact_mode` applies `(expected | observed) & 0o6022` and raises `ValueError` with the identical `Prohibited mode bits are {reasons}. Use mode {acceptable:04o}.` format; `_check_file_row` at `:356` enforces `0 <= pin["mode"] <= 0o777`)
  - `[CITED]` `src/bin/standpoint-install.rs:414@3d370d547b590c8bba59997752917e0c03c121a3` (`verify_installer`) and `[CITED]` `src/bin/standpoint-install.rs:826,836@3d370d547b590c8bba59997752917e0c03c121a3` (`admit_file`, called for helper at `:1816` and wheels at `:1827`)
  - External installed re-run: Muse `v0.0.16` (`4d865cfa5aa275d7d285510429faeedc307357e1`) audit on #48 (`#issuecomment-7770922392`) observed `rc=1` on `0660` with `artifact_mode: numpy-2.2.6-…whl: expected 0660, observed 0660. Prohibited mode bits are group-write. Use mode 0644.` and `rc=0` on `0644` control (both installer files are byte-identical between `v0.0.16` and `v0.0.17`)
  - Local `[MEASURED]` run on `v0.0.17`: `AUSENTE — no inventar` (static review only in headless environment)

### Trace of expected, observed, and forbidden mode checks

1. **Native Rust path (`standpoint-install`)**:
   - `check_artifact_mode(path, expected, observed)` (`[CITED]` `src/bin/standpoint-install.rs:380-409@3d370d547b590c8bba59997752917e0c03c121a3`) tests `((expected | observed) & 0o6022) | (expected & !0o777)`.
   - On any non-zero mask, it formats every triggered bit into `reasons` (`0o4000` `setuid`, `0o2000` `setgid`, `0o0020` `group-write`, `0o0002` `other-write`, `0o1000` `sticky`, and any other pinned bits above `0o777` as `unsupported pinned bits`), sets `acceptable` to `0644` for `.whl` or `0755` otherwise, and returns `mismatch("artifact_mode", ...)` (`[CITED]` `src/bin/standpoint-install.rs:367-371@3d370d547b590c8bba59997752917e0c03c121a3`).
   - `mismatch` builds `Fault::refuse("artifact_mode")` with `rc = 2` (`[CITED]` `src/lib.rs:28-34@3d370d547b590c8bba59997752917e0c03c121a3`). `Display` renders `"{code}: {detail}"` (`[CITED]` `src/lib.rs:50-54@3d370d547b590c8bba59997752917e0c03c121a3`), which `main()` writes to stderr (`[CITED]` `src/bin/standpoint-install.rs:1931-1935@3d370d547b590c8bba59997752917e0c03c121a3`).
   - Call sites: `verify_installer` (`[CITED]` `src/bin/standpoint-install.rs:414@3d370d547b590c8bba59997752917e0c03c121a3`) and `admit_file` (`[CITED]` `src/bin/standpoint-install.rs:826,836@3d370d547b590c8bba59997752917e0c03c121a3`, before and after copying into a sealed `memfd`).
2. **Python bootstrap/release path (`install/linux/release.py`)**:
   - `_check_artifact_mode(name, expected, observed)` (`[CITED]` `install/linux/release.py:361-372@3d370d547b590c8bba59997752917e0c03c121a3`) checks `(expected | observed) & 0o6022` and raises `ValueError` with the exact same `artifact_mode` message, bit names, and `Use mode 0644.` / `0755.` guidance.
   - Call sites: `_check_artifact` (`:377`, invoked by `_x86_release_inputs` `:889`, `_stage_distro_release` `:905,:909`, `_bootstrap` `:978`) and `_download_release` (`:417`).
3. **User-facing representation**:
   - **Published/local `x86_64` route**: `_bootstrap_main()` catches `ValueError` and exits `rc=1` printing `standpoint bootstrap: artifact_mode: <name>: expected <expected>, observed <observed>. Prohibited mode bits are <reasons>. Use mode <acceptable>.` (`[CITED]` `install/linux/release.py:1041-1042@3d370d547b590c8bba59997752917e0c03c121a3`).
   - **Source bootstrap route (Issue #48's path)**: `manifest()` copies raw wheelhouse modes via `_file_row(wheelhouse / path.name)` (`[CITED]` `install/linux/release.py:96@3d370d547b590c8bba59997752917e0c03c121a3`); `_bootstrap()` invokes `standpoint-install install` via `subprocess.check_output` (`[CITED]` `install/linux/release.py:988-990@3d370d547b590c8bba59997752917e0c03c121a3`) with stderr inherited, so the user sees the full native `artifact_mode: <wheel>: expected 0660, observed 0660. Prohibited mode bits are group-write. Use mode 0644.` on stderr (native `rc=2`, wrapped as bootstrap `rc=1`). Both the offending bit and the explanatory remediation field are preserved.

### Allowed normalization vs. forbidden mode rejection

- **No allowed group-write case exists.** Neither the code nor the documentation permits or normalizes group-write (`0o0020`, e.g., `0660`).
- **Documented allowed normalization**: `CHANGELOG.md` (INST2, `[CITED]` `CHANGELOG.md:130@3d370d547b590c8bba59997752917e0c03c121a3`) and `docs/AGENT_INSTALL.md` (`[CITED]` `docs/AGENT_INSTALL.md:70@3d370d547b590c8bba59997752917e0c03c121a3`) specify that **owner-only writable and read-only** byte-identical copies (such as `0600`, `0444`, `0400`, or `0644` when pinned at another safe mode) are accepted and normalized to the pinned mode on staging:
  - In `admit_file()` (`[CITED]` `src/bin/standpoint-install.rs:826-841@3d370d547b590c8bba59997752917e0c03c121a3`), a safe differing mode passes `check_artifact_mode` (`mask == 0`), is normalized on the sealed `memfd` via `fd::fchmod(&copy, Mode::from_bits_truncate(pin.mode))` (`:837`) before `check_row` (`:839`), and is written to the generation with `pin.mode` in `stage_file()` (`[CITED]` `src/bin/standpoint-install.rs:848@3d370d547b590c8bba59997752917e0c03c121a3`).
  - In Python, `_download_release()` (`:417-420`) and `_stage_distro_release()` (`:905-909`) similarly reject unsafe modes first and normalize safe staged copies via `path.chmod(pin["mode"])`.
- **Forbidden contrast (`0660` vs `0644`)**: `0660` sets `0o0020` (`group-write`), so `check_artifact_mode` / `_check_artifact_mode` refuses it immediately without normalization and reports `Prohibited mode bits are group-write. Use mode 0644.`. Changing the wheel to `0644` (or `0600`/`0444`) clears `0o6022` and passes admission.

### Regression assertion and residual check

- **Public Product regression assertion**: `AUSENTE — no inventar`. The pinned public tree at `3d370d547b590c8bba59997752917e0c03c121a3` contains only two `#[test]` items in `src/bin/standpoint-install.rs` (`prefix_creation_mode_is_owner_only` at `:1938-1941` and `release_inventory_distinguishes_current_and_installed_legacy` at `:1943-2006`); installer scenario fixtures reside in the private Lab repository per CTBIN (`[CITED]` `CHANGELOG.md:139@3d370d547b590c8bba59997752917e0c03c121a3`).
- **Non-blocking optional residual**: On source bootstrap, `manifest()` (`[CITED]` `install/linux/release.py:96@3d370d547b590c8bba59997752917e0c03c121a3`) still reads wheelhouse modes after compiling the wheel without pre-validating them. Both the original Issue #48 acceptance criteria and Muse's `v0.0.16` pass comment explicitly classify early wheelhouse validation as optional and non-blocking for closing #48.

### Run record

inputs=v0.0.17@3d370d547b590c8bba59997752917e0c03c121a3, v0.0.15@80865eed7552de393e5fb2d4ee1224b9a18970d6, src/bin/standpoint-install.rs@3d370d547b590c8bba59997752917e0c03c121a3, install/linux/release.py@3d370d547b590c8bba59997752917e0c03c121a3, src/lib.rs@3d370d547b590c8bba59997752917e0c03c121a3, CHANGELOG.md@3d370d547b590c8bba59997752917e0c03c121a3, docs/AGENT_INSTALL.md@3d370d547b590c8bba59997752917e0c03c121a3, Issue #48, Discussion #53, Discussion #67
conclusion=close Issue #48; both native and Python artifact_mode diagnostics name prohibited bits and acceptable mode since v0.0.15 (unchanged in v0.0.17), verified by Muse's passing v0.0.16 0660-vs-0644 installed re-run
evidence=[CITED] src/bin/standpoint-install.rs:380-409,414,826,836-848@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] install/linux/release.py:96,353-378,417-420,889,905-909,988-990,1041-1042@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/lib.rs:28-34,50-54@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] CHANGELOG.md:130,139@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] docs/AGENT_INSTALL.md:70@3d370d547b590c8bba59997752917e0c03c121a3; fixing commit 80865eed7552de393e5fb2d4ee1224b9a18970d6; Issue #48 comment 7770922392
questions=none

</details>
