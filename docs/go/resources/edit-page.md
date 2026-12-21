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

After **Save changes**, you can keep the editor on the record or send them to another page. You can also lock the [form](../../forms/index.md) when an order reaches its final state. The server checks the lock during [the write](../concepts/writes.md), and [How a panel handles a request](../concepts/request-lifecycle.md#writes-and-partial-visits) lists the checks that every save repeats.

## Choose save destinations

Edit stays on the record by default. To return to the customer list, have `EditPageRedirectFunc` return `halogen.RedirectPageIndex`. The function receives the saved record, as `CreatePageRedirectFunc` does on the [Create page](create-page.md).

::include[../../../go/examples/shop/docs/resources/edit-page/admin/customers.go#resources/edit-page/1]{meta='title="admin/customers.go"'}

To apply a choice across resources, set both redirects on the panel. This one sends Create to View and Edit to the list.

::include[../../../go/examples/shop/docs/resources/edit-page/admin/panel.go#resources/edit-page/2]{meta='title="admin/panel.go"'}

The resource's function takes precedence. If a record page is unavailable to the user, Halogen tries Edit, then View, then the list. A section's save stays on the edit page.

An editor who came from a list moves on with **Next record** in the header or `J`, which [follows the list](view-page.md#move-through-the-list) in its order. A save that stays on the record stays in the list too.

## Word the save confirmation

`SavedNotificationFunc` tells editors when a change is visible in the store. Its **Product saved** toast carries the name of every product and a longer message for an active one.

::include[../../../go/examples/shop/docs/resources/edit-page/admin/products.go#resources/edit-page/3]{meta='title="admin/products.go"'}

The function receives the request's context and the saved record. Return `nil` to send no confirmation, or an error to fail the request once the record is saved. Without the function, the toast names the model, as **Product saved**, with the record's title as its body and a **View** link when the user may view the record. Toasts that hooks send with `Notification.Send` still appear, and the [notification reference](../../panels/notifications.md#options) lists the builder's options. `halogen.NewNotificationAction` adds a link, and the resource's `ViewURL` gives a record's View page.

## Constrain the form [#narrow-a-short-form]

For a customer form with three fields, call the form's `MaxWidth`.

::include[../../../go/examples/shop/docs/resources/edit-page/admin/customers.go#resources/edit-page/4]{meta='title="admin/customers.go"'}

`schema.Width4XL` limits the cards and the column of Edit's relation managers. View shares that width when it shows the form, and an infolist has its own layout.

Edit lives at `/admin/orders/10263/edit`. Its action bar marks unsaved changes and keeps **Save changes** and **Cancel** in view below a long form. `WithoutStickyFormActions` moves them after the last field. Users save with `Cmd+S` or `Ctrl+S`, and the form shows progress and blocks a second submission while it saves.

## Add header actions

An order's Edit header offers **View** and **Delete** by default. `EditHeaderActions` replaces them: this resource keeps **Delete** with `action.NewDeleteAction()` and adds **Cancel order**, a record action with no input that the file defines as `CancelOrder`.

::include[../../../go/examples/shop/docs/resources/edit-page/admin/orders.go#resources/edit-page/5]{meta='title="admin/orders.go"'}

The action asks for confirmation. Its `Authorize` accepts pending and processing orders, and its `Handle` sets the status to cancelled and returns the order number in the message. Each header action authorizes itself, and the form's save stays the page's primary operation. A key binding of an action can't take `mod+s`, which saves the form: the panel refuses it at boot. [Place actions on pages](../../actions/placing-actions.md) covers the header's overflow menu.

## Lock a record's form [#lock-a-records-form]

Return a reason from `FormLockedFunc` to stop edits to shipping details on a delivered or cancelled order. Return `""` for other states.

::include[../../../go/examples/shop/docs/resources/edit-page/admin/orders.go#resources/edit-page/6]{meta='title="admin/orders.go"'}

Edit pages and edit modals show the reason above read-only fields, without the save shortcut. The server checks the lock after authorization and before validation, and a refusal answers `409`. An error that the function returns fails the request.

Halogen asks again on the record's locked row inside the update's transaction, so a change that came between the two checks locks the save too. Declaring the function runs each save in a transaction, even when the panel's `DatabaseTransactions` is off. The function receives the request's context, which carries the acting user. Policies still decide page access and deletion, and actions authorize their own work.

## Save one section on its own

Give **Pricing & inventory** its own **Save** button with an `action.NewSaveSectionAction()` in the section's `FooterActions`. Users save price and stock while they work on the description.

::include[../../../go/examples/shop/docs/resources/edit-page/admin/products.go#resources/edit-page/7]{meta='title="admin/products.go"'}

The action submits that section's fields and the record version through the update's path: validation, hooks and conflict checks still run, and the user stays on the edit page. Edits in **Details** remain unsaved.

## Troubleshooting

Reload after a lock refusal to read the reason. If you see a merge dialog, another writer saved the record since the page loaded: the save wrote nothing, and the form holds their values beside yours. Compare the [competing edits](stale-saves.md) before you save again.

## See also

- How-to: [Keep drafts and autosave](../../forms/drafts-and-autosave.md)
- Reference: [Grid, Flex and container sizes](../../forms/layout.md#grid-and-flex)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
