---
title: React to input on the server
description: Run a server hook when a field changes, and merge what it sets into the form's unsaved values.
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

Register `fill_shipping_country` with `after_state_updated` on the customer's relationship select. The async function takes `&mut FormState<Order>` and `&User`, and returns `laravel::Result<()>`.

::include[../../../rust/examples/shop/docs/forms/src/live_fields.rs#forms/live-fields/1]{meta='title="src/admin/resources/orders.rs"'}

The hook looks the selected ID up with `Customer::find`. When it finds the customer, it sets `Order::shipping_country`. Otherwise it leaves the field alone. The change stays in the form until the user saves, and an error from the hook fails the request.

## Read and change the form

`FormState::get` returns the column's decoded value inside an `Option`. A missing value, one that doesn't decode and one that the user may not see give `None`. A cleared nullable field gives `Some(None)`. `set` changes a value with the column's type, and `operation` tells Create from Edit.

`set_options` replaces a select's options, and returns a result because it encodes them for the browser. `set_hidden`, `set_required` and `set_disabled` change how the page shows a field. The save still applies the declared rules and option sources. For a requirement that the server enforces, set a value that a field's `required_when` reads.

## Choose when the field sends its state

A field with a hook sends each change. `live_on_blur` waits until focus leaves the field, and `live_debounced` until the value stops changing for the duration it takes. Here `normalize_number` trims the order's number after 500 milliseconds without a keystroke.

::include[../../../rust/examples/shop/docs/forms/src/live_fields.rs#forms/live-fields/2]{meta='title="src/admin/resources/orders.rs"'}

`live` puts back the timing of each change. A timing without `after_state_updated` sends nothing.

## Fill an item's fields

Inside a [repeater](repeater.md) or a [builder](builder.md), the hook's state is the item's. The outer form holds an `Order`, and the closure that `Repeater::has_many(Order::items).schema` takes builds a `Form<OrderItem>`.

::include[../../../rust/examples/shop/docs/forms/src/live_fields.rs#forms/live-fields/3]{meta='title="src/admin/resources/orders.rs"'}

`fill_unit_price` reads the selected product and sets that line's price, which the team can still edit. A change at `items.1.product_id` updates `items.1.unit_price` alone. A block's path holds `data`, as in `sections.2.data.title`. The list's own access restrictions apply to each of its items.

## Use live fields in pages, relation managers and modals

A [schema page](../../panels/pages.md#schema-pages) with `submit` runs its hooks over its input type. A [relation manager's](../resources/relation-managers.md) form works on the related model, so an items manager can reuse `fill_unit_price`.

An [action](../../actions/index.md)'s modal runs its hooks over the action's input. `ShipWithCarrier` asks for a carrier and a tracking number in `ShipInput`, and choosing UPS sets the number to `1Z` for the user to complete.

::include[../../../rust/examples/shop/docs/forms/src/live_fields.rs#forms/live-fields/4]{meta='title="src/admin/actions/ship_with_carrier.rs"'}

List it in the resource's `record_actions` with `add::<ShipWithCarrier>()`. `OrderPolicy::ship` authorizes it, and its handler sets the status and the shipment time. It doesn't store the carrier or the tracking number.

A dashboard's filters, a record page's form and a schema page without `submit` send no state. A field with a hook there stops the boot, with the [error](../reference/boot-forms.md#live-fields-outside-a-form-that-sends-its-state) that names it.

## What the server authorizes

A state request is authorized as the form's save is. The hook reads only the fields that the user may see, and the answer keeps only the changes to fields that they may edit.

| Form | Route | Authorized by |
|---|---|---|
| A resource's create or edit form | `POST {panel}/{resource}/form-state` | The policy's `create`, or its `update` of a record in the resource's scope. |
| A nested resource's create or edit form | `POST {panel}/{parent}/{parent_key}/{resource}/form-state` | The parent's view, then the create or the update within the relationship. |
| A schema page's form | `POST {panel}/{page}/form-state` | The page's `authorize` and `authorize_submit`. |
| A relation manager's create or edit form | `POST {panel}/{resource}/{record}/relations/{relation}/form-state` | The manager's create or edit action and the related policy, unless the related record's form is locked. |
| An action's modal | `POST {action's URL}/form-state` | The action's `authorize`, on the record it runs on. A bulk action's request names no record, so it needs the policy's `view_any` alone. |

A denied operation, or a field that the user may see but not edit, answers `403`. A record out of scope, a hidden field or a field without a hook answers `404`. State requests share the panel's Precognition limit of 60 requests a minute for each user.

## How the page keeps edits and answers in step

A later change can overtake an answer. When the user edits a field while a request runs, the page keeps that edit, and an edit to an item keeps its list.

Before a save, the page sends the debounced changes that wait and waits for the answers. A live change during a save waits for the save to end.

## Test a live field

`form_state::<OrderResource>` starts from the create form's state, with order number `10264`. The staff user selects a customer, and `assert_set` checks the country in the answer. `with_live_customer` serves the page's orders in place of Shop's own.

::include[../../../rust/examples/shop/docs/forms/tests/samples/live_fields.rs#forms/live-fields/5]{meta='title="tests/orders.rs"'}

`record(key)` sends the edit form's state instead. Check what a save writes apart. [Test forms](../testing/forms.md#change-a-live-field) has the helper for a schema page, a relation manager, an item and an action's modal.

## Troubleshooting

Check the access of the field that sends the request, and of each field that the hook reads or changes.

### The hook runs but a field doesn't change

Check the field's `visible_for`, `editable_for`, operations and read-only state. In a list, check the item's index too.

### A present value cannot be read [#get-returns-none-for-a-field-that-has-a-value]

Check that the user may see the field, and that its value decodes as the column's type. A nullable field that the user cleared gives `Some(None)`, which is a value: `None` means none.

## See also

- Reference: [Repeater](repeater.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
