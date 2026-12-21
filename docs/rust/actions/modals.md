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

Give `RestockInput` an `i32` quantity and derive `Input`, `Serialize` and `Deserialize`. Bind `TextInput` to `RestockInput::quantity` in `ActionDefinition<Product, RestockInput>`.

::include[../../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/1]{meta='title="src/admin/actions/restock.rs" preview="A Restock modal over the page of Pulse Sport Earbuds, with a Units received field measured in units and Add to stock and Cancel buttons."'}

**Add to stock** accepts 1 through 10,000 units. The server checks `ProductPolicy::update`, validates the fields and decodes the submitted input before calling `handle`. An invalid quantity keeps the modal open with the field error. For an action with no fields, use `Input = ()`.

## Choose fields the modal supports [#know-what-a-modals-fields-can-do]

You can use layouts, [expressions](../../forms/expressions.md), [live hooks](../../forms/expressions.md#live-fields) and every kind of select. Precognition checks the named fields without running the handler. Valid input returns `204`. These requests have their own throttle and skip password confirmation and the action counter.

A [dependent](../../forms/expressions.md#dependent-options), searched or relationship select asks the action itself for its options, so the modal of any action can hold one, on a page or in the user menu too. Only a user who may run the action gets them. The run refuses a value that the select doesn't offer. A bulk action's select loads before any record is checked, so it needs `view_any` alone.

An input struct has no table for database uniqueness rules. Form actions need the unsaved resource form, so they can't run inside the modal. A select in it searches its options alone: the boot refuses `create_option_form`, `edit_option_form` and `table_select`, which a resource's form can have. Bulk and user menu actions can't upload files.

## Shape the modal

A record modal takes its heading from the action label and record title by default. A plain confirmation uses medium width. Fields stack when the container is too narrow for their columns.

| Setting | Method | Result |
|---|---|---|
| Heading | `modal_heading`, `modal_heading_with` | Name the task or include a record value. |
| Description | `modal_description`, `modal_description_with` | Explain the decision beneath the title. |
| Submit label | `modal_submit_action_label` | Name the result of submitting. |
| Icon and color | `modal_icon`, `modal_icon_color` | Draw an icon beside the title. |
| Width | `modal_width` | Limit the width available to fields. |
| Alignment | `modal_alignment` | Position heading and footer content. |
| Sticky edges | `sticky_modal_header`, `sticky_modal_footer` | Keep either edge visible during scrolling. |
| Outside click | `without_closing_by_clicking_away` | Ignore clicks outside the dialog. |
| Side sheet | `slide_over`, `slide_over_position` | Choose a sheet and its opening side. |

Closing a changed form follows the panel's unsaved-changes setting.

## Fill the input from the record

`ChangeCustomer` takes the current `customer_id` from the order in `fill_with`. The callback receives both order and user. `modal_heading_with` puts the order number in the question.

::include[../../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/2]{meta='title="src/admin/actions/change_customer.rs"'}

The searchable select opens with the current customer. The handler saves the validated choice the user submits. Only a record action can initialize values from a record.

## Choose a related record

The preceding `Select::relationship` offers the customers that their own resource lets the user list, within its query scope. The panel needs that resource, and the order form plays no part. To offer fewer customers in this modal, narrow the query with [`query_with`](../../forms/relationship-select.md#limit-the-choices).

For a fixed choice, the following version of `ChangeCustomer` uses `Select::new` with three explicit IDs and a fixed heading.

::include[../../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/3]{meta='title="src/admin/actions/change_customer.rs" preview="A Move order modal with an empty required Customer select and Change customer and Cancel buttons."'}

The server checks the submitted value against those options. Keep a fixed list appropriate for every user who can run the action. It doesn't look up the resource's current customer choices.

## Upload files

`AddPhotosInput` holds paths in `Json<Vec<String>>`. The upload accepts up to eight images in this submission and writes them under `products` on the public disk.

::include[../../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/4]{meta='title="src/admin/actions/add_photos.rs" preview="An Add photos modal for Pulse Sport Earbuds with a drop zone that takes up to 8 files, and Add photos and Cancel buttons."'}

The handler appends the paths to any existing photos. The field limit applies to this batch. Check the combined length in your application if the whole gallery has a limit.

Record, resource and page actions have their own upload routes. Configure [file storage and retention](../deployment/files.md) and check action access independently of the upload.

## Divide the input into steps

Use `steps` to collect one `PhoneOrderInput` across two screens. `TakePhoneOrder` starts on a customer, asks for the number and total, then collects destination and placement time.

::include[../../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/5]{meta='title="src/admin/actions/take_phone_order.rs" preview="The first of two steps of a Take phone order modal for Poppy Turner, with Number and Total fields and Next and Cancel buttons."'}

Choose either `schema` or `steps` for the definition. The server validates the whole submission before creating the order. The success result opens the order editor. This example permits every run, so supply your order creation check in `authorize`.

## Offer another action in the footer

Let staff activate the product as part of restocking. Register `RestockAndActivate` with `extra_footer_action` on `Restock`. Both actions use `ProductResource` and have their own input types.

::include[../../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/6]{meta='title="src/admin/actions/restock_and_activate.rs" preview="A Restock modal for Pulse Sport Earbuds with a required Units received field and Add to stock, Restock and activate and Cancel buttons."'}

`FooterAction<RestockInput>::fill` copies the quantity into `RestockAndActivateInput`. The second handler updates stock and status together. It runs through the parent endpoint as `restock.restock-and-activate` with its own authorization and validation.

| State when the modal opens | Footer behavior |
|---|---|
| Hidden or denied by default | Omit the button. |
| `disabled_with` matches | Disable the button and show its tooltip. |
| Denied with `authorization_tooltip` | Disable it and explain the denial. |
| Denied with `authorization_notification` | Show the reason in a toast when chosen. |

The server checks access again on submission.

## See also

- How-to: [Confirm before running](confirmation.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test actions](../testing/actions.md)
