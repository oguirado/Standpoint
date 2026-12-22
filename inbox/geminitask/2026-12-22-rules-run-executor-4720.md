---
kind: doc
agent: geminitask
model: gemini-3-pro
role: auditor
env: container-x86_64
run: gt-p700460-20261222t2006z
key: rules-run-executor-4720
target: wiki
order: P700460
---

# P700460 · Refusal, input-stop, and uncertain/unproved rules in `src/run_executor.rs:4720-5483`

## TL;DR

- Read `src/run_executor.rs` lines 4720 to 5483 at `4b468c5291efde39b51033d6cfc61c14c48cd03c` from `bench/packets/RULES-046.md`.
- Catalogued 60 places that refuse, stop accepting input, panic on a violated invariant, or mark state uncertain/unproved/revoked/expired/quarantined.
- Lines 5010–5483 live inside `#[cfg(test)] pub mod standing`.
- Only one row names a toolkit/transport (`Transport::Atspi` at line 4997).
- Static analysis only; no code was compiled or executed.

## 1. Complete table

| function | reason text or state, literal | line | condition in plain words | moment | what the user would lose without it | names a program, toolkit or window type |
|---|---|---|---|---|---|---|
| `browser_transition` | `"stale_browser_target"` | [CITED] `src/run_executor.rs:4738@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `b.owned_browser` is `None`. | before input | not stated | no |
| `browser_transition` | `"stale_frame"` | [CITED] `src/run_executor.rs:4743@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `browser.publication` is missing or its `frame` differs from `issued.frame_id`. | before input | not stated | no |
| `browser_transition` | `"unsupported_capability"` | [CITED] `src/run_executor.rs:4796@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Input kind not in `browser_actions`, or `select` element without matching form postcondition. | before input | A form step requires an explicit postcondition on the same receiver; plain selects refuse before dispatch (comment lines 4746–4747). | no |
| `browser_transition` | `"unsupported_expectation"` | [CITED] `src/run_executor.rs:4805@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Document expectation without navigating field, or non-document expectation on navigation input without form proof. | before input | not stated | no |
| `browser_transition` | `"unsupported_capability"` | [CITED] `src/run_executor.rs:4817@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Key chord is `[0xffe3, 0x63]` or `[0xffe3, 0x76]`. | before input | not stated | no |
| `browser_transition` | `Fault::runtime` | [CITED] `src/run_executor.rs:4824@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Click center `x` does not fit in `u16`. | before input | not stated | no |
| `browser_transition` | `Fault::runtime` | [CITED] `src/run_executor.rs:4825@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Click center `y` does not fit in `u16`. | before input | not stated | no |
| `browser_transition` | `"unsupported_action"` | [CITED] `src/run_executor.rs:4828@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `BrowserInput` variant is neither `Key` nor `Click`. | before input | not stated | no |
| `browser_transition` | `"stale_browser_target"` | [CITED] `src/run_executor.rs:4865@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-form transition and `at.fields` is `None`. | before input | not stated | no |
| `browser_transition` | `"stale_browser_target"` | [CITED] `src/run_executor.rs:4879@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `readback` is `None` when `navigation` is true. | before input | A link or form readback is its hit-tested activation (comment line 4875). | no |
| `browser_transition` | `"unsupported_expectation"` | [CITED] `src/run_executor.rs:4881@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `readback` is `None` when `navigation` is false. | before input | A link or form readback is its hit-tested activation (comment line 4875). | no |
| `browser_transition` | `b.uncertain` / `self.r.dispatch_count = None` | [CITED] `src/run_executor.rs:4898@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `b.uncertain` is true after `browser_input_checked` returns. | after input | not stated | no |
| `browser_transition` | `"delivery_uncertain"` | [CITED] `src/run_executor.rs:4908@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Ack `frame_id`, `control_epoch` (`epoch[0] + 1`), or `sequence` mismatches request; sets `b.uncertain = true`. | after input | not stated | no |
| `browser_transition` | `"delivery_uncertain"` | [CITED] `src/run_executor.rs:4917@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.window.check()` fails after ack; sets `b.uncertain = true`. | after input | not stated | no |
| `browser_transition` | `effect["reason"].as_str().unwrap_or("unjoined_effect")` | [CITED] `src/run_executor.rs:4921@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Ack `effect["kind"]` equals `"unproved"`. | after input | not stated | no |
| `browser_transition` | `"unjoined_effect"` | [CITED] `src/run_executor.rs:4940@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Form effect does not match expected kind/fields, or `effect["reresolved"]` is `true`. | after input | A handled submit can prove state only via the native trusted submit witness (comment lines 4747–4748). | no |
| `browser_transition` | `"unjoined_effect"` | [CITED] `src/run_executor.rs:4946@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-form transition reached with `readback` equal to `None`. | after input | not stated | no |
| `browser_transition` | `"unjoined_effect"` | [CITED] `src/run_executor.rs:4953@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Navigation effect is not `document_changed` with matching before ID and distinct string after ID. | after input | not stated | no |
| `browser_transition` | `"unjoined_effect"` | [CITED] `src/run_executor.rs:4970@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Non-navigation, non-form effect kind is neither `"field_key"` nor `"modal_closed"`. | after input | not stated | no |
| `ControlProbe::probe` | `"event_order"` | [CITED] `src/run_executor.rs:4997@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `baseline.stamp(Transport::Atspi)` returns `None`. | after input | A successful silent fallback alone proves no event (comment line 4980). | yes (`Transport::Atspi`) |
| `standing::Book::count` | `"consent_storage"` | [CITED] `src/run_executor.rs:5049@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Count of recorded uses for `consent.id` exceeds `consent.limit`. | no input at all | not stated | no |
| `standing::storage` | `"consent_storage"` | [CITED] `src/run_executor.rs:5086@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Helper constructor returning `Fault::refuse("consent_storage")` for mapped storage failures. | no input at all | not stated | no |
| `standing::Issuer::open` | `"consent_storage"` | [CITED] `src/run_executor.rs:5108@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Self::load(&path)` returns an error. | no input at all | not stated | no |
| `standing::Issuer::load` | `"consent_storage"` | [CITED] `src/run_executor.rs:5130@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Book file is not regular, `nlink != 1`, mode not `0o600`, or uid differs from process uid. | no input at all | not stated | no |
| `standing::Issuer::load` | `"consent_storage"` | [CITED] `src/run_executor.rs:5138@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Digest of serialized `book` does not match stored `seal`. | no input at all | A torn in-place update invalidates the entire book (comment line 5053). | no |
| `standing::Issuer::locked` | `"consent_storage"` | [CITED] `src/run_executor.rs:5144@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `Self::load(&self.path)` returns an error. | no input at all | not stated | no |
| `standing::Issuer::locked` | `"consent_storage"` | [CITED] `src/run_executor.rs:5146@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Loaded `book.issuer` differs from `self.id`. | no input at all | not stated | no |
| `standing::Issuer::verify` | `"consent_storage"` | [CITED] `src/run_executor.rs:5151@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `file.metadata()` fails. | no input at all | not stated | no |
| `standing::Issuer::verify` | `"consent_storage"` | [CITED] `src/run_executor.rs:5152@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.path.symlink_metadata()` fails. | no input at all | not stated | no |
| `standing::Issuer::verify` | `"consent_storage"` | [CITED] `src/run_executor.rs:5155@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Open file or path `(dev, ino)` differs from `self.inode`. | no input at all | not stated | no |
| `standing::Issuer::trigger` | `"consent_required"` | [CITED] `src/run_executor.rs:5215@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `call.grant` is `None`. | before input | not stated | no |
| `standing::Issuer::trigger` | `"run_body_changed"` | [CITED] `src/run_executor.rs:5230@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `call.review.expand(invocation)` fails while `prior` journal entry exists. | before input | not stated | no |
| `standing::Issuer::trigger` | `"invalid_request"` | [CITED] `src/run_executor.rs:5237@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Decoded `Request` is not `Request::Execute`. | before input | not stated | no |
| `standing::Issuer::trigger` | `"consent_unresolved"` | [CITED] `src/run_executor.rs:5266@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Existing reservation found, and `job.lookup` fails with `"invalid_context"`. | before input | Never turn a reservation into a retry (comment line 5259). | no |
| `standing::Issuer::trigger` | `"consent_exhausted"` | [CITED] `src/run_executor.rs:5273@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `count` is not less than `grant.consent.limit`. | before input | not stated | no |
| `standing::Issuer::trigger` | `"invalid_context"` | [CITED] `src/run_executor.rs:5274@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `published` snapshot is `None`. | before input | not stated | no |
| `standing::Issuer::trigger` | `"invalid_context"` | [CITED] `src/run_executor.rs:5277@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `original` context differs from `live.frame_id` or `live.observed.context`. | before input | not stated | no |
| `standing::Issuer::trigger` | `"consent_unbound"` | [CITED] `src/run_executor.rs:5299@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `audit.ordinal` is `None` and `gate.usage()?.0` is `None`. | after input | not stated | no |
| `standing::Issuer::trigger` | `"consent_revoked"` | [CITED] `src/run_executor.rs:5303@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `audit.ordinal` is `Some` and `grant.revoked()` is true (recorded as `audit.decision`). | after input | not stated | no |
| `standing::Issuer::trigger` | `"consent_expired"` | [CITED] `src/run_executor.rs:5307@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `audit.ordinal` is `Some`, not revoked, past `grant.consent.expires`, and status not `Completed` (recorded as `audit.decision`). | after input | not stated | no |
| `standing::Issuer::trigger` | `Unproved \| Deviated \| InputUncertain` (`call.review.quarantine()`) | [CITED] `src/run_executor.rs:5317@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Any receipt status is `Unproved`, `Deviated`, or `InputUncertain`; quarantines review. | after input | not stated | no |
| `standing::Grant::wait_fenced` | `assert!(state.revoked)` | [CITED] `src/run_executor.rs:5381@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `state.revoked` is false when `wait_fenced` is called (panics). | no input at all | not stated | no |
| `standing::Gate::check` | `"consent_storage"` | [CITED] `src/run_executor.rs:5416@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Reservation `ordinal` is set, and `self.usage()?.0` differs from `Some(ordinal)`. | during input | not stated | no |
| `standing::Gate::check` | `"consent_storage"` | [CITED] `src/run_executor.rs:5418@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.grant.state.lock()` fails. | during input | not stated | no |
| `standing::Gate::check` | `"consent_revoked"` | [CITED] `src/run_executor.rs:5419@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `state.revoked` is `true`. | during input | not stated | no |
| `standing::Gate::attach` | `"consent_exhausted"` | [CITED] `src/run_executor.rs:5427@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.issuer.used(self.grant)?` is not less than `self.grant.consent.limit`. | before input | not stated | no |
| `standing::Gate::attach` | `"consent_storage"` | [CITED] `src/run_executor.rs:5429@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.grant.state.lock()` fails. | before input | not stated | no |
| `standing::Gate::attach` | `"consent_revoked"` | [CITED] `src/run_executor.rs:5430@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `state.revoked` is `true`. | before input | not stated | no |
| `standing::Gate::attach` | `"consent_busy"` | [CITED] `src/run_executor.rs:5431@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `state.active` is already `Some`. | before input | not stated | no |
| `standing::Gate::usage` | `"consent_storage"` | [CITED] `src/run_executor.rs:5439@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.grant.state.lock()` fails. | no input at all | not stated | no |
| `standing::Gate::usage` | `"consent_storage"` | [CITED] `src/run_executor.rs:5440@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Persisted `count` is less than in-memory `state.spent`. | no input at all | not stated | no |
| `standing::Gate::usage` | `"run_body_changed"` | [CITED] `src/run_executor.rs:5442@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Existing `book.uses` entry for `self.claim` has a different `plan`. | no input at all | not stated | no |
| `standing::Gate::usage` | `"consent_unbound"` | [CITED] `src/run_executor.rs:5443@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Existing `book.uses` entry for `self.claim` has a different `consent` id. | no input at all | not stated | no |
| `standing::Gate::reserve` | `"run_body_changed"` | [CITED] `src/run_executor.rs:5454@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `claim.plan_digest` differs from `self.plan` or recomputed claim digest differs from `self.claim`. | before input | not stated | no |
| `standing::Gate::reserve` | `"consent_storage"` | [CITED] `src/run_executor.rs:5457@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `self.grant.state.lock()` fails. | before input | not stated | no |
| `standing::Gate::reserve` | `"consent_revoked"` | [CITED] `src/run_executor.rs:5458@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `state.revoked` is `true`. | before input | not stated | no |
| `standing::Gate::reserve` | `"consent_unresolved"` | [CITED] `src/run_executor.rs:5461@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `book.uses` already contains `self.claim`. | before input | Never refund, including a sync error or a crash before claim (comment line 5474). | no |
| `standing::Gate::reserve` | `"consent_storage"` | [CITED] `src/run_executor.rs:5463@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Persisted `count` is less than in-memory `state.spent`. | before input | not stated | no |
| `standing::Gate::reserve` | `"consent_exhausted"` | [CITED] `src/run_executor.rs:5464@4b468c5291efde39b51033d6cfc61c14c48cd03c` | Persisted `count` is not less than `consent.limit`. | before input | not stated | no |
| `standing::Gate::reserve` | `"consent_storage"` | [CITED] `src/run_executor.rs:5476@4b468c5291efde39b51033d6cfc61c14c48cd03c` | `book.save(&mut file)` fails. | before input | A torn in-place update invalidates the entire book (comment line 5053). | no |

## 2. Places that check the same thing twice (pairs of lines)

- `(4879, 4946)` — `readback.is_none()` on non-form transitions in `browser_transition` (checked before input at 4876–4883, then unwrapped with `ok_or_else` after input at 4946).
- `(4881, 4946)` — `readback.is_none()` on non-form, non-navigation transitions in `browser_transition` (same pre-input vs post-input pair).
- `(5108, 5144)` — `Self::load(...).map_err(|_| storage())?` (`Issuer::open` and `Issuer::locked`).
- `(5266, 5461)` — presence of `self.claim` in `book.uses` (`Issuer::trigger` via `gate.usage()` at 5262–5266 and `Gate::reserve` at 5461).
- `(5273, 5427)` — `count < grant.consent.limit` with `"consent_exhausted"` (`Issuer::trigger` and `Gate::attach`).
- `(5273, 5464)` — `count < consent.limit` with `"consent_exhausted"` (`Issuer::trigger` and `Gate::reserve`).
- `(5427, 5464)` — `count < consent.limit` with `"consent_exhausted"` (`Gate::attach` and `Gate::reserve`).
- `(5418, 5429)` — `self.grant.state.lock().map_err(|_| storage())?` (`Gate::check` and `Gate::attach`, which calls `check` at 5424).
- `(5418, 5439)` — `self.grant.state.lock().map_err(|_| storage())?` (`Gate::check` and `Gate::usage`).
- `(5418, 5457)` — `self.grant.state.lock().map_err(|_| storage())?` (`Gate::check` and `Gate::reserve`).
- `(5419, 5430)` — `!state.revoked` with `"consent_revoked"` (`Gate::check` and `Gate::attach`, which calls `check` at 5424).
- `(5419, 5458)` — `!state.revoked` with `"consent_revoked"` (`Gate::check` and `Gate::reserve`).
- `(5430, 5458)` — `!state.revoked` with `"consent_revoked"` (`Gate::attach` and `Gate::reserve`).
- `(5440, 5463)` — `count >= state.spent` with `"consent_storage"` (`Gate::usage` and `Gate::reserve`).

## 3. Count and range

- **Row count:** 60
- **First line read:** 4720
- **Last line read:** 5483
