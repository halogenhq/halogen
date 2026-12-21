---
title: React to input on the server
description: Run a server hook when a field changes, and merge the values it sets into the form's unsaved state.
type: how-to
related:
  - forms/form-state
  - forms/repeater
  - forms/field-basics
  - testing/forms
prerequisites:
  - forms/form-state
filament: Live fields
---

Choosing a customer can fill an order's shipping country, which the team can still change. Use a live hook when the change needs a lookup or the signed-in user. Use [expressions](expressions.md) for conditions that the browser can evaluate, or [dependent options](dependent-options.md) to change one select's choices.

## Run a hook when a field changes

Give the customer's relationship select an `AfterStateUpdated` hook. It takes the request's `context.Context` and the form's `*form.State`, and returns an `error`. It reads and sets the other fields by their pointers into the probe that the form's function receives, so it closes over `o`.

::include[../../../go/examples/shop/docs/forms/live-fields/admin/orders.go#forms/live-fields/1]{meta='title="admin/orders.go"'}

`fillShippingCountry` looks the selected key up with `model.Find`. When it finds the customer, it sets `ShippingCountry`. When the key names no customer, it leaves the field alone. The change stays in the form until the user saves, and an error from the hook fails the request. The context carries the signed-in user, which `auth.User[models.User](ctx)` returns.

## Read and change the form

`State.Get` returns the field's value decoded into its column's type, and `false` when the state holds none that the column takes: a value the user may not see, a missing one or one that doesn't decode. A number that the browser holds as text, as an input holds it, decodes into a numeric field. A cleared nullable field gives a nil pointer and `true`. `State.Set` changes a value, and `State.Operation` tells `schema.OperationCreate` from `schema.OperationEdit`.

`SetOptions` replaces a select's options, and `SetHidden`, `SetRequired` and `SetDisabled` change how the page shows a field. The save still applies the fields' own rules, expressions and option sources, so these only narrow what the page offers. For a requirement that the server enforces, set a value that a field's `RequiredWhen` reads.

## Choose when the field sends its state

A field with a hook sends each change. `LiveOnBlur` waits until focus leaves the field, and `LiveDebounced` until the value stops changing for the duration it takes. Here the order's number is trimmed after 500 milliseconds without a keystroke.

::include[../../../go/examples/shop/docs/forms/live-fields/admin/order_number.go#forms/live-fields/2]{meta='title="admin/order_number.go"'}

`Live` puts back the timing of each change. A timing without `AfterStateUpdated` sends nothing.

## Fill an item's fields

Inside a [repeater](repeater.md) or a [builder](builder.md), the hook works on the item's probe. The outer form's function receives an `*models.Order`, and the item's function, which `NewHasManyRepeater(&o.Items).Schema` takes, an `*models.OrderItem`.

::include[../../../go/examples/shop/docs/forms/live-fields/admin/order_items.go#forms/live-fields/3]{meta='title="admin/order_items.go"'}

`fillUnitPrice` reads the selected product and sets that line's price, which the team can still edit. A change at `items.1.product_id` updates `items.1.unit_price` alone. A block's path holds `data`, as in `sections.2.data.title`. The list's own `VisibleFor` and `EditableFor` apply to each of its items.

## Use live fields in pages, relation managers and modals

A [schema page](../../panels/pages.md#schema-pages) with a `SubmitFunc` runs its hooks over its input type. A [relation manager's](../../resources/relation-managers.md) form works on the related model, so an items manager can call `fillUnitPrice` from its own form.

An [action](../actions/index.md)'s modal runs its hooks over the action's input. `ShipWithCarrier` asks for a carrier and a tracking number in `ShipInput`, and choosing UPS sets the number to `1Z` for the user to complete.

::include[../../../go/examples/shop/docs/forms/live-fields/admin/ship_with_carrier.go#forms/live-fields/4]{meta='title="admin/ship_with_carrier.go"'}

List it in the resource's `RecordActions` with `action.NewRecordAction(ShipWithCarrier{})`. `policies.ShipOrder` authorizes it, and its handler sets the status and the shipment time. It doesn't store the carrier or the tracking number.

A dashboard's filters, a record page's form and a schema page without `SubmitFunc` send no state. A field with a hook there stops the boot, with the [error](../reference/boot-forms.md#live-fields-outside-a-form-that-sends-its-state) that names it.

## What the server authorizes

A state request is authorized as the form's save is. The hook reads only the fields that the user may see, and the answer keeps only the changes to fields that they may edit.

| Form | Route | Authorized by |
|---|---|---|
| A resource's create or edit form | `POST {panel}/{resource}/form-state` | The policy's `Create`, or its `Update` of a record in the resource's scope. |
| A nested resource's create or edit form | `POST {panel}/{parent}/{parent_key}/{resource}/form-state` | The parent's view, then the create or the update within the relationship. |
| A schema page's form | `POST {panel}/{page}/form-state` | The page's ability and `SubmitFor`. |
| A relation manager's create or edit form | `POST {panel}/{resource}/{record}/relations/{relation}/form-state` | The manager's create or edit action and the related policy, unless the related record's form is locked. |
| An action's modal | `POST {action's URL}/form-state` | The action's `Authorize`, with the record's policy. |

A denied operation, or a field that the user may see but not edit, answers `403`. A record out of scope, a hidden field or a field without a hook answers `404`. State requests share the panel's Precognition limit of 60 requests a minute for each user.

## How the page keeps edits and answers in step

A later change can overtake an answer. When the user edits a field while a request runs, the page keeps that edit, and an edit to an item keeps its list.

Before a save, the page sends the debounced changes that wait and waits for the answers. A live change during a save waits for the save to end.

## Test a live field

`halogentest.ResourceAt("/admin/orders").FormState` starts from the create form's state, with order number `10264`. The staff member selects a customer, and `AssertSet` checks the country in the answer. `withLiveCustomer` serves the page's orders in place of Shop's own.

::include[../../../go/examples/shop/docs/forms/live-fields/tests/orders_test.go#forms/live-fields/5]{meta='title="tests/orders_test.go"'}

`Record(key)` sends the edit form's state instead. Check what a save writes apart. A schema page's or a relation manager's form takes `ResourceAt` with its URL, an item goes by its path, as `Set("items.1.product_id", product.ID)`, and an action's modal takes `halogentest.ActionFormState` with the action's URL.

## Troubleshooting

Check the access of the field that sends the request, and of each field that the hook reads or changes.

### The hook runs but a field doesn't change

Check the field's `VisibleFor`, `EditableFor`, operations and read-only state. In a list, check the item's index too.

### A present value cannot be read [#get-returns-none-for-a-field-that-has-a-value]

Check that the user may see the field, and that its value decodes into the field's type. A nullable field that the user cleared gives a nil pointer, which is a value: `false` means none.

## See also

- Reference: [Repeater](repeater.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
