---
title: Customize the Edit page
description: Choose save destinations and confirmations, arrange the edit form, lock records and save individual sections.
type: how-to
related:
  - resources/create-page
  - layouts/compose
  - resources/stale-saves
  - testing/resources
prerequisites:
  - resources
filament: CreateRecord, EditRecord
---

Give record editors an appropriate save destination, confirmation and form layout, and prevent saves when the record's state requires it.

Define the resource's form first. [How a panel handles a request](../concepts/request-lifecycle.md#writes-and-partial-visits) explains the checks repeated on every save. Creation has its own [Create page guide](create-page.md).

## Choose save destinations

Redirect functions receive the saved record and return a `halogen.RedirectPage`. This save function returns customer editors to the list:

::include[../../../go/examples/shop/docs/resources/edit-page/admin/customers.go#resources/edit-page/1]{meta='title="admin/customers.go"'}

`EditPageRedirectFunc` sets where a save goes, as `CreatePageRedirectFunc` does for a create. Edit stays on the record by default. Set panel defaults when several resources should share a destination:

::include[../../../go/examples/shop/docs/resources/edit-page/admin/panel.go#resources/edit-page/2]{meta='title="admin/panel.go"'}

Resource functions override those defaults. An unavailable destination falls back through the edit page, the View page and the list. Section saves remain on the edit page.

## Word the save confirmation

Return a notification, or `nil` to send none:

::include[../../../go/examples/shop/docs/resources/edit-page/admin/products.go#resources/edit-page/3]{meta='title="admin/products.go"'}

`SavedNotificationFunc` receives the request's context and the saved record, and an error it returns fails the request once the record is saved. The default names the model, as **Product saved**, with the record's title as its body and a **View** link when the user may view the record. Toasts that hooks send with `Notification.Send` appear alongside it; `halogen.NewNotificationAction` adds a link, and the resource's `ViewURL` gives a record's View page.

## Constrain the form [#narrow-a-short-form]

Limit card width with the form's `MaxWidth`:

::include[../../../go/examples/shop/docs/resources/edit-page/admin/customers.go#resources/edit-page/4]{meta='title="admin/customers.go"'}

Edit managers share this content column. View's read-only form also uses it; an infolist controls its own layout.

Edit lives at `/admin/orders/10263/edit`. Its action bar offers **Save changes** and **Cancel**, marks unsaved input and remains visible below long forms. `Cmd+S` or `Ctrl+S` saves. `WithoutStickyFormActions` moves buttons below the form. A pending save shows progress and prevents duplicate submission.

## Add header actions

Replace the header with `EditHeaderActions` to expose record operations:

::include[../../../go/examples/shop/docs/resources/edit-page/admin/orders.go#resources/edit-page/5]{meta='title="admin/orders.go"'}

The default header has **View** and **Delete**. A replacement must include any defaults you want to retain, as `action.NewDeleteAction()` does here. Header actions use their own authorization, while the form's save remains the primary operation. A key binding of an action can't take `mod+s`, which saves the form: the panel refuses it at boot.

## Lock a record's form [#lock-a-records-form]

Return a reason from `FormLockedFunc` when the current state forbids form updates:

::include[../../../go/examples/shop/docs/resources/edit-page/admin/orders.go#resources/edit-page/6]{meta='title="admin/orders.go"'}

Edit and edit modals show read-only fields and the reason, without the save shortcut. The server checks after authorization and before validation, returning `409` on refusal. An empty string leaves the form open, and an error fails the request.

The check repeats on the locked row inside the update transaction. Declaring the function runs each save in a transaction, even when the panel's `DatabaseTransactions` is off. It receives the request's context, which carries the acting user. Policies continue to govern page access and deletion; custom actions authorize their own work.

## Save one section on its own

Put an `action.NewSaveSectionAction()` in the section's footer:

::include[../../../go/examples/shop/docs/resources/edit-page/admin/products.go#resources/edit-page/7]{meta='title="admin/products.go"'}

The request sends that section's fields and the record version through the normal update path, including validation, hooks and conflict checks, and stays on the edit page. Other form edits remain unsaved.

## Troubleshooting

A lock refusal means the record entered a state your function excludes; reload to show its reason. A merge dialog means another writer changed the version since the page loaded: the save wrote nothing, and the form holds their values beside yours to merge before retrying.

## See also

- How-to: [Customize the Create page](create-page.md)
- How-to: [Validate input](../forms/validation.md)
- Reference: [Grid, Flex and container sizes](../layouts/grid-and-flex.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
