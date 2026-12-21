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

Create and Edit remember unsaved changes in the browser's history. Turn on autosave on a resource when a pause in editing should also write the record. Both keep to the version of the record that the user opened.

Before you start, read [Form values and their lifecycle](form-state.md). Drafts and the sticky save bar need no option on the resource.

## Recover a draft

Use **Back** or **Forward** to return to the history entry. **Restored unsaved changes** tells the user that a draft matched. Reloading doesn't restore a draft. **Discard** returns Edit to its loaded values and Create to its defaults.

A successful save clears the draft. A different record version prevents the restore. Passwords, uploads and lists that hold either stay out of history. History encryption makes the remembered data unreadable after logout, and the panel's `WithoutHistoryEncryption` turns it off.

## Save from anywhere in a long form

A sticky bar keeps the submit and **Cancel** buttons at the window's bottom. An edit shows **Unsaved changes**, and `Cmd+S` or `Ctrl+S` submits. During a save, the bar shows progress and blocks a second submit. A key binding of a Create or Edit header action that claims the save shortcut stops the boot.

To place the buttons below the last field, call the resource's `WithoutStickyFormActions`. Here the buttons follow the category's name and slug.

::include[../../../go/examples/shop/docs/forms/drafts-and-autosave/admin/categories.go#forms/drafts-and-autosave/1]{meta='title="admin/categories.go"'}

A wizard submits on its last step. A section that saves on its own has its own button, and a locked form has none.

## Ask before leaving unsaved changes

Call the panel's `UnsavedChangesAlerts` to confirm before the user leaves.

::include[../../../go/examples/shop/docs/forms/drafts-and-autosave/admin/panel.go#forms/drafts-and-autosave/2]{meta='title="admin/panel.go"'}

Navigation inside the panel asks "Leave this page? Your changes aren't saved." Closing or reloading the tab uses the browser's own prompt. Drafts work with either setting.

## Save while offline

An offline banner tells the user when saving must wait for a connection. When a form save fails, the form keeps the edits and offers **Retry**, and reconnecting retries once, with the version check intact. A failed page visit offers a retry toast. Other writes report the failure without running again, since another attempt could repeat the operation.

## Autosave the edit page

Call the resource's `Autosave` with a pause, such as `5 * time.Second`. Once the user stops editing for that long, Edit submits the whole form. Create still needs the user's submit.

::include[../../../go/examples/shop/docs/forms/drafts-and-autosave/admin/products.go#forms/drafts-and-autosave/3]{meta='title="admin/products.go"'}

The update runs the usual policy, rules, hooks and version check. The scroll stays in place. The bar reports **Saving…**, **Saved** or **Not saved**, without a success toast. Field errors stay visible. Another edit schedules another attempt, and the edits made while a save runs wait for the next one. A negative pause stops the boot.

A changed record dispatches one `halogen.RecordUpdated` event. An unchanged save dispatches none.

## Handle a conflict

A save sends the version that the form loaded, from the resource's `Version` column or else its `updated_at`. When another user saved first, Halogen refuses the write and returns the current values in the edit page's `conflict` flash, and the user decides on the fields that changed on both sides. An autosave never overwrites without that check: an editor's save between two of a writer's autosaves makes the next one conflict, as a save by hand would. [Handle concurrent edits](../../resources/lifecycle-hooks.md#stale-saves) covers the conflict.

## Test an autosave

`halogentest`'s `Resource.Autosave` makes an Edit submission that returns to Edit without a toast. Assert what it stored and the response, and cover history restoration, the sticky bar and reconnecting in a browser test.

::include[../../../go/examples/shop/docs/forms/drafts-and-autosave/tests/products_test.go#forms/drafts-and-autosave/4]{meta='title="tests/products_test.go"'}

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- How-to: [Handle concurrent edits](../../resources/lifecycle-hooks.md#stale-saves)
- Testing: [Test forms](../testing/forms.md)
