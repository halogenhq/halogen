---
title: Keep drafts and autosave
description: Recover unsaved resource-form values and save Edit changes automatically with validation and stale-write protection.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: Unsaved changes alerts
---

Create and Edit remember unsaved changes in browser history. Enable autosave on a resource when an editing pause should also write the record. Both features respect the version the user opened.

## Recover a draft

Use **Back** or **Forward** to return to the history entry. **Restored unsaved changes** tells the user a draft matched. Reloading doesn't restore a draft. **Discard** returns Edit to the loaded values and Create to its defaults.

A successful save clears the draft. A different record version prevents restoration. Passwords, uploads and lists containing either stay out of history. Keep history encryption on so logout makes remembered data unreadable. Collaborative editors keep a separate shared draft on the server.

## Save from anywhere in a long form

The sticky bar keeps submit and **Cancel** in reach. An edit shows **Unsaved changes**. Press `Cmd+S` or `Ctrl+S` to submit. During a save the bar shows progress and blocks duplicate submissions. Create and Edit header actions can't reuse that shortcut.

To place the buttons below the last field, set `without_sticky_form_actions` on the resource. Here the buttons follow the category name and slug.

::include[../../../rust/examples/shop/docs/forms/src/drafts_and_autosave.rs#forms/drafts-and-autosave/1]{meta='title="src/admin/resources/categories.rs"'}

Wizards submit on the last step. Independently saved sections have their own button. Locked forms offer no save control.

## Ask before leaving unsaved changes

Add `Panel::unsaved_changes_alerts` to your panel declaration. The example returns a `Panel<User>` with `AdminPolicy::view_panel` as its access check.

::include[../../../rust/examples/shop/docs/forms/src/drafts_and_autosave.rs#forms/drafts-and-autosave/2]{meta='title="src/admin/mod.rs"'}

In-app navigation asks “Leave this page? Your changes aren’t saved.” Closing or reloading uses the browser's prompt. Draft recovery works with either setting.

## Save while offline

An offline banner tells the user when saving must wait. If a form save fails, the form keeps the edits and offers **Retry**. Reconnecting retries once with the version check intact. A failed visit offers a retry toast. Other writes report failure without repeating the operation.

## Autosave the edit page

Import `std::time::Duration` and set `autosave` on `ProductResource`. Five seconds after editing stops, Edit submits the whole form, including the product name and rich description. Create still needs an explicit submit.

::include[../../../rust/examples/shop/docs/forms/src/drafts_and_autosave.rs#forms/drafts-and-autosave/3]{meta='title="src/admin/resources/products.rs"'}

The update runs the usual policy, rules, hooks and version check. Scroll stays in place. The bar reports **Saving…**, **Saved** or **Not saved** without a success toast. Field errors stay visible. Editing schedules another attempt, including edits made while the request runs.

A changed record dispatches one `RecordUpdated` event. An unchanged save dispatches none.

## Handle a conflict

If another user saves first, the submitted version can differ from the stored version. Halogen refuses the write and returns the current values. The user chooses how to resolve fields changed on both sides. See [Handle concurrent edits](../../resources/lifecycle-hooks.md#stale-saves).

## Test an autosave

The test imports `ProductResource` from `app::admin::resources`. It creates an admin and a product, submits the name and description by slug, then checks the Edit redirect. Reloading by ID verifies the stored HTML.

::include[../../../rust/examples/shop/docs/forms/tests/samples/drafts_and_autosave.rs#forms/drafts-and-autosave/4]{meta='title="tests/products.rs"'}

The `autosave` helper sends the request directly. Use a browser test for the delay, draft restoration and retry on reconnect.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
