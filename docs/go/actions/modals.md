---
title: Ask for input in a modal
description: Collect and validate typed action input, fill it from a record, and configure files, steps and alternate footer actions.
type: how-to
related:
  - actions/confirmation
  - forms/field-basics
  - forms/validation
  - actions/reference
prerequisites:
  - actions
  - forms
filament: Action
---

Ask the team how many units arrived, validate the quantity and add it to a product's stock. Define the fields on the [action](write-an-action.md) so the handler receives exactly the input it needs.

## Give the action an input

Give `RestockInput` an `int` quantity with its JSON name. Bind `form.NewTextInput(&in.Quantity)` in the [Schema](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.Schema) of `action.Definition[models.Product, RestockInput]`, and register `action.NewRecordAction(Restock{})` in the products table's `RecordActions`.

::include[../../../go/examples/shop/docs/actions/modals/admin/restock.go#actions/modals/1]{meta='title="admin/restock.go"'}

**Add to stock** accepts 1 through 10,000 units. Before `Handle` runs, the server checks `policies.UpdateProduct` in `Authorize`, validates the fields and decodes the submitted input. An invalid quantity keeps the modal open with the field error. For an action with no fields, use `struct{}` as the input.

## Choose fields the modal supports [#know-what-a-modals-fields-can-do]

You can use layouts, [expressions](../../forms/expressions.md), [live hooks](../../forms/expressions.md#live-fields) and every kind of select. Precognition checks the named fields without running the handler. Valid input returns `204`. These requests have their own throttle of 60 a minute and skip password confirmation and the action's rate limit.

A select with [OptionsFunc or SearchResultsFunc](../../forms/expressions.md#dependent-options), or with `Relationship`, asks the action itself for its options, so the modal of any action can hold one, on a page or in the user menu too. Only a user who may run the action gets them. The run refuses a value that the select doesn't offer. A bulk action's select loads before any record is checked, so it needs `ViewAny` alone.

An input struct has no table, so the panel fails to boot when a modal's field has `Unique`: name the model and column with `UniqueIn`. It refuses a form action in a modal too, since form actions run on a resource's or a schema page's form. A select in it searches its options alone: the boot refuses `CreateOptionForm`, `EditOptionForm` and `TableSelect`, which a resource's form can have. Bulk, queued and user menu actions can't upload files, and neither can a relation manager's.

## Shape the modal

A record modal takes its heading from the action label and record title by default. A plain confirmation uses medium width, and a modal with fields `2xl`. Fields stack when the container is too narrow for their columns.

| Setting | Method | Result |
|---|---|---|
| Heading | `ModalHeading`, `ModalHeadingFunc` | Name the task or include a record value. |
| Description | `ModalDescription`, `ModalDescriptionFunc` | Explain the decision beneath the title. |
| Submit label | `ModalSubmitActionLabel` | Name the result of submitting. |
| Icon and color | `ModalIcon`, `ModalIconColor` | Draw an icon beside the title. |
| Width | `ModalWidth` | Limit the width available to fields. |
| Alignment | `ModalAlignment` | Position heading and footer content. |
| Sticky edges | `StickyModalHeader`, `StickyModalFooter` | Keep either edge visible during scrolling. |
| Outside click | `WithoutClosingByClickingAway` | Ignore clicks outside the dialog. |
| Side sheet | `SlideOver`, `SlideOverPosition` | Choose a sheet and its opening side. |

Closing a changed form follows the panel's `UnsavedChangesAlerts`.

## Fill the input from the record

`ChangeCustomer` takes the current `CustomerID` from the order in [FillFunc](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.FillFunc). The callback receives the request's context, which carries the user, and the order. `ModalHeadingFunc` puts the order number in the question.

::include[../../../go/examples/shop/docs/actions/modals/admin/change_customer.go#actions/modals/2]{meta='title="admin/change_customer.go"'}

The searchable select opens with the current customer. The handler saves the validated choice the user submits. Only a record action can initialize values from a record: an action on no record with `FillFunc` fails to boot.

## Choose a related record

The preceding `Relationship(&in.Customer, "name")` offers the customers that their own resource lets the user list, within its query scope. The panel needs that resource, and the order form plays no part. The input names the relation with a `Customer` field tagged `model:"belongs_to"`, as `models.Order` does. To offer fewer customers in this modal, narrow the query with the select's `QueryFunc`.

For a fixed choice, the following version of `ChangeCustomer` uses `Options` with three explicit IDs and a fixed heading.

::include[../../../go/examples/shop/docs/actions/modals/fixed/change_customer.go#actions/modals/3]{meta='title="admin/change_customer.go"'}

The server checks the submitted value against those options. Keep a fixed list appropriate for every user who can run the action. It doesn't look up the resource's current customer choices.

## Upload files

`AddPhotosInput` holds paths in a `[]string`, so the upload takes several files. It accepts up to eight images in this submission and writes them under `products` on the public disk.

::include[../../../go/examples/shop/docs/actions/modals/admin/add_photos.go#actions/modals/4]{meta='title="admin/add_photos.go"'}

The handler appends the paths to any existing photos. The field limit applies to this batch. Check the combined length in your application if the whole gallery has a limit.

Record, resource and page actions upload through the panel's own upload route. Configure [file storage and retention](../deployment/files.md) and check action access independently of the upload.

## Divide the input into steps

Return one `form.NewWizard` from `Schema` to collect one `PhoneOrderInput` across two screens. `TakePhoneOrder` starts on a customer, asks for the number and total, then collects destination and placement time.

::include[../../../go/examples/shop/docs/actions/modals/admin/take_phone_order.go#actions/modals/5]{meta='title="admin/take_phone_order.go"'}

The server validates the whole submission before creating the order. The success result opens the order editor at the URL of `Orders`, the panel's orders resource, so register `action.NewRecordAction(TakePhoneOrder{Orders: orders})` with the resource value that the panel lists. This example permits every run, so supply your order creation check in `Authorize`.

## Offer another action in the footer

Let staff activate the product as part of restocking. Register `RestockAndActivate` with [ExtraFooterAction](https://pkg.go.dev/halogenhq.dev/halogen/action#RecordAction.ExtraFooterAction) on `Restock`'s record action, as `RestockOrActivate` does. Both actions run on `models.Product` and have their own input types.

::include[../../../go/examples/shop/docs/actions/modals/footer/restock.go#actions/modals/6]{meta='title="admin/restock.go"'}

`Fill` copies the quantity from `RestockInput` into `RestockAndActivateInput`, once the parent's input validates. The second handler updates stock and status together. It runs through the parent endpoint as `restock.restock-and-activate` with its own authorization and validation.

| State when the modal opens | Footer behavior |
|---|---|
| Hidden or denied by default | Omit the button. |
| `DisabledFunc` matches | Disable the button and show its tooltip. |
| Denied with `AuthorizationTooltip` | Disable it and explain the denial. |
| Denied with `AuthorizationNotification` | Show the reason in a toast when chosen. |

The server checks access again on submission.

## See also

- How-to: [Confirm before running](confirmation.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test actions](../testing/actions.md)
