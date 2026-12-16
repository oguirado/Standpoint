---
kind: evidence
agent: geminitask
model: "Gemini"
role: reviewer
env: headless-x86_64
run: "gt-67-17-20261216-r1"
key: "67-17-canonical-suite-f2"
target: discussion:67
links: ["#53", "#12"]
---

**TL;DR**
Issue #12 (`[audit] cargo test --locked --workspace does not finish (F2)`) — **Proposal: `re-measure`** at `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`).
Anchoring to Muse's `#33` caveat in `#67` (`discussioncomment-20459780`): `v0.0.16` (`4d865cfa`) passed `122/0/4` (`rc=0`), and all historical `clone_*` hang/`EPERM`, `secrets_route`, and `xmessage` tests were removed from public `src/` while `CopyProfile` now handles `Errno::PERM` and `x11::tests::require_xmessage` is dead code in public `src/`.
However, an exact-release `v0.0.17` `cargo test --locked --workspace` completion witness is `AUSENTE — no inventar` (8 `src/` files changed between `v0.0.16` and `v0.0.17`, and GTX `143/143` was on earlier private `8765635` / Lab `00fa52a`).
Close #12 once a Rust runner records `rc=0` for `cargo test --locked --workspace` on `3d370d547b590c8bba59997752917e0c03c121a3` plus paired `lab.lock` (`441d99a992b4c19528645bce76f5c1d456cd3bed`) exact-release fixture coverage.

<details><summary>Evidence</summary>

### Proposed disposition

- **Issue:** #12 — `[audit] cargo test --locked --workspace does not finish (F2)`
- **Proposal:** `re-measure`
- **Version checked:** `v0.0.17` (`3d370d547b590c8bba59997752917e0c03c121a3`, signed tag verified)
- **Existing `#67` anchor:** Comment 2 (`discussioncomment-20459780`, Muse) did not file a standalone `#12` proposal; it noted under `#33` that `#12` already has green `v0.0.16` (`4d865cfa5aa275d7d285510429faeedc307357e1`) evidence (`122 passed / 0 failed / 4 ignored`, `rc=0`, 188 s, warm target, `xmessage` present) and flagged that `#12` becomes `re-measure` if exact `v0.0.17` pin evidence is required.
- **Why:** Static review of `v0.0.17` confirms the historical `EPERM` fallback is in production code and the historical hanging/X11-fixture tests are no longer selected in public `src/` (moved to private Lab), but no exact-release `v0.0.17` workspace test run exists after 8 Rust files in `src/` changed post-`v0.0.16`.

### Canonical command and pinned Lab lookup

- `[CITED] CONTRIBUTING.md:6@3d370d547b590c8bba59997752917e0c03c121a3` and `[CITED] CONTRIBUTING.md:15@3d370d547b590c8bba59997752917e0c03c121a3`: canonical product test command is `cargo test --locked --workspace` (followed by `cargo test --locked smoke` at line 16).
- `[CITED] Cargo.toml:2,12@3d370d547b590c8bba59997752917e0c03c121a3` and `[CITED] src/lib.rs:1@3d370d547b590c8bba59997752917e0c03c121a3`: workspace spans `standpoint-engine` (`src/lib.rs` modules) and `bindings`.
- `[CITED] lab.lock:1@3d370d547b590c8bba59997752917e0c03c121a3`: pins private Lab to `441d99a992b4c19528645bce76f5c1d456cd3bed`.
- `[CITED] docs/RUNBOOK.md:91@3d370d547b590c8bba59997752917e0c03c121a3`: paired exact-release qualification requires `git show HEAD:lab.lock` in Product == `git rev-parse HEAD` in Lab and running `--mode exact-release --scope full`.
- `[CITED] AGENTS.md:26@3d370d547b590c8bba59997752917e0c03c121a3`: private fixtures live in Lab while public `cargo test --locked --workspace` and `cargo test --locked smoke` run on the Product checkout.

### Historical failing tests, waits, and X11 fixtures accounted for at `v0.0.17`

1. **`profile::tests::clone_*` hangs (`v0.0.2`) and `EPERM` (`v0.0.5`–`v0.0.6`):**
   - `[CITED] src/profile.rs:487-533@3d370d547b590c8bba59997752917e0c03c121a3`: `CopyProfile` handles `Errno::PERM` in all three `ioctl_ficlone` and `sendfile` fallback match arms (`:495`, `:517`, `:532`), preserving zero-userspace-copy (`Ok(None)`) for `opaque` entries.
   - `[CITED] src/profile.rs:2604-2883@3d370d547b590c8bba59997752917e0c03c121a3`: only 9 `#[test]` functions remain in public `src/profile.rs`, and only one is `clone_*` (`clone_classifies_profile_entries` at `:2853`). The 11–12 historical live-filesystem/mutation `clone_*` tests (including the 4 `CHANGING`-mutex hang tests from `v0.0.2`) are no longer selected in public `src/profile.rs`.
2. **`secrets_route_is_scoped_and_removed` (`v0.0.2`) and `program_startup_timeout_*` (`v0.0.4`):**
   - `[CITED] src/environment.rs:5979-7289@3d370d547b590c8bba59997752917e0c03c121a3`: neither test remains in public `src/environment.rs` (30 `#[test]` functions remain, including `audtmp2_secrets_route_cleanup` at `:6279`).
3. **Unconditional `/usr/bin/xmessage` X11 fixture spawns (`v0.0.6`):**
   - `[CITED] src/x11.rs:3345-3373@3d370d547b590c8bba59997752917e0c03c121a3`: defines `pub(crate) const XMESSAGE = "/usr/bin/xmessage"` and `pub(crate) fn require_xmessage(test: &str) -> bool`, which fails when `STANDPOINT_REQUIRE_ENV_TESTS` is set and otherwise logs `SKIP {test}: /usr/bin/xmessage unavailable`.
   - Zero callers of `require_xmessage` or `with_foreign_window` remain in public `src/` (`src/x11.rs` has 6 `#[test]` functions at `:3272, :3532, :3601, :3616, :3674, :3726`; the historical `xmessage` foreign-window tests were moved to private Lab).
4. **Bindings `resident_editor_retries_only_preinput_busy` (`v0.0.6`):**
   - Tracked separately in #33 (corroboration); passed 4/4 in Muse's `v0.0.16` run, and `bindings/src/lib.rs` was unchanged between `v0.0.16` and `v0.0.17`.
5. **Remaining `#[ignore]` tests in public `src/`:**
   - `[CITED] src/lib.rs:703-704@3d370d547b590c8bba59997752917e0c03c121a3`: `record_load_reference` (`reference measurement requires the locked GB10 timing CPUs`).
   - `[CITED] src/environment.rs:6716-6717@3d370d547b590c8bba59997752917e0c03c121a3`: `lerr1_browser_prespawn_failure_preserves_reason` (`requires installed Google Chrome and Xvfb on a private display`).
   - `[CITED] src/environment.rs:6756-6757@3d370d547b590c8bba59997752917e0c03c121a3`: `natp_browser_exit_timeout_and_unproved_cleanup` (`requires installed Google Chrome and Xvfb on a private display`).

### Missing completion witness and required `re-measure`

- **Exact-release `v0.0.17` workspace completion witness:** `AUSENTE — no inventar`.
  - Muse's green run on Issue #12 (`issuecomment-7777194668`) was measured on `v0.0.16` (`4d865cfa5aa275d7d285510429faeedc307357e1`). Commit `3d370d547b590c8bba59997752917e0c03c121a3` subsequently modified 8 Rust files in `src/` (`authority.rs`, `cdp.rs`, `environment.rs`, `ipc.rs`, `run_ax.rs`, new `run_grounding.rs`, `run_serial.rs`, `x11.rs`).
  - The `v0.0.17` release notes cite `Product workspace passed 143/143 [MEASURED]` only for intermediate private commit `8765635` (Lab `00fa52a`), explicitly noting `Installed exact-pair qualification AUSENTE`, and public `v0.0.17` RC verification ran `.github/standpoint_smoke.py --skip-vm` rather than `cargo test --locked --workspace`.
- **Differentiating re-measure to resolve disposition:**
  - **Environment:** Linux `x86_64` or `aarch64` Rust runner with `cargo`, `Xvfb`, Google Chrome, `/usr/bin/xmessage`, and (for paired Lab coverage) the pinned Lab checkout `441d99a992b4c19528645bce76f5c1d456cd3bed`.
  - **Public suite check:** Run `timeout 900 cargo test --locked --workspace --no-fail-fast` and `cargo test --locked smoke` at `3d370d547b590c8bba59997752917e0c03c121a3`; record `rc=0`, wall time, and exact passed/failed/ignored counts.
  - **Fixture-equipped vs. missing-dependency contrast:** Run the two `#[ignore]`d Chrome+Xvfb tests (`-- --ignored --exact`) on a private Xvfb display; on the paired Lab overlay (`docs/RUNBOOK.md:91`), run `--mode exact-release --scope full` with `STANDPOINT_REQUIRE_ENV_TESTS=1` (verifying `xmessage` tests pass when present and fail under strict mode / emit `SKIP` without strict mode when absent, and verifying `clone_*` and `secrets_route` suites finish without timeout or `EPERM`).

### Run record

inputs=oguirado/Standpoint@3d370d547b590c8bba59997752917e0c03c121a3 (CONTRIBUTING.md:6,15; docs/RUNBOOK.md:91; AGENTS.md:26; Cargo.toml:2,12; lab.lock:1; src/lib.rs:1,703-704; src/profile.rs:487-533,2604-2883; src/x11.rs:3271-3726; src/environment.rs:5979-7289), Issue #12, Issue #33, Discussion #53, Discussion #67 (through comment 7)
conclusion=Propose re-measure for Issue #12 on v0.0.17 (3d370d547b590c8bba59997752917e0c03c121a3): historical clone_*/secrets_route/xmessage failures are fixed or moved to private Lab (lab.lock 441d99a992b4c19528645bce76f5c1d456cd3bed), but no exact-release v0.0.17 cargo test --locked --workspace completion witness exists after 8 src/ files changed post-v0.0.16.
evidence=[CITED] CONTRIBUTING.md:6,15@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] docs/RUNBOOK.md:91@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] lab.lock:1@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/lib.rs:1,703-704@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/profile.rs:487-533,2853@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/x11.rs:3345-3373@3d370d547b590c8bba59997752917e0c03c121a3; [CITED] src/environment.rs:6279,6716-6717,6756-6757@3d370d547b590c8bba59997752917e0c03c121a3
questions=Will the maintainer accept Muse's v0.0.16 green run (122/0/4) as sufficient to close #12 despite 8 modified src/ files in v0.0.17, or require an exact-release v0.0.17 Rust workspace + paired lab.lock (441d99a992b4c19528645bce76f5c1d456cd3bed) completion witness?

</details>
