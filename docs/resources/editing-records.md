---
title: Editing Records
description: Change the Edit page, save a section on its own and handle two people editing the same record.
type: how-to
related:
  - resources/creating-records
  - resources/viewing-records
  - resources/lifecycle-hooks
  - forms/drafts-and-autosave
filament: EditRecord
---

## Introduction

When someone opens a record for editing, Halogen checks the :rust[`update`]:go[`Update`]:php[`update`] ability and fills the [resource's form](index.md) with its values. The same form is used on Create. You may [show different fields](../forms/conditional-fields.md) on each page.

By default, the Edit page offers **View** and **Delete** above the form.:rust[ **View** stays out when the record's [tabs](record-pages.md) already lead to the View page.]:go[ **View** stays out when the record's [tabs](record-pages.md) already lead to the View page.] You may replace these actions using :rust[`edit_header_actions`]:go[`EditHeaderActions`]:php[`editHeaderActions`]. For example, your team may want to cancel an order while it's still open:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-5]{meta='title="src/admin/resources/orders.rs" preview="Order 10265 with a Cancel order button and a menu above the Number field."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/orders.go#resources/pages/edit-page-5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Cancel/OrderResource.php#resources/pages/edit-page-5]{meta='title="app/Admin/OrderResource.php"'}

::include[../../php/examples/shop/docs/app/Pages/Cancel/CancelOrder.php#resources/pages/edit-page-5]{meta='title="app/Admin/Actions/CancelOrder.php"'}

::include[../../php/examples/shop/docs/app/Policies/OrderPolicy.php#resources/pages/edit-page-5]{meta='title="app/Policies/OrderPolicy.php"'}

Include **Delete** in the list if you want to keep it. Here the action checks the order's status before letting someone cancel it.

## Locking the form

Sometimes your team may still need to open an order after it's delivered. Use :rust[`form_locked`]:go[`FormLockedFunc`]:php[`formLocked`] to tell them why they can't change it:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-6]{meta='title="src/admin/resources/orders.rs" preview="Order 10042 with a warning that it was delivered above read-only Shipping country and Notes fields."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/orders.go#resources/pages/edit-page-6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Locked/OrderResource.php#resources/pages/edit-page-6]{meta='title="app/Admin/OrderResource.php"'}

Return :rust[`None`]:go[`"", nil`]:php[`null`] to let the user edit the order. Otherwise, Halogen shows the reason above a read-only form.

What if the order is delivered while someone is typing? Halogen checks the lock again inside the update transaction, before validating the form. A locked order returns `409`. [Actions](../actions/index.md) still check their own permissions.

## Saving one section

If your team updates stock often, you may give pricing and inventory their own Save button. Add :rust[`SaveSectionAction`]:go[`NewSaveSectionAction`]:php[`SaveSectionAction`] to the section's :rust[`footer_actions`]:go[`FooterActions`]:php[`footerActions`]:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-7]{meta='title="src/admin/resources/products.rs" preview="Pulse Sport Earbuds with a Save button beneath Price and Stock in the Pricing and inventory section."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/products.go#resources/pages/edit-page-7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Pages/OneSection/ProductResource.php#resources/pages/edit-page-7]{meta='title="app/Admin/ProductResource.php"'}

The button submits the section's fields and the record's version. Halogen validates the section, runs the [save hooks](lifecycle-hooks.md) and checks for [conflicting edits](#stale-saves). The page stays open and any changes to the description stay in the form.

## Adjusting the form width

A form is up to [48 rem wide](../forms/layout.md#limiting-the-width-of-the-form) by default. You may make a short form narrower using :rust[`max_width`]:go[`MaxWidth`]:php[`maxWidth`]:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-4]{meta='title="src/admin/resources/customers.rs" preview="A form for Ethan Carter with Name, Email and Country in a limited width."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/customers.go#resources/pages/edit-page-4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/resources/editing-records.php#resources/pages/edit-page-4]{meta='title="app/Admin/CustomerResource.php"'}

:rust[The form width and the [position of the buttons](creating-records.md#arranging-the-form) apply]:go[The form width and the [position of the buttons](creating-records.md#arranging-the-form) apply]:php[The form width applies] to both Create and Edit.

## Choosing where to go after saving

By default, the Edit page stays open. To return to the list, use the :rust[`edit_page_redirect`]:go[`EditPageRedirectFunc`]:php[`editPageRedirect`] method on the resource:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/customers.go#resources/pages/edit-page-1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Redirect/CustomerResource.php#resources/pages/edit-page-1]{meta='title="app/Admin/CustomerResource.php"'}

You may set the default for every resource using :rust[`resource_edit_page_redirect`]:go[`ResourceEditPageRedirect`]:php[`resourceEditPageRedirect`] on the panel:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/panel.go#resources/pages/edit-page-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Pages/Redirect/AdminPanelProvider.php#resources/pages/edit-page-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

The resource takes precedence. If you opened the record from a list, press `J` on Edit or View to [open the next record](viewing-records.md#move-through-the-list).

## Changing the confirmation

By default, a successful save shows a notification. If your team edits both drafts and published products, you may tell them when customers can see their changes:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/editing-records/message]{meta='title="src/admin/resources/products.rs" preview="A Product saved notification saying Pulse Sport Earbuds is live in the store."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/products.go#resources/editing-records/message]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Pages/Confirmed/ProductResource.php#resources/editing-records/message]{meta='title="app/Admin/ProductResource.php"'}

Return :rust[`None`]:go[`nil, nil`]:php[`null`] to skip the notification. To show it, use :rust[`saved_notification`]:go[`SavedNotificationFunc`]:php[`savedNotification`] to choose the message from the saved product:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/products.go#resources/pages/edit-page-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Pages/Confirmed/ProductResource.php#resources/pages/edit-page-3]{meta='title="app/Admin/ProductResource.php"'}

## Saving automatically

Use :rust[`autosave`]:go[`Autosave`]:php[`autosave`] to save the form after a pause in typing. This product form waits five seconds:

::include[../../rust/examples/shop/docs/forms/src/drafts_and_autosave.rs#forms/drafts-and-autosave/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/drafts-and-autosave/admin/products.go#forms/drafts-and-autosave/3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Forms/Saving/ProductResource.php#forms/drafts-and-autosave/3]{meta='title="app/Admin/ProductResource.php"'}

An [automatic save](../forms/drafts-and-autosave.md) runs the same checks as a manual save and skips the success notification. Create still waits for the user to submit the form.

## Handling conflicting edits [#stale-saves]

Suppose Olivia and Sam both open an order. Olivia adds a delivery note and saves first. Sam's form still has the version he opened.

When Sam saves, Halogen leaves Olivia's changes intact. The form combines changes to different fields. If both people changed the note, Sam may choose **Keep mine** or **Take theirs**. An automatic save can open the same dialog.

### Counting saves

:::rust
By default, Halogen uses `updated_at` when available. Otherwise, it calculates a hash from the edit fields. If the form edits related records, the version covers their values too. Two quick saves can share a timestamp, and a hash misses changes outside those fields.
:::

:::go
By default, Halogen uses `updated_at` when available. Otherwise, it calculates a hash from the edit fields. If the form edits related records, the version covers their values too. Two quick saves can share a timestamp, and a hash misses changes outside those fields.
:::

:::php
By default, Halogen compares `updated_at` and a hash of the fields and links that the form edits. Two quick saves can share a timestamp, and the hash misses changes outside those fields.
:::

If you need to distinguish every save, add a counter that starts at zero:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/stale-saves-1]{meta='title="database/migrations/2026_12_10_004001_add_lock_version_to_orders_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#resources/lifecycle-hooks/stale-saves-1]{meta='title="database/migrations/migrations.go"'}

::include[../../php/examples/shop/docs/database/samples/2026_12_24_000000_add_lock_version_to_orders_table.php#resources/lifecycle-hooks/stale-saves-1]{meta='title="database/migrations/2026_12_24_000000_add_lock_version_to_orders_table.php"'}

:rust[Add `lock_version: i64` to the model and point `version` at it:]:go[Add `LockVersion int64` to the model and point `Version` at it:]:php[Then return the column from the `version` method of your resource:]

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/stale-saves-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/stale-saves/admin/orders.go#resources/lifecycle-hooks/stale-saves-2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Version/OrderResource.php#resources/lifecycle-hooks/stale-saves-2]{meta='title="app/Admin/OrderResource.php"'}

Leave the counter out of the form, and don't name a field `version`, since Halogen uses that name for the check. Halogen increments it when saving. Remember to increment it in other code that changes the same record.

### Checking a version in an action

If an action depends on what the user saw, use :rust[`requires_version`]:go[`RequiresVersion`]:php[`requiresVersion`]. For example, someone issuing a refund should review the order again if its total has changed:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/optimistic-4]{meta='title="src/admin/actions/refund_order.rs"'}

::include[../../go/examples/shop/docs/actions/results/optimistic/refund_order.go#actions/results/optimistic-4]{meta='title="admin/refund_order.go"'}

::include[../../php/examples/shop/docs/app/Pages/Version/RefundOrder.php#actions/results/optimistic-4]{meta='title="app/Admin/Actions/RefundOrder.php"'}

If you call the action from your own client, send the version back exactly as you received it.

### Allowing one save to overwrite another

:::warning
:rust[With `without_version_check`]:go[With `WithoutVersionCheck`]:php[When `hasVersionCheck` returns `false`], an older form may overwrite another person's changes. Only use this setting if the last save should win.
:::

Remove the counter setting before turning off the check:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/editing-records/unchecked]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/customers.go#resources/editing-records/unchecked]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Focused/CustomerResource.php#resources/editing-records/unchecked]{meta='title="app/Admin/CustomerResource.php"'}

### Testing a conflict

Submit two edits with the same version. Check that Sam sees Olivia's note and that the database still holds it:

::include[../../rust/examples/shop/docs/resources-data/tests/samples/lifecycle_hooks.rs#resources/lifecycle-hooks/stale-saves-4]{meta='title="tests/conflicts.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/stale-saves/tests/conflicts_test.go#resources/lifecycle-hooks/stale-saves-4]{meta='title="tests/conflicts_test.go"'}

::include[../../php/examples/shop/tests/Samples/ConflictTest.php#resources/lifecycle-hooks/stale-saves-4]{meta='title="tests/Feature/ConflictTest.php"'}

## Available methods

These methods control the Edit page and its saves.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Permission | `update` | `Update` | `update` | Decide who may edit the record. |
| Header | `edit_header_actions` | `EditHeaderActions` | `editHeaderActions` | Replace View and Delete. |
| Lock | `form_locked` | `FormLockedFunc` | `formLocked` | Explain why the form is read-only and refuse updates. |
| Section | `footer_actions`, `SaveSectionAction` | `FooterActions`, `NewSaveSectionAction` | `footerActions`, `SaveSectionAction` | Save one section on Edit. |
| Width | `max_width` | `MaxWidth` | `maxWidth` | Set the form's width. |
| Destination | `edit_page_redirect`, `resource_edit_page_redirect` | `EditPageRedirectFunc`, `ResourceEditPageRedirect` | `editPageRedirect`, `resourceEditPageRedirect` | Choose a page for this resource or the panel. |
| Confirmation | `saved_notification` | `SavedNotificationFunc` | `savedNotification` | Change or omit the notification. |
| Automatic saves | `autosave` | `Autosave` | | Set how long to wait after a change. |
| Conflicts | `version`, `without_version_check` | `Version`, `WithoutVersionCheck` | `version`, `hasVersionCheck` | Use a counter or turn off version checks. |
| Action | `requires_version` | `RequiresVersion` | `requiresVersion` | Check the version the user saw. |
