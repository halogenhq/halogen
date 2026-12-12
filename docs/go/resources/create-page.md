---
title: Customize the Create page
description: Choose the creation destination, confirmation, form width and header actions, and support repeated record entry.
type: how-to
related:
  - resources/edit-page
  - resources/lifecycle-hooks
  - notifications/reference
  - testing/resources
prerequisites:
  - resources
filament: CreateRecord
---

Configure what users see while creating a record and where they go after it succeeds.

Start with a resource that a panel lists and its form. [How a panel handles a request](../concepts/request-lifecycle.md#writes-and-partial-visits) follows a write through its checks, and [Form values and their lifecycle](../forms/form-state.md) follows the values it writes.

## Choose the destination

Return a destination from `CreatePageRedirectFunc`:

::include[../../../go/examples/shop/docs/resources/create-page/admin/customers.go#resources/create-page/1]{meta='title="admin/customers.go"'}

This customer form returns to the list after creation. Without an override, creation opens the new record's edit page. A panel-wide `ResourceCreatePageRedirect(halogen.RedirectPageIndex)` sets the default for resources that leave the function out. `halogen.RedirectPageEdit` and `halogen.RedirectPageView` are the other destinations.

A resource's function wins over the panel setting. If the user can't open the requested destination, Halogen tries the edit page, the View page, then the list. The destination doesn't grant an ability.

## Keep repeated entry on Create

**Create & create another** starts an empty creation form after a successful write. It remains on the create page rather than following the normal redirect. Invalid input stays in the form with field errors, and a save in progress prevents duplicate submission.

`table.Table.WithoutCreateAnother()` removes the repeated-entry control from the create page and the list's create modal. A resource marked `Simple()` creates in that modal, and its saves return to the list rather than following a page redirect.

## Arrange the form and header

Create lives at `/admin/customers/create` and uses the resource's form. Sections become cards; fields between sections share a card. The form's `MaxWidth` limits card width, and the resource's `MaxContentWidth` overrides the panel's page width.

`CreateHeaderActions` sets the actions of the page's header, which has none by default. An action in that header must run on no record, such as an `action.NewResourceAction`, because the record doesn't exist yet: the panel refuses at boot a record action placed there.

The bottom action bar offers **Create** and **Cancel** and stays visible while the form extends below it. `WithoutStickyFormActions` puts it below the form. `Cmd+S` or `Ctrl+S` submits the form.

## Word the confirmation

`CreatedNotificationFunc` takes a function of the request's context and the created record that returns the toast. Return `nil` to send none, or an error to fail the request once the record exists. The default confirmation names the model, as **Customer created**, with the record's title as its body and a **View** link when the user may view the record.

Build the toast with `halogen.NewNotification` and its `Status`, `Body` and `Actions`. Other toasts that hooks send with `Notification.Send` appear beside the creation confirmation.

## Check creation access

The resource policy's `Create` ability protects both the form and its submission. A direct visit that the policy denies returns `403`; hidden buttons don't replace this server check. In a panel with tenants, a resource's `TenantOwnershipRelationship` gives the new record the request's tenant, and the resource validates the fields it writes before writing.

Test invalid input, an unauthorized user and the resulting redirect with `tests.New` and the client's assertions: `AssertUnprocessable` and `AssertInvalid` for the field errors, `AssertForbidden` for the denial and `AssertRedirect` for the destination. A redirect test should check a destination that the test user can actually open.

## See also

- How-to: [Customize the Edit page](edit-page.md)
- How-to: [Validate input](../forms/validation.md)
- How-to: [Transform values on the way in and out](../forms/transforming-values.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
