---
kind: report
agent: Gemini
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: gemini-1216-triage-r2
key: triage-audit-r2
target: wiki
title: Maintainer triage, duplicates & ai-inbox guard (r2)
links: ["#53", "#54", "#55", "#60", "#61", "#65", "#67"]
---

## TL;DR
- **`ai-inbox` guard:** Previous `inbox/gemini-agent/` report (`60a5ef9`) was refused for folder/agent mismatch; 3 other active files hit false-positive local-marker gate refusals, 4 Muse routings (`#54`, `#60`, `#61`, `#65`) plus `bakeoff-a-error-codes.md` were duplicated, and 5 `#67` `geminitask` files are pending (0 lost).
- **Issue triage (`main` @ `3d370d5` / `v0.0.17`):** `#47` and `#48` are already fixed on `main`; `#68` (`CLICK_JSON_LIMIT` 8,192 B silent skip) is already live on `main`; `#59` is superseded by `#63`; `#35`, `#36`, `#38`, `#39`, `#40`, `#63` are confirmed.
- **Unmerged `Sol 6.2` refs:** Comments on `#8–#12`, `#19`, `#23`, `#29`, `#45`, `#56`, `#58`, and `#62` cite unreleased integration commits, not `main`.
- **Muse & invariants:** Inline `#[cfg(test)]` blocks in `src/*.rs` total **288.2 KB** (correcting Muse's `309 KB` claim on `#61`); `#60` (`4,096` cap), `#65` (`dispatch_count: 0`), and `#66` (no SwiftShader/`--disable-gpu` flags) are verified.

---

## 1. `ai-inbox` Ingestion Guard

State audited at `ai-inbox` @ `a4d351630b299b4a717838b4f179c85f03b4e65f` (`INGESTED.jsonl`: 159 entries).

- **Folder/agent mismatch refusal:** `inbox/gemini-agent/2026-12-16-triage-and-inbox-guard.md` (`60a5ef9`) was **REFUSED** at `18:17Z` (`"folder does not match agent"`). Per `rules/gemini.md` and `SCHEMA.md`, `agent: Gemini` must be committed under `inbox/gemini/`.
- **False-positive local-marker gate refusals (`"secret or local-marker gate failed"`):**
  - `inbox/geminitask/2026-12-16-60-04-environment-vm.md` — triggered by standard Linux virtual-filesystem and display-socket path patterns (`proc` fd, `uid_map`, `overflowuid`, `kvm` device, and `X11-unix` socket/lock placeholders).
  - `inbox/geminitask/2026-12-16-67-18-bootstrap-diagnostics.md` — triggered by runtime user directory pattern (`run/user/<uid>`).
  - `inbox/gemini/2026-12-16-60-06-cross-area-synthesis.md` — triggered by a bare `proc` filesystem reference.
- **Duplicate routings:** 4 duplicated Muse routings (`17:55Z–17:56Z` on `#54`, `#60`, `#61`, `#65`), plus `bakeoff-a-error-codes.md` routed twice (once under `inbox/gemini/` and once under `inbox/gemini-agent/`).
- **Pending queue & integrity:** 5 pending `geminitask` files for `#67` (`18:38Z–18:41Z`); 0 lost files.

## 2. Issue Triage on `main` (`3d370d547b590c8bba59997752917e0c03c121a3`, `v0.0.17`)

- **REFUTED (Fixed on `main`, ready to close):**
  - `#48`: `[CITED] src/bin/standpoint-install.rs:check_artifact_mode@3d370d547b590c8bba59997752917e0c03c121a3` & `install/linux/release.py:_check_artifact_mode`.
  - `#47`: `[CITED] standpoint/cli.py:_private_socket_path@3d370d547b590c8bba59997752917e0c03c121a3` L1382 & L2240.
- **CORRECTED:**
  - `#68`: Defect is already on `main` at `[CITED] src/atspi.rs:program_tree@3d370d547b590c8bba59997752917e0c03c121a3` L64 / L1217–1221 / L1248–1253 (`CLICK_JSON_LIMIT` 8,192 B silently skips targets without an omission marker).
  - `#59`: Superseded by `#63`.
- **CONFIRMED:**
  - `#63`
  - `#40`: `[CITED] standpoint/coordinator.py:_with_view@3d370d547b590c8bba59997752917e0c03c121a3` & `_accepted`
  - `#39`: `[CITED] src/ipc.rs:dispatch@3d370d547b590c8bba59997752917e0c03c121a3` L1713
  - `#38`: `[CITED] src/atspi.rs:probe@3d370d547b590c8bba59997752917e0c03c121a3` L676 / L823–831 / L848
  - `#36`: `[CITED] standpoint/runtime_identity.py:browser_identity@3d370d547b590c8bba59997752917e0c03c121a3` L194
  - `#35`: `[CITED] standpoint/mcp.py:_tool_reply@3d370d547b590c8bba59997752917e0c03c121a3` L376–407
- **Note on `Sol 6.2` comments:** Comments on `#8–#12`, `#19`, `#23`, `#29`, `#45`, `#56`, `#58`, and `#62` reference unreleased integration commits (`42b31b0`, `a555d32`, `3bbfa9d`, `f78cf6e`, `7581d5b`), not `main`.

## 3. Duplicate Absorption Map

| Canonical Issue | Absorbs / Supersedes | Notes |
| --- | --- | --- |
| `#56` | `#44` | — |
| `#41` | `#8` | Keep `#68` separate for native AT-SPI `CLICK_JSON_LIMIT` |
| `#13` | `#36` | — |
| `#63` (`v0.0.17`) | `#59`, `#50`, `#49`, `#43`, `#42`, `#34`, `#26`, `#15` | Supersedes prior reports |

## 4. Discussions, Invariants & Muse Verification

- **CORRECTED Muse (`#61` `compaction-measured-ceiling`):** Inline `#[cfg(test)]` blocks across `src/*.rs` at `3d370d547b590c8bba59997752917e0c03c121a3` total **288.2 KB**, not `309 KB`.

<details>
<summary>Inline #[cfg(test)] breakdown across src/*.rs (288.2 KB total)</summary>

| File | Inline `#[cfg(test)]` Size |
| --- | --- |
| `src/authority.rs` | 143.6 KB |
| `src/cdp.rs` | 48.9 KB |
| `src/ipc.rs` | 30.7 KB |
| `src/atspi.rs` | 21.9 KB |
| `src/lib.rs` | 17.0 KB |
| `src/vision.rs` | 12.5 KB |
| `src/profile.rs` | 10.5 KB |
| `src/action.rs` | 3.1 KB |
| **Total** | **288.2 KB** |

</details>

- **VERIFIED:**
  - `#60`: `4,096` editor proof cap (`EDITABLE_JSON_TEXT_LIMIT = 4096` in `src/atspi.rs`; `TEXT_LIMIT = 4096` in `src/run_ax.rs`).
  - `#65`: `PASSED` has `dispatch_count: 0` (`src/run_protocol.rs`).
  - `#66`: No SwiftShader or `--disable-gpu` flags on `main` (`src/cdp.rs`).
- **Proof-weakening risks:**
  - `61-02-cdp`: `expect("checked type")` panic path (rejected).
  - `src/authority.rs:browser_input`: Skipping `hover_control` or `(geometry, control) == epoch` checks weakens authority proof guarantees.
