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

Recover unsaved resource-form values and save Edit changes automatically with validation and stale-write protection.

Before you start, read the [value lifecycle](form-state.md). Draft retention and the sticky save bar need no resource option.

## Recover a draft

Create and Edit remember unsaved values in their browser-history entry. Back or Forward restores them with **Restored unsaved changes**; reload does not. **Discard** restores Edit's loaded values or Create defaults. A successful save clears the draft, and a mismatched record version prevents restoring an outdated draft. Passwords, uploads and lists containing them are excluded. History encryption protects remembered data and makes it unreadable after logout; the panel's `WithoutHistoryEncryption` leaves plain history data.

## Save from anywhere in a long form

A sticky bar keeps the submit and Cancel controls at the window's bottom. Editing marks **Unsaved changes**, and `Cmd+S` / `Ctrl+S` submits. A running save shows progress and blocks duplicate submission. Opt out with the resource's `WithoutStickyFormActions` to place actions below the form. Wizards instead submit in their last step; independently saved sections have their own control and locked forms have none. A key binding of a Create or Edit header action that claims the save shortcut stops the boot.

::include[../../../go/examples/shop/docs/forms/drafts-and-autosave/admin/categories.go#forms/drafts-and-autosave/1]{meta='title="admin/categories.go"'}

## Ask before leaving unsaved changes

Call the panel's `UnsavedChangesAlerts` to confirm departure. In-app navigation asks "Leave this page? Your changes aren't saved." Closing or reloading uses the browser's own confirmation. Remembering drafts does not require this option.

::include[../../../go/examples/shop/docs/forms/drafts-and-autosave/admin/panel.go#forms/drafts-and-autosave/2]{meta='title="admin/panel.go"'}

## Save while offline

An offline banner announces that saving must wait for a connection. A failed form save keeps the input and offers Retry; reconnecting retries once. The retry still runs version checks. Failed page visits offer a retry toast, while other writes report failure without automatic repetition because another attempt could repeat an operation.

## Autosave the edit page

Call the resource's `Autosave` with a pause, such as `5 * time.Second`, to submit the whole Edit form once the user stops editing for that long. It uses the normal update policy, rules, hooks and version check. Create still needs an explicit submit. Autosave keeps scroll and omits success toasts; the bar reports **Saving…**, **Saved** or **Not saved**. Errors stay on fields, another edit schedules another attempt, and edits made during a save remain pending for the following save. Changed records dispatch one `halogen.RecordUpdated` event; unchanged saves dispatch none. A negative pause stops the boot.

::include[../../../go/examples/shop/docs/forms/drafts-and-autosave/admin/products.go#forms/drafts-and-autosave/3]{meta='title="admin/products.go"'}

## Handle a conflict

A save includes the version loaded with the form, which the resource's `Version` column gives, or else its `updated_at`. A mismatch refuses that write and returns current values for conflict resolution, in the edit page's `conflict` flash. Fields changed on both sides require a user decision. An autosave is never an unconditional overwrite: an editor's save between two of a writer's autosaves makes the next one conflict, as a save by hand would.

## Test an autosave

`halogentest`'s `Resource.Autosave` makes an Edit submission that returns to Edit without a toast. Assert persistence and the response, then use browser coverage for history restoration, sticky controls and reconnect timing.

::include[../../../go/examples/shop/docs/forms/drafts-and-autosave/tests/products_test.go#forms/drafts-and-autosave/4]{meta='title="tests/products_test.go"'}

## See also

- Reference: [Field basics](field-basics.md)
- How-to: [Validate input](validation.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
