---
title: Customize the Create page
description: Choose the creation destination, confirmation, form width and header actions, and support repeated record entry.
type: how-to
related:
  - resources/edit-page
  - resources/lifecycle-hooks
  - panels/notifications
  - testing/resources
prerequisites:
  - resources
filament: CreateRecord
---

After a customer save, send the user back to the list or let them enter another customer. Start with a [registered resource](create-a-resource.md) and its [form](../../forms/index.md). [How a panel handles a request](../concepts/request-lifecycle.md#writes-and-partial-visits) follows a create through its checks, and [Form values and their lifecycle](../../forms/index.md#form-state) follows the values it writes.

## Choose the destination

Return a destination from `CreatePageRedirectFunc`. The function receives the created `*models.Customer`. The list needs no key, so this one leaves its argument unnamed.

::include[../../../go/examples/shop/docs/resources/create-page/admin/customers.go#resources/create-page/1]{meta='title="admin/customers.go"'}

The example focuses on the redirect. If you use Shop's customers table, include its required country field in the form too.

By default, Create opens the new record's Edit page. The panel's `ResourceCreatePageRedirect` sets `halogen.RedirectPageIndex`, `RedirectPageEdit` or `RedirectPageView` for every resource without a function, and the resource's function wins over it. If the user can't open the chosen record page, Halogen tries Edit, then View, then the list. The destination grants no ability.

## Keep repeated entry on Create

**Create & create another** clears the form after a successful save and keeps the user on Create, whatever the redirect says. Invalid input stays in the form with its field errors. The submit button stays disabled while the request runs.

`table.Table.WithoutCreateAnother()` removes that choice from the page and from the list's create modal. A resource marked `Simple()` creates in that modal, and its saves return to the list rather than follow a page redirect.

## Arrange the form and header

At `/admin/customers/create`, Halogen draws the fields from the resource's `Form`. Each section gets a card, and fields between sections share one. The form's `MaxWidth` limits the cards, and the resource's `MaxContentWidth` overrides the panel's page width.

The header starts empty. `CreateHeaderActions` adds [actions that run without a record](../../actions/placing-actions.md), such as an `action.NewResourceAction`. The record doesn't exist yet, so the panel refuses at boot a record action placed there, and a `Simple()` resource, which has no Create page, refuses `CreateHeaderActions` itself.

**Create** and **Cancel** stay in a bar at the bottom of the window while the form extends below it. `WithoutStickyFormActions` puts them after the last field. Users can submit with `Cmd+S` or `Ctrl+S`.

## Word the confirmation

The default toast names the model, as **Customer created**, with the record's title as its body and a **View** link when the user may view the record. `CreatedNotificationFunc` takes a function of the request's context and the created record that returns the toast instead. Return `nil` to send none, or an error to fail the request once the record exists.

Build the toast with `halogen.NewNotification` and its `Status`, `Body` and `Actions`, as the [notification reference](../../panels/notifications.md#options) lists them. Toasts that hooks send with `Notification.Send` appear beside the confirmation.

## Check creation access

The policy's `Create` ability protects both the page and its submission. A direct visit that the policy denies returns `403`, since a hidden button is no server check. During [the write](../concepts/writes.md), Halogen validates the fields that the user may write, and in a panel with tenants the resource's `TenantOwnershipRelationship` gives the new record the request's tenant.

Test a denied request, invalid input and the redirect with `tests.New` and the client's assertions: `AssertForbidden` for the denial, `AssertUnprocessable` and `AssertInvalid` for the field errors, and `AssertRedirect` for the destination. Pick a destination that the test user can open.

## See also

- How-to: [Customize the Edit page](edit-page.md)
- How-to: [Run code around a write](lifecycle-hooks.md)
- How-to: [Transform values on the way in and out](../../forms/expressions.md#transforming-values)
- Testing: [Test resource pages and writes](../testing/resources.md)
