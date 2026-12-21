---
title: Drafts and autosave
description: Recover edits from browser history, warn before leaving and save an Edit form after a pause.
type: how-to
related:
  - forms/expressions
  - forms/field-basics
  - resources/lifecycle-hooks
---

Use a draft to recover work when a user goes back in the same tab. Enable autosave when a pause should write changes to the record.

## Recover a draft

Create and Edit remember unsaved values in the page's history entry. Return with **Back** to restore them. Reloading the page doesn't restore a draft. Edit drops the draft if the record version has changed. **Discard draft** returns to the record's values.

The panel encrypts history by default. The panel option :rust[`without_history_encryption`]:go[`WithoutHistoryEncryption`] turns that protection off.

Passwords and uploads stay out of history. A repeater, builder or related record containing one of those fields is also left out. Re-enter those values before submitting.

## Keep actions in reach

The action bar stays visible on a long form. Use :rust[`without_sticky_form_actions`]:go[`WithoutStickyFormActions`] to leave it at the bottom.

::include[../../rust/examples/shop/docs/forms/src/drafts_and_autosave.rs#forms/drafts-and-autosave/1]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/drafts-and-autosave/admin/categories.go#forms/drafts-and-autosave/1]{meta='title="admin/categories.go"'}

Enable :rust[`unsaved_changes_alerts`]:go[`UnsavedChangesAlerts`] on the panel to ask before leaving a changed form. This setting is independent of draft recovery.

::include[../../rust/examples/shop/docs/forms/src/drafts_and_autosave.rs#forms/drafts-and-autosave/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/forms/drafts-and-autosave/admin/panel.go#forms/drafts-and-autosave/2]{meta='title="admin/panel.go"'}

## Autosave the Edit page

Set the resource's :rust[`autosave`]:go[`Autosave`] delay. After the user stops editing for that interval, Edit submits the form. Create still waits for submission.

::include[../../rust/examples/shop/docs/forms/src/drafts_and_autosave.rs#forms/drafts-and-autosave/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/drafts-and-autosave/admin/products.go#forms/drafts-and-autosave/3]{meta='title="admin/products.go"'}

Autosave runs the update policy, validation, hooks and version check. Correct any field errors to trigger another attempt. Changes made during a save wait for the next one. A collaborative editor keeps its own draft, so typing there alone doesn't start the timer.

## Handle a conflict

When someone else saves first, the form merges changes to different fields. If both users changed the same field, choose which value to keep. Review the other changes before saving again. See [stale saves](../resources/lifecycle-hooks.md).

<details>
<summary>Verify that an autosave persisted a product description</summary>

::include[../../rust/examples/shop/docs/forms/tests/samples/drafts_and_autosave.rs#forms/drafts-and-autosave/4]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/forms/drafts-and-autosave/tests/products_test.go#forms/drafts-and-autosave/4]{meta='title="tests/products_test.go"'}

</details>
