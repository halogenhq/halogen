---
title: Customize the Edit page
description: Choose save destinations and confirmations, arrange the edit form, lock records and save individual sections.
type: how-to
related:
  - resources/create-page
  - forms/layout
  - resources/stale-saves
  - testing/resources
prerequisites:
  - resources
filament: CreateRecord, EditRecord
---

After **Save changes**, you can keep the editor on the record or send them to another page. You can also lock the [form](../../forms/index.md) when an order reaches its final state. The server checks the lock during [the write](../concepts/writes.md).

## Choose save destinations

Edit stays on the record by default. To return to the customer list, have `edit_page_redirect` return `ResourcePage::Index`. The `i64` in the return type matches the customer's route key.

::include[../../../rust/examples/shop/docs/resources/src/edit_page.rs#resources/edit-page/1]{meta='title="src/admin/resources/customers.rs"'}

To apply a choice across resources, set both redirects in your panel builder. With `User` and `AdminPolicy` in scope, this sends [Create](create-page.md) to View and Edit to List.

::include[../../../rust/examples/shop/docs/resources/src/edit_page.rs#resources/edit-page/2]{meta='title="src/admin/mod.rs"'}

The resource's hook takes precedence. If a record page is unavailable, Halogen tries Edit, View and finally List. Section saves and autosaves keep the form open.

An editor who came from a list moves on with **Next record** in the header or `J`, which [follows the list](view-page.md#move-through-the-list) in its order. A save that stays on the record stays in the list too.

## Word the save confirmation

Use `saved_notification(product: &Product) -> Option<Notification>` to tell editors when a change is visible in the store. The **Product saved** toast includes the name for every product and a longer message for active products.

::include[../../../rust/examples/shop/docs/resources/src/edit_page.rs#resources/edit-page/3]{meta='title="src/admin/resources/products.rs"'}

This synchronous hook replaces **Saved.** Return `None` to suppress the confirmation. Other [notifications](../../panels/notifications.md#options) sent by hooks still appear.

## Constrain the form [#narrow-a-short-form]

For a customer form with three fields, call `Form::max_width` before adding the components.

::include[../../../rust/examples/shop/docs/resources/src/edit_page.rs#resources/edit-page/4]{meta='title="src/admin/resources/customers.rs"'}

`Width::FourExtraLarge` limits the cards and the column used by Edit's relation managers. View shares that width when it displays the form. An infolist has its own layout.

The action bar shows unsaved changes and keeps **Save changes** and **Cancel** in view. Use `without_sticky_form_actions` to move it below the fields. Users can save with `Cmd+S` or `Ctrl+S`. The form shows progress and blocks a second submission while saving.

## Add header actions

An order's Edit header offers **View** and **Delete** by default. This resource keeps **Delete** and adds **Cancel order**. The file also defines `CancelOrder`, a record action with no input fields.

::include[../../../rust/examples/shop/docs/resources/src/edit_page.rs#resources/edit-page/5]{meta='title="src/admin/resources/orders.rs" preview="The Edit page of order 10265 with a Cancel order button and a menu of more actions in its header, above the order’s Number field."'}

The action asks for confirmation. Its `authorize` method accepts pending and processing orders. The handler sets the status to `Cancelled` and returns the order number in the message. See [action placement](../../actions/placing-actions.md) for the header's overflow menu.

## Lock a record's form [#lock-a-records-form]

Return a reason from `form_locked` to stop edits to shipping details on delivered or cancelled orders. Return `None` for other states.

::include[../../../rust/examples/shop/docs/resources/src/edit_page.rs#resources/edit-page/6]{meta='title="src/admin/resources/orders.rs"'}

Edit pages and modals show the reason and read-only fields. They omit autosave and save shortcuts. The server checks the lock after authorization and before validation. A refusal returns `409` or fails the affected import row.

Halogen checks again on the locked row inside the update transaction. Declaring this hook requires that transaction even if the panel disables it. The hook can be async and use the acting user. Policies still decide page access and deletion. Actions check their own abilities.

## Save one section on its own

Give **Pricing & inventory** its own **Save** button with `Section::footer_actions`. Users can save price and stock while they work on the description.

::include[../../../rust/examples/shop/docs/resources/src/edit_page.rs#resources/edit-page/7]{meta='title="src/admin/resources/products.rs" preview="The Edit page of Pulse Sport Earbuds with a Details section of its name and description, and a Pricing and inventory section with its own Save button."'}

`SaveSectionAction` submits those fields and the record version. Validation, hooks and conflict checks still run. Edits in **Details** remain unsaved.

## Troubleshooting

Reload after a lock refusal to read the reason. If you see a merge dialog, compare the [competing edits](stale-saves.md) before saving again.

## See also

- How-to: [Keep drafts and autosave](../../forms/drafts-and-autosave.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
