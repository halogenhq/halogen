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
roadmap: [P7]
---

Choosing a customer can fill an order's shipping country while leaving the team free to change it. Use a live hook when you need a lookup or the signed-in user. Use [expressions](expressions.md) for local conditions or [dependent options](dependent-options.md) to change one select's choices.

## Run a hook when a field changes

Register `fill_shipping_country` with `after_state_updated` on the customer relationship select. The async function takes `&mut FormState<Order>` and `&User` and returns `laravel::Result<()>`.

::include[../../../rust/examples/shop/docs/forms/src/live_fields.rs#forms/live-fields/1]{meta='title="src/admin/resources/orders.rs"'}

The hook looks up the selected ID with `Customer::find`. If it finds a customer, it sets `Order::shipping_country`. Otherwise it leaves the field alone. The change stays in the form until the user saves.

## Read and change the form

`FormState::get` returns the column's decoded value inside an `Option`. Missing and undecodable values give `None`. A cleared nullable field gives `Some(None)`. Use `set` to change a typed value and `operation` to distinguish Create and Edit.

`set_options` returns a result because it encodes choices for the browser. `set_hidden`, `set_required` and `set_disabled` adjust the controls. The save still applies the declared rules and option sources. For a requirement the server enforces, set a value that `required_when` reads.

## Choose when the field sends its state

A field with a hook sends each change by default. Use `live_on_blur` to wait for focus to leave or `live_debounced` to wait for a pause. Here `normalize_number` trims the order number after 500 milliseconds of inactivity.

::include[../../../rust/examples/shop/docs/forms/src/live_fields.rs#forms/live-fields/2]{meta='title="src/admin/resources/orders.rs"'}

`live` restores the per-change timing. A timing setting alone sends nothing.

## Fill an item's fields

Inside a [repeater](repeater.md) or [builder](builder.md), type the state for the item. The outer form holds an `Order`. The closure passed to `Repeater::has_many(Order::items).schema` builds a `Form<OrderItem>`.

::include[../../../rust/examples/shop/docs/forms/src/live_fields.rs#forms/live-fields/3]{meta='title="src/admin/resources/orders.rs"'}

`fill_unit_price` reads the selected product and sets that line's price. The team can still edit it. A change at `items.1.product_id` updates `items.1.unit_price` alone. A builder path includes `data`, as in `sections.2.data.title`. The list's access restrictions apply to each item.

## Use live fields in pages, relation managers and modals

A [schema page](../pages/schema-pages.md) with `submit` uses its input type for the state. A [relation manager](../resources/relation-managers.md) uses the related model, so an items manager can reuse `fill_unit_price`.

The [action](../actions/index.md) example implements `Action<OrderResource>` for `ShipWithCarrier`. Its modal uses `ShipInput` for the carrier and tracking number. Selecting UPS sets the number to `1Z` for the user to complete.

::include[../../../rust/examples/shop/samples/roadmap/forms/live-fields.rs#forms/live-fields/4]{meta='title="src/admin/actions/ship_with_carrier.rs"'}

`OrderPolicy::ship` authorizes the action. Its handler updates the status and shipment time. It doesn't store the carrier or tracking number.

Dashboard filters, record pages and schema pages without `submit` can't send live state. The [boot error](../reference/boot-forms.md#live-fields-outside-a-form-that-sends-its-state) names the affected fields.

## What the server authorizes

A state request uses the form's save authorization. The hook sees only visible fields and can return changes only for editable fields.

| Form | Route | Authorized by |
|---|---|---|
| A resource's create or edit form | `POST {panel}/{resource}/form-state` | The resource's create or scoped update ability. |
| A nested resource's create or edit form | `POST {panel}/{parent}/{parent_key}/{resource}/form-state` | The parent's view ability, then create or update within the relation. |
| A schema page's form | `POST {panel}/{page}/form-state` | The page's authorize and authorize_submit checks. |
| A relation manager's create or edit form | `POST {panel}/{resource}/{record}/relations/{relation}/form-state` | The manager's create or edit action and related policy, subject to the record lock. |
| An action's modal | `POST {action's URL}/form-state` | The action's authorization and record policy. |

A denied operation or non-editable trigger returns `403`. An out-of-scope record, a hidden field or a field without a hook returns `404`. State requests share the panel's Precognition limit of 60 requests per user per minute.

## How the page keeps edits and answers in step

A later change can supersede a response. If the user edits a field while a request runs, the browser preserves that edit. Editing an item protects the list too.

Before saving, the browser sends pending debounced changes and waits for outstanding responses. A live change during a save waits for the save to finish.

## Test a live field

Register the customer hook on the `OrderResource` your test imports. `form_state` starts with order number `10264` on Create. The staff user selects a customer, and `assert_set` checks the country in the response.

::include[../../../rust/examples/shop/docs/forms/tests/samples/live_fields.rs#forms/live-fields/5]{meta='title="tests/orders.rs"'}

Add `record(key)` to exercise Edit. Check persistence separately. For a page, relation manager or list item, post the field path and JSON state to its form route.

## Troubleshooting

Check access on the field that triggers the request and on each field the hook reads or changes.

### The hook runs but a field doesn't change

Inspect `visible_for`, `editable_for`, operation restrictions and read-only state. For a list, verify the item's index too.

### A present value cannot be read [#get-returns-none-for-a-field-that-has-a-value]

Verify that the user can see the value and that it decodes as the column type. Distinguish a missing value from a nullable value the user cleared.

## See also

- Reference: [Repeater](repeater.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
