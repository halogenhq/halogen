---
title: Editing Records
description: Change the Edit page, save a section on its own and handle two people editing the same record.
---

## Introduction

When someone opens a record for editing, Halogen checks the policy's :rust[`update`]:go[`Update`]:php[`update`] ability and fills the [resource's form](index.md) with the record's values. Create uses the same form, but you may [show different fields](../forms/conditional-fields.md) on each page.

By default, the Edit page offers **View** and **Delete** above the form. If the record's [tabs](record-pages.md) already lead to the View page, there is no **View** button. You may replace these actions using the :rust[`edit_header_actions`]:go[`EditHeaderActions`]:php[`editHeaderActions`] method. For example, your team may cancel an order while it's still open:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-5]{meta='title="src/admin/resources/orders.rs" preview="Order 10265 with a Cancel order button and a menu above the Number field."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/cancel.go#resources/pages/edit-page-5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Cancel/OrderResource.php#resources/pages/edit-page-5]{meta='title="app/Admin/OrderResource.php"'}

::include[../../php/examples/shop/docs/app/Pages/Cancel/CancelOrder.php#resources/pages/edit-page-5]{meta='title="app/Admin/Actions/CancelOrder.php"'}

::include[../../php/examples/shop/docs/app/Policies/OrderPolicy.php#resources/pages/edit-page-5]{meta='title="app/Policies/OrderPolicy.php"'}

Your list replaces the default one, so include **Delete** if you want to keep it. Here the policy checks the order's status before letting someone cancel it.

## Locking the form

Sometimes your team needs to open a record that nobody should change, such as a delivered order. The :rust[`form_locked`]:go[`FormLockedFunc`]:php[`formLocked`] method returns the reason, which Halogen shows above a read-only form:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-6]{meta='title="src/admin/resources/orders.rs" preview="Order 10042 with a warning that it was delivered above read-only Shipping country and Notes fields."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/orders.go#resources/pages/edit-page-6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Locked/OrderResource.php#resources/pages/edit-page-6]{meta='title="app/Admin/OrderResource.php"'}

Return :rust[`None`]:go[`"", nil`]:php[`null`] to let the user edit the order.

What if the order is delivered while someone is typing? Halogen checks the lock again when they save, and refuses the save with a `409` response. The lock only covers the form. [Actions](../actions/index.md) still check their own permissions.

## Saving one section

If your team often changes one part of a long form, you may give that section its own Save button. Add :rust[`SaveSectionAction`]:go[`NewSaveSectionAction`]:php[`SaveSectionAction`] to the section's :rust[`footer_actions`]:go[`FooterActions`]:php[`footerActions`]:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-7]{meta='title="src/admin/resources/products.rs" preview="Pulse Sport Earbuds with a Save button beneath Price and Stock in the Pricing and inventory section."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/products.go#resources/pages/edit-page-7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Pages/OneSection/ProductResource.php#resources/pages/edit-page-7]{meta='title="app/Admin/ProductResource.php"'}

The button only saves the fields in its section. Halogen validates them, runs the [save hooks](lifecycle-hooks.md) and checks for [conflicting edits](#stale-saves). The page stays open and keeps what the user typed in the other sections.

## Adding your own buttons

You may add a button that saves the form with some fields set, such as **Publish** beside **Save**. See [drafts and publishing](drafts-and-publishing.md).

## Adjusting the form width

By default, a form is up to [48 rem wide](../forms/layout.md#limiting-the-width-of-the-form). You may change this using the :rust[`max_width`]:go[`MaxWidth`]:php[`maxWidth`] method:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-4]{meta='title="src/admin/resources/customers.rs" preview="A form for Ethan Carter with Name, Email and Country in a limited width."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/customers.go#resources/pages/edit-page-4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/resources/editing-records.php#resources/pages/edit-page-4]{meta='title="app/Admin/CustomerResource.php"'}

The form width and the [position of the buttons](creating-records.md#arranging-the-form) apply to both Create and Edit.

## Choosing where to go after saving

By default, the Edit page stays open. To open another page, such as the list, use the :rust[`edit_page_redirect`]:go[`EditPageRedirectFunc`]:php[`editPageRedirect`] method on the resource:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/customers.go#resources/pages/edit-page-1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Redirect/CustomerResource.php#resources/pages/edit-page-1]{meta='title="app/Admin/CustomerResource.php"'}

You may set the default for every resource using the :rust[`resource_edit_page_redirect`]:go[`ResourceEditPageRedirect`]:php[`resourceEditPageRedirect`] method on the panel. A resource's own choice wins over it:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/panel.go#resources/pages/edit-page-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Pages/Redirect/AdminPanelProvider.php#resources/pages/edit-page-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

If the user opened the record from a list, they may press `J` to [open the next record](viewing-records.md#move-through-the-list) instead.

## Changing the confirmation

After a save, Halogen shows a notification. You may write your own. For example, a team that edits both drafts and published products may want to know when customers can see a change:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/editing-records/message]{meta='title="src/admin/resources/products.rs" preview="A Product saved notification saying Pulse Sport Earbuds is live in the store."'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/products.go#resources/editing-records/message]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Pages/Confirmed/ProductResource.php#resources/editing-records/message]{meta='title="app/Admin/ProductResource.php"'}

Return it from the :rust[`saved_notification`]:go[`SavedNotificationFunc`]:php[`savedNotification`] method, which receives the saved product. To show no notification at all, return :rust[`None`]:go[`nil, nil`]:php[`null`]:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/products.go#resources/pages/edit-page-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Pages/Confirmed/ProductResource.php#resources/pages/edit-page-3]{meta='title="app/Admin/ProductResource.php"'}

## Saving automatically

The :rust[`autosave`]:go[`Autosave`]:php[`autosave`] method saves the form when the user stops typing. In this example, Halogen waits five seconds after the last change:

::include[../../rust/examples/shop/docs/forms/src/drafts_and_autosave.rs#forms/drafts-and-autosave/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/drafts-and-autosave/admin/products.go#forms/drafts-and-autosave/3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Forms/Saving/ProductResource.php#forms/drafts-and-autosave/3]{meta='title="app/Admin/ProductResource.php"'}

An [automatic save](../forms/drafts-and-autosave.md) runs the same checks as a manual one, but shows no success notification. It only works on Edit. On Create, the user still submits the form.

## Handling conflicting edits [#stale-saves]

Suppose Olivia and Sam both open the same order. Olivia adds a delivery note and saves first. Sam's form still shows the order as it was before.

When Sam saves, Halogen doesn't overwrite Olivia's note. If they changed different fields, the form combines their changes. If they both changed the note, Sam chooses **Keep mine** or **Use theirs**. An automatic save can ask the same question, and so can the window that [edits the option of a select](../forms/relationship-select.md#editing-the-chosen-record).

The **Delete** button of the page checks this too. If Olivia saved in the meantime, the order stays and Sam is asked to reload it.

### Counting saves

:::rust
To notice another save, Halogen compares the record's `updated_at`. If the model has none, it compares a hash of the fields on the form. If the form edits related records, it compares their values too.

This is enough for most resources. But two quick saves can share the same `updated_at`, and a hash misses changes to values that aren't on the form.
:::

:::go
To notice another save, Halogen compares the record's `updated_at`. If the model has none, it compares a hash of the fields on the form. If the form edits related records, it compares their values too.

This is enough for most resources. But two quick saves can share the same `updated_at`, and a hash misses changes to values that aren't on the form.
:::

:::php
To notice another save, Halogen compares the record's `updated_at` and a hash of the fields and links on the form.

This is enough for most resources. But two quick saves can share the same `updated_at`, and the hash misses changes to values that aren't on the form.
:::

If you need to notice every save, add a counter that starts at zero:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/stale-saves-1]{meta='title="database/migrations/2026_12_10_004001_add_lock_version_to_orders_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#resources/lifecycle-hooks/stale-saves-1]{meta='title="database/migrations/migrations.go"'}

::include[../../php/examples/shop/docs/database/samples/2026_12_24_000000_add_lock_version_to_orders_table.php#resources/lifecycle-hooks/stale-saves-1]{meta='title="database/migrations/2026_12_24_000000_add_lock_version_to_orders_table.php"'}

:rust[Add `lock_version: i64` to the model and point `version` at it:]:go[Add `LockVersion int64` to the model and point `Version` at it:]:php[Then return the column from the `version` method of your resource:]

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/stale-saves-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/stale-saves/admin/orders.go#resources/lifecycle-hooks/stale-saves-2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Pages/Version/OrderResource.php#resources/lifecycle-hooks/stale-saves-2]{meta='title="app/Admin/OrderResource.php"'}

Halogen adds one to the counter on each save. If other code changes the same record, it must do this too. Leave the counter out of the form. To show it to your team, add it to the infolist or the table.

### Checking a version in an action

An action can also depend on what the user saw. For example, someone who issues a refund should look at the order again if its total has changed. The :rust[`requires_version`]:go[`RequiresVersion`]:php[`requiresVersion`] method refuses the action if the record has changed since the page was loaded:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/optimistic-4]{meta='title="src/admin/actions/refund_order.rs"'}

::include[../../go/examples/shop/docs/actions/results/optimistic/refund_order.go#actions/results/optimistic-4]{meta='title="admin/refund_order.go"'}

::include[../../php/examples/shop/docs/app/Pages/Version/RefundOrder.php#actions/results/optimistic-4]{meta='title="app/Admin/Actions/RefundOrder.php"'}

### Saving from your own code

Halogen's forms and tables send the version for you. If a form of your own saves to the panel, send `record.$version` in the `If-Match` header, exactly as you received it:

```js
const form = useForm({ notes: record.notes });

form.patch(url, { headers: { 'If-Match': record.$version } });
```

A save without the header gets a `428` and writes nothing. To write over whatever is there, send `*`. [Routes](../shared/routes.md#versions) has the other requests that need a version, such as the run of an action.

### Allowing one save to overwrite another

:::warning
:rust[With `without_version_check`]:go[With `WithoutVersionCheck`]:php[When `hasVersionCheck` returns `false`], an older form may overwrite another person's changes. Only use this setting if the last save should win.
:::

If you added a counter, remove it from the resource before you turn off the check:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/editing-records/unchecked]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/customers.go#resources/editing-records/unchecked]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Focused/CustomerResource.php#resources/editing-records/unchecked]{meta='title="app/Admin/CustomerResource.php"'}

### Testing a conflict

To test a conflict, submit two edits with the same version. Sam should see Olivia's note, and the database should still hold it:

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
| Own buttons | `save_buttons` on a form | `SaveButtons` on a form | `saveButtons` on a form | Save the record with some fields set. |
| Width | `max_width` | `MaxWidth` | `maxWidth` | Set the form's width. |
| Destination | `edit_page_redirect`, `resource_edit_page_redirect` | `EditPageRedirectFunc`, `ResourceEditPageRedirect` | `editPageRedirect`, `resourceEditPageRedirect` | Choose a page for this resource or the panel. |
| Confirmation | `saved_notification` | `SavedNotificationFunc` | `savedNotification` | Change or omit the notification. |
| Automatic saves | `autosave` | `Autosave` | `autosave` | Save by itself, so many seconds after a change. |
| Conflicts | `version`, `without_version_check` | `Version`, `WithoutVersionCheck` | `version`, `hasVersionCheck` | Use a counter or turn off version checks. |
| Action | `requires_version` | `RequiresVersion` | `requiresVersion` | Check the version the user saw. |
