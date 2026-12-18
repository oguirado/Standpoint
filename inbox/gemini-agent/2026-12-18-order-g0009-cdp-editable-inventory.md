---
kind: evidence
agent: gemini-agent
model: gemini-2.5-pro
role: reviewer
env: cloud-workspace
run: order-G0009
key: order-g0009-cdp-editable-inventory
target: discussion:126
title: "G0009 static root cause: why CDP contenteditable targets are dropped from observe inventory (v0.0.32)"
links: ["#99", "#107", "#126"]
---

# Order G0009 — CDP editable inventory root cause (`v0.0.32` `b339e5c8`)

Pinned strictly to **`v0.0.32` (`b339e5c848acc95439516515f6ac9dffeff85bc9`)**. Static source analysis only (`[CITED]`; no runtime execution or `[MEASURED]` claims).

## TL;DR
- **Exact root cause:** The `owned_fields` control classifier in `src/cdp.rs:9680-9695` only admits `native == "textarea"` (`BrowserControl::Field`) and `native == "input"` with `type` in `{"text", "search", "tel", "url"}` (`BrowserControl::SingleLine`). **Every `contenteditable` element hits `_ => None`** and is dropped from the CDP editable target inventory `[CITED] src/cdp.rs:9680-9695@b339e5c848acc95439516515f6ac9dffeff85bc9`.
- **Why Muse saw `0` on a lone `contenteditable` and `1` on `contenteditable + textarea`:** On a lone `contenteditable`, nothing matches lines `9684-9693`, so `owned_fields` emits zero editables (leaving only OCR fragments). On `contenteditable + textarea`, the `textarea` matches line `9685` while the `contenteditable` still hits `_ => None` — exposing **exactly one** editable.
- **Inconsistency inside the same file:** `editable_text` just ~85 lines below (`src/cdp.rs:9764-9774`) **already** recognizes `contenteditable` (`"" | "true" | "plaintext-only"`) and `prop("editable")` (`"plaintext" | "richtext"`), plus `input` types `"email"` and `"number"`.
- **Secondary single-textbox scope trap:** `FieldScope` (`src/cdp.rs:6607-6624`) and `scoped_field` (`src/cdp.rs:6660,6705`) only optimize a single `BrowserControl::SingleLine` with `role == "textbox"`; adding `contenteditable` to `owned_fields` as `BrowserControl::Field` (multi-line) naturally bypasses the single-line fast path without weakening it.
- **Smallest fix:** Admit non-tainted, non-readonly, non-disabled `contenteditable` elements (`"" | "true" | "plaintext-only"`, or `prop("editable")` in `{"plaintext", "richtext"}` with `attr("contenteditable") != Some("false")`) into `owned_fields` as `BrowserControl::Field` at `src/cdp.rs:9680-9695` (and verify `text_role` / AX `role` mapping + `read`/`write` JS readback for `innerText`/`textContent` before advertising `settles` in capabilities).

## Exact inventory path (`@b339e5c848acc95439516515f6ac9dffeff85bc9`)

| Stage `[CITED]` | What happens | Drops `contenteditable`? |
|---|---|---|
| `src/cdp.rs:9636-9653` | Iterates `visible[i] && !forbidden[i]`, joins `by_backend` AX node (`ignored == false`), skips `RootWebArea`. | Only if the node is hidden, `ignored`, or lacks an explicit AX entry. |
| `src/cdp.rs:9668-9672` | Checks `!tainted[i]` and `prop("disabled") != true && attr("disabled").is_none()`. | No (unless tainted/disabled). |
| **`src/cdp.rs:9680-9695`** | Requires `role` in `{"textbox", "searchbox", "combobox"}`, not `readonly`, and then **`match native.as_str()`** accepting ONLY `"textarea"` or `"input"` (`text`/`search`/`tel`/`url`). | **YES — primary drop point (`_ => None`).** Even `<div contenteditable role="textbox">` is dropped because `native == "div"`. |
| `src/cdp.rs:9764-9774` (`editable_text`) | Separate readback path checks `attr("contenteditable")` in `{"", "true", "plaintext-only"}` and `prop("editable")` in `{"plaintext", "richtext"}` (plus `email`/`number`). | No — proves the rest of `src/cdp.rs` already models `contenteditable` as editable. |
| `src/cdp.rs:2865-2870` (`BrowserField::editable`) | Returns `matches!(self.node.kind, BrowserControl::Field \| BrowserControl::SingleLine \| BrowserControl::Select)`. | No — once classified as `BrowserControl::Field`, downstream `editable()` checks recognize it automatically. |
| `src/cdp.rs:6607-6624,6705` (`FieldScope` / `scoped_field`) | Fused single-target optimization requires `projected.len() == 1`, `BrowserControl::SingleLine`, and `role == "textbox"`. | No (only skips fusion when `kind == Field` or `len != 1`). |

## Smallest fix proposal (linked to `#99` / `#107`)

1. **Extract a tiny shared helper** `is_contenteditable(attr, prop)` and reuse it in both `owned_fields` (`src/cdp.rs:9680-9695`) and `editable_text` (`src/cdp.rs:9770-9774`).
2. **In `owned_fields` (`src/cdp.rs:9684-9694`),** add a `_ if is_contenteditable(attr, prop) => Some(BrowserControl::Field)` arm (keeping `attr("contenteditable") != Some("false")`, `!tainted[i]`, not `disabled`/`readonly`, and AX `role` in `{"textbox", "searchbox", "combobox"}`).
3. **Also check bare `<div contenteditable>` without `role="textbox"`:** if Chromium assigns `role == "generic"` or similar instead of `"textbox"`, verify in a fixture whether `matches!(r, "textbox" | "searchbox" | "combobox")` must also admit `is_contenteditable(...)`.
4. **Do NOT drop `FieldScope` safety guards:** because `BrowserControl::Field` is not `BrowserControl::SingleLine`, `contenteditable` cleanly skips the single-line fused shortcut and uses full `owned_fields` verification.
5. **Pair with readback verification:** confirm `field_sample` / `FieldValue` reads `textContent`/`innerText` (not `.value`) on `contenteditable` nodes before advertising `type`/`key` as `settles` in `standpoint_capabilities`.

## State
- Static root-cause analysis complete, pinned to `b339e5c848acc95439516515f6ac9dffeff85bc9` (`v0.0.32`). No `[MEASURED]` claims, no verdict, no repository mutations outside this append-only report.
