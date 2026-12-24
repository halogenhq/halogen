---
title: Drafts & Autosave
description: Keep unsaved changes, warn before leaving a form and save it automatically.
type: how-to
related:
  - resources/editing-records
  - resources/creating-records
  - forms/validation
  - panels/index
---

## Introduction

Your team may leave a form before saving it, by accident or to look something up. Halogen keeps what they typed as a draft in the browser. You may also save the form for them after a pause in typing:

::include[../../rust/examples/shop/docs/forms/src/drafts_and_autosave.rs#forms/drafts-and-autosave/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/drafts-and-autosave/admin/products.go#forms/drafts-and-autosave/3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Forms/Saving/ProductResource.php#forms/drafts-and-autosave/3]{meta='title="app/Admin/ProductResource.php"'}

A draft is never written to your database. An automatic save is, in the same way as a click on **Save**.

## Recovering a draft

You don't need to set up anything for drafts. If someone leaves a create or edit page and returns with the browser's Back button, their changes are still in the form. A message says “Restored unsaved changes” and offers to discard them.

A draft lasts as long as the page stays in the history of that tab. It's lost when the page is reloaded or the tab is closed. If someone else changes the record in the meantime, Halogen drops the draft and shows the saved values. This needs the [version check](../resources/editing-records.md#stale-saves), which is on by default. Without it, the draft comes back over the newer values.

### Values that aren't kept

A draft never holds a password or an uploaded file. If a repeater, a builder or a [related record](sections.md#edit-one-related-record) contains one of these fields, all of it is left out. Your team needs to enter those values again.

The rest is encrypted in the browser's history.:rust[ If you call `without_history_encryption` on the panel, drafts and the pages someone visited stay there unencrypted. See [security](../production/security.md) before you do.]:go[ If you call `WithoutHistoryEncryption` on the panel, drafts and the pages someone visited stay there unencrypted. See [security](../production/security.md) before you do.]

## Warning before leaving a form

If someone opens another page while their form has changes, the panel asks “Discard your changes?”. It also asks when they close a [modal](../actions/modals.md) with a form. When they reload the page or close the tab, the browser asks in its own words.

Drafts already keep what people typed on create and edit pages. If the question gets in the way of your team, turn it off using :rust[`without_unsaved_changes_alerts`]:go[`WithoutUnsavedChangesAlerts`]:php[`withoutUnsavedChangesAlerts`] on the panel:

::include[../../rust/examples/shop/docs/forms/src/drafts_and_autosave.rs#forms/drafts-and-autosave/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/forms/drafts-and-autosave/admin/panel.go#forms/drafts-and-autosave/2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Forms/Saving/AdminPanelProvider.php#forms/drafts-and-autosave/2]{meta='title="app/Providers/AdminPanelProvider.php"'}

A modal and a [page of your own](../panels/custom-pages.md) keep no draft, so their changes are lost without a warning.

## Saving automatically

The :rust[`autosave` argument of the resource in the first example takes the time]:go[`Autosave` method in the first example takes the time]:php[`autosave` method in the first example returns the number of seconds] to wait after the last change. Only the edit page saves by itself. The create page waits for someone to submit it.

An automatic save checks permissions, validates the form and runs your [hooks](../resources/lifecycle-hooks.md), as any other save does. It doesn't show a notification. The [status beside the buttons](#the-status-of-a-save) tells your team whether the changes are saved.

Halogen waits before saving in these cases:

- If a value is wrong, it shows the error and tries again after the next change.
- If a file is still uploading, it waits until the upload is done.
- If a save is already running, it saves the later changes afterwards.
- If two people changed the same field, it waits until someone [chooses which value to keep](../resources/editing-records.md#stale-saves).
- If the connection drops, it tries again once the browser is back online or after the next change.

If two people changed different fields, nobody needs to choose. Halogen keeps both changes and saves again.

If two people edit a text together, the editor keeps its own draft. Typing there doesn't start the timer. [Collaborative editing](rich-editor.md) explains how that text is saved.

Avoid autosave on a form that starts something you can't undo, such as an email to a customer. A half-finished change may be saved.

### Saving with the keyboard

Your team may also press Cmd+S or Ctrl+S to save. The shortcut does nothing while the form is saving or uploading a file. A form that has a [wizard](sections.md#wizard) or that is [locked](conditional-fields.md#locking-the-whole-form) doesn't have it.

## The status of a save

The form shows one status beside its buttons. It shows the first of these that applies:

| Status | When |
|---|---|
| Saving… | A save is running. |
| Not saved | The last save failed. A **Try again** button sends it again. |
| 3 errors | Three fields have a wrong value. A click goes to the next one. |
| Unsaved changes | The form has changes that aren't saved. |
| Saved | The last automatic save succeeded. |

If the connection drops during a save, the status says so. The form keeps its values and saves again by itself once the browser is back online.

If a save finds a wrong value, the form goes to the first one. It opens the [tab](sections.md#tabs), the section or the item that holds the field.

## Keeping the buttons at the end of the form

The buttons stay at the bottom of the window, so they're always within reach. If a form is short, you may leave them below its fields using :rust[`without_sticky_form_actions`]:go[`WithoutStickyFormActions`]:php[`hasStickyFormActions`]:

::include[../../rust/examples/shop/docs/forms/src/drafts_and_autosave.rs#forms/drafts-and-autosave/1]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/drafts-and-autosave/admin/categories.go#forms/drafts-and-autosave/1]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Forms/Saving/CategoryResource.php#forms/drafts-and-autosave/1]{meta='title="app/Admin/CategoryResource.php"'}

## Testing an automatic save

The test kit can send an automatic save for you. This test checks that the description of a product is stored:

::include[../../rust/examples/shop/docs/forms/tests/samples/drafts_and_autosave.rs#forms/drafts-and-autosave/4]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/forms/drafts-and-autosave/tests/products_test.go#forms/drafts-and-autosave/4]{meta='title="tests/products_test.go"'}

::include[../../php/examples/shop/tests/Samples/AutosaveTest.php#forms/drafts-and-autosave/4]{meta='title="tests/Feature/ProductsTest.php"'}

See [testing resources](../testing/resources.md) for the other requests.

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Automatic save | `autosave` on a resource | `Autosave` on a resource | `autosave` on a resource | Save the edit page after a pause. |
| Buttons | `without_sticky_form_actions` on a resource | `WithoutStickyFormActions` on a resource | `hasStickyFormActions` on a resource | Keep the buttons below the fields. |
| Warning | `without_unsaved_changes_alerts` on a panel | `WithoutUnsavedChangesAlerts` on a panel | `withoutUnsavedChangesAlerts` on a panel | Leave a changed form without a question. |
| Encryption | `without_history_encryption` on a panel | `WithoutHistoryEncryption` on a panel | | Keep drafts unencrypted in the history. |
