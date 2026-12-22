---
title: Conditional Fields
description: Show, require or change a field as your team fills in another one.
type: how-to
related:
  - forms/fields
  - forms/validation
  - forms/select
  - reference/method-names
---

## Introduction

Some fields only matter once another one has a certain value. You may show a field depending on the rest of the form using :rust[`visible_when`]:go[`VisibleWhen`]:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/1]{meta='title="src/admin/resources/orders.rs" preview="A Shipped status above the Shipped at picker, which holds November 15, 2026."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/1]{meta='title="admin/orders.go"'}

The picker appears as soon as someone selects "Shipped" or "Delivered", without a request to the server. When the form is saved, the server checks the same condition again. A field that is hidden saves nothing, so an edit keeps the value the record already has.

This page covers three tools. A condition uses the values already in the form. A [live field](#live-fields) asks your server for something the browser doesn't know. You may also [change a value](#transforming-values) as it enters or leaves the form.

## Writing a condition

A condition starts with :rust[`field` and a column of your model]:go[`form.Field` and a pointer to a field of the probe]. You then call a method that tests its value.

### Matching a value

The :rust[`eq`]:go[`Eq`] method matches one value, and :rust[`is_in`]:go[`IsIn`] matches any value of a list, as in the introduction. If the field itself holds several values, such as a multiple select, one of them in the list is enough for :rust[`is_in`]:go[`IsIn`]. The :rust[`eq`]:go[`Eq`] method compares the whole list, in the same order.

For a toggle or a checkbox, use :rust[`is_true`]:go[`IsTrue`].

### Checking if a field is filled

You may check that a field has a value using :rust[`filled`]:go[`Filled`]. For example, a sale only needs an end date once it has a price:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/filled]{meta='title="src/admin/resources/products.rs" preview="A Sale price of 199.00 above a Sale ends at picker holding December 1, 2026."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/filled]{meta='title="admin/products.go"'}

The :rust[`blank`]:go[`Blank`] method checks the opposite. Spaces alone count as blank, and so does an empty list. A zero and a switch that is off count as filled.

### Comparing numbers and dates

You may compare a field with a value or with another field. The methods are :rust[`gt`, `gte`, `lt` and `lte`, and each one takes either of them]:go[`GT`, `GTE`, `LT` and `LTE` for a value, and `GTField`, `GTEField`, `LTField` and `LTEField` for another field]. In this example, the form warns about a sale price that isn't lower than the price:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/compare-fields]{meta='title="src/admin/resources/products.rs" preview="A Price of 249.00 and a Sale price of 259.00 above a warning that the sale price isn’t lower than the price."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/compare-fields]{meta='title="admin/products.go"'}

If either value is missing, the comparison doesn't hold, so an empty sale price shows no warning.

### Checking text

You may check how a text begins using :rust[`starts_with`]:go[`StartsWith`]. Here only audio products, whose codes start with `AUD-`, have a manual:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/text]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/text]{meta='title="admin/products.go"'}

To find the text anywhere in the value, use :rust[`contains`]:go[`Contains`]. Both methods tell capitals from small letters.

### Counting the items of a list

To check whether a list has more than one item, use :rust[`count_gt(1)`]:go[`CountGt(1)`]:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/count-gt]{meta='title="src/admin/resources/customers.rs" preview="New arrivals and Offers checked, above a note that this customer gets several emails a week."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/customers.go#forms/expressions/count-gt]{meta='title="admin/customers.go"'}

### Combining conditions

Use :rust[`and`]:go[`And`] when two conditions must both hold. In this example, the home page only features active products that are in stock:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/2]{meta='title="src/admin/resources/products.rs" preview="An Active status and a Stock of 25 above the Featured switch, which is on."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/2]{meta='title="admin/products.go"'}

Use :rust[`or`]:go[`Or`] when one of them is enough, and :rust[`not`]:go[`Not`] to turn a condition around. Here the form asks for notes on a parcel that leaves the country, and on every gift:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/or-not]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/or-not]{meta='title="admin/orders.go"'}

:::rust
You may also write `!` before a condition instead of calling `not`.
:::

## Showing or hiding a field

The :rust[`visible_when`]:go[`VisibleWhen`] method shows a field while its condition holds, and :rust[`hidden_when`]:go[`HiddenWhen`] hides it. In this example, the end of the sale is hidden until the sale has a price:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/hidden-when]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/hidden-when]{meta='title="admin/products.go"'}

If you call one of these methods twice on a field, the last call replaces the first. To check several things, [combine the conditions](#combining-conditions) in one call.

:::warning
A field can't be shown, hidden or disabled by a condition on itself. Two fields can't depend on each other either. In both cases, the panel doesn't start.
:::

### Showing several fields together

You don't need to repeat a condition on each field. Put the fields in a [group](layout.md#grouping-fields) and set the condition on the group. A [callout](layout.md#showing-a-callout) and the other parts of a layout take conditions too:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/5]{meta='title="src/admin/resources/products.rs" preview="An Active product with a Stock of 4 and Featured on, above a Running low warning."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/5]{meta='title="admin/products.go"'}

If the group is hidden, its fields save nothing and aren't validated. The exception is a field that [keeps its value](#keeping-the-value-of-a-hidden-field).

### Combining a page and a condition

You may limit a field to certain pages and give it a condition as well. Both must allow it. In this example, the shipping date never appears on the create page:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/7]{meta='title="admin/orders.go"'}

The [fields page](fields.md#showing-a-field-on-particular-pages) covers :rust[`hidden_on` and `visible_on`]:go[`HiddenOn` and `VisibleOn`].

### Keeping the value of a hidden field

By default, a hidden field reads as empty in other conditions and isn't saved. The same is true of a disabled field. To validate and save its value anyway, use :rust[`dehydrated_when_hidden`]:go[`DehydratedWhenHidden`]:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/6]{meta='title="admin/products.go"'}

This applies to a field that a condition hides. If the page or a policy hides the field, or if it's disabled, its value still isn't saved.

## Requiring or disabling a field

You may require a value while a condition holds using :rust[`required_when`]:go[`RequiredWhen`]. In this example, your team must say why an order was cancelled:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/3]{meta='title="src/admin/resources/orders.rs" preview="A Cancelled status above a required Notes textarea saying the customer ordered it twice."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/3]{meta='title="admin/orders.go"'}

If the condition only compares one field with one value, :rust[`required_if`]:go[`RequiredIf`] is shorter. See [validation](validation.md#validation-rules) for it and similar rules. If you use both on one field, call :rust[`required_when`]:go[`RequiredWhen`] first. It replaces the conditions set before it, while the shorter methods add to them.

To keep a value as it is, use :rust[`disabled_when`]:go[`DisabledWhen`]. Here the shipping method can't change once the parcel has left:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/disabled-when]{meta='title="src/admin/resources/orders.rs" preview="A Shipped status above a disabled Shipping method holding Express."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/disabled-when]{meta='title="admin/orders.go"'}

The server ignores a value sent for a disabled field, so the record keeps its own. On the create page, the column uses its default. If the column must have a value and has no default, set it in a [hook](../resources/lifecycle-hooks.md).

### Locking the whole form

You may also call :rust[`disabled_when`]:go[`DisabledWhen`] on the form. In this example, nobody can edit an order that was delivered or cancelled:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/9]{meta='title="admin/orders.go"'}

This condition reads the saved record rather than what someone types, and only on the edit page. While it holds, the page has no Save button and the server refuses an update. If you'd like to give a reason, lock the form [from the resource](../resources/editing-records.md) instead.

## Options that depend on another field [#dependent-options]

A select may load its options from the value of another field. The [select page](select.md#options-that-depend-on-another-field) shows how to do this with :rust[`options_with`]:go[`OptionsFunc`]. If the options are records, your function may query them. This one returns the categories under another category:

::include[../../rust/examples/shop/docs/forms/src/expressions/dependent_options.rs#forms/expressions/dependent-options-2]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/dependent-options/admin/categories.go#forms/expressions/dependent-options-2]{meta='title="admin/categories.go"'}

Halogen loads the options again when the parent field changes, and clears a choice that isn't among them. If the parent is empty, it doesn't call your function and offers nothing. When the form is saved, the server checks that the choice belongs to the parent.

You may depend on several fields. :rust[Pass a tuple of up to four columns, and your function receives a tuple of their values.]:go[Pass them after the function, which receives their values as strings in the same order.]

## Asking the server for a value [#live-fields]

A condition can't look something up in your database. For that, pass a function to :rust[`after_state_updated`]:go[`AfterStateUpdated`], which runs on the server each time someone changes the field. In this example, choosing a customer fills in the country they live in:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-fields-1]{meta='title="src/admin/resources/orders.rs" preview="Ethan Carter chosen as the Customer, with United States filled in below as the Shipping country."'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/orders.go#forms/expressions/live-fields-1]{meta='title="admin/orders.go"'}

Your function receives the form as it is on the screen. Read a field with :rust[`get`]:go[`Get`] and change one with :rust[`set`]:go[`Set`]. Nothing is saved until someone submits the form, and they may still change what you filled in.

Your function can read the fields the user may see and change the ones they may edit. If someone changes the field again before the answer arrives, Halogen ignores the first answer.

### Choosing when the request is sent

By default, the form sends a request at each change, as :rust[`live`]:go[`Live`] does. For a text input, this means one for every character. You may wait until someone stops typing using :rust[`live_debounced`]:go[`LiveDebounced`]:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-fields-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/order_number.go#forms/expressions/live-fields-2]{meta='title="admin/order_number.go"'}

Or, use :rust[`live_on_blur`]:go[`LiveOnBlur`] to send it when they leave the field, as in the next example.

### Changing how a field appears

Your function may also change other fields on the page. In this example, a parcel that leaves the country has fewer options:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-state]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/shipping.go#forms/expressions/live-state]{meta='title="admin/shipping.go"'}

- :rust[`set_options`]:go[`SetOptions`] replaces the options that a select shows.:go[ Pass each one as a `schema.SelectOption`.]
- :rust[`set_hidden`]:go[`SetHidden`] hides a field.
- :rust[`set_disabled`]:go[`SetDisabled`] disables a field.
- :rust[`set_required`]:go[`SetRequired`] adds the asterisk.

Pass `false` to the last three to undo an earlier call. The field's own conditions still apply, so this can't show a field that :rust[`visible_when`]:go[`VisibleWhen`] hides.

If the create and edit pages should behave differently, call :rust[`operation`]:go[`Operation`] to find out which one is open.

:::warning
These four methods only change the page. When the form is saved, Halogen checks the field's own options, rules and conditions. If a value must be refused, also add a condition or a [rule](validation.md) to the field.
:::

### Filling a field in a repeater

Inside a [repeater](repeater.md), your function receives the item that changed. Here each line of an order starts at the price of its product:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-fields-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/order_items.go#forms/expressions/live-fields-3]{meta='title="admin/order_items.go"'}

### Filling a field in an action

Live fields work in the form of an [action](../actions/modals.md) too. In this example, choosing UPS starts the tracking number with `1Z`:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-fields-4]{meta='title="src/admin/actions/ship_with_carrier.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/ship_with_carrier.go#forms/expressions/live-fields-4]{meta='title="admin/ship_with_carrier.go"'}

### Testing a live field

You may test the function without a browser. Set a value and check what the form fills in:

::include[../../rust/examples/shop/docs/forms/tests/samples/expressions.rs#forms/expressions/live-fields-5]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/tests/orders_test.go#forms/expressions/live-fields-5]{meta='title="tests/orders_test.go"'}

## Changing a value before or after the form [#transforming-values]

Sometimes the form should show or save a value in another way than someone typed it. By default, Halogen trims the text of every field except a password, and you may [turn that off](text-input.md#cleaning-text-before-validation). A text input may also remove characters, which happens before trimming. It may [follow another field](text-input.md#filling-one-field-from-another) until someone edits it. For anything else, use one of these methods.

### Before validation

Use :rust[`dehydrate_state_with`]:go[`DehydrateStateFunc`] when the rules should check the changed value. This example converts the email address to lowercase before checking whether another customer uses it:

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/customers.go#forms/expressions/transforming-values-4]{meta='title="admin/customers.go"'}

The value isn't validated yet, so your function receives it as :rust[JSON]:go[`any`] and should return what it doesn't recognize. :go[This method isn't available on a field that holds a list or a relationship.]

### After validation

Use :rust[`mutate_dehydrated_state_with`]:go[`MutateDehydratedStateFunc`] to change a valid value just before it's saved. It receives the type of the column. Here a name keeps one space between its words:

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-5]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/customers.go#forms/expressions/transforming-values-5]{meta='title="admin/customers.go"'}

### When the form opens

Use :rust[`after_state_hydrated`]:go[`AfterStateHydrated`] to change the saved value before the page shows it. It also receives the type of the column, and it runs on the default of a create form:

::include[../../rust/examples/shop/docs/forms/src/index/form_state.rs#forms/index/form-state-1]{meta='title="src/admin/resources/products.rs" preview="A SKU input displaying AUD-1001 in capitals."'}

::include[../../go/examples/shop/docs/forms/index/form-state/admin/products.go#forms/index/form-state-1]{meta='title="admin/products.go"'}

:::rust
Your function must take and return the type of the column, or the panel doesn't start. The same is true of `mutate_dehydrated_state_with`.
:::

:::go
Your function must take and return the type of the column, or the panel doesn't start. The same is true of `MutateDehydratedStateFunc`.
:::

### Showing another unit

If the form shows a value in another unit, convert it both ways. The :rust[`format_state_with`]:go[`FormatStateFunc`] method converts the saved value for the page, and :rust[`dehydrate_state_with`]:go[`DehydrateStateFunc`] turns it back. This form shows kilograms and saves grams:

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-7]{meta='title="src/admin/resources/parcels.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/parcel.go#forms/expressions/transforming-values-7]{meta='title="admin/parcel.go"'}

If a field also uses :rust[`after_state_hydrated`]:go[`AfterStateHydrated`], that function runs first. You may call each of these methods more than once, and the functions run in order.

## Available methods

These methods build a condition:

| Option | Rust | Go | Does |
|---|---|---|---|
| Field | `field` | `form.Field` | Start a condition with a field. |
| Value | `eq`, `is_in`, `is_true` | `Eq`, `IsIn`, `IsTrue` | Match a value, one of a list or a switch that is on. |
| Presence | `filled`, `blank` | `Filled`, `Blank` | Check that there is a value, or none. |
| Comparison | `gt`, `gte`, `lt`, `lte` | `GT`, `GTE`, `LT`, `LTE` | Compare with a value. |
| Two fields | The same, with `field` | `GTField`, `GTEField`, `LTField`, `LTEField` | Compare with another field. |
| Text | `starts_with`, `contains` | `StartsWith`, `Contains` | Find a text at the start or anywhere. |
| List | `count_gt` | `CountGt` | Check that a list has more items than a number. |
| Logic | `and`, `or`, `not` | `And`, `Or`, `Not` | Combine conditions or turn one around. |

These methods use a condition or change a value:

| Option | Rust | Go | Does |
|---|---|---|---|
| Visibility | `visible_when`, `hidden_when` | `VisibleWhen`, `HiddenWhen` | Show or hide a field or a layout. |
| Hidden value | `dehydrated_when_hidden` | `DehydratedWhenHidden` | Save a field that a condition hides. |
| Required | `required_when` | `RequiredWhen` | Require a value. |
| Disabled | `disabled_when` | `DisabledWhen` | Disable a field, or lock the form. |
| Before validation | `dehydrate_state_with` | `DehydrateStateFunc` | Change what the rules check. |
| After validation | `mutate_dehydrated_state_with` | `MutateDehydratedStateFunc` | Change what is saved. |
| On opening | `after_state_hydrated` | `AfterStateHydrated` | Change the saved value first. |
| Display | `format_state_with` | `FormatStateFunc` | Convert the saved value for the page. |

These methods belong to a live field and the form its function receives:

| Option | Rust | Go | Does |
|---|---|---|---|
| Function | `after_state_updated` | `AfterStateUpdated` | Run on the server when the field changes. |
| Timing | `live`, `live_on_blur`, `live_debounced` | `Live`, `LiveOnBlur`, `LiveDebounced` | Send at each change, on leaving or after a pause. |
| Values | `get`, `set` | `Get`, `Set` | Read or change a field. |
| Appearance | `set_options`, `set_hidden`, `set_disabled`, `set_required` | `SetOptions`, `SetHidden`, `SetDisabled`, `SetRequired` | Change a field on the page. |
| Page | `operation` | `Operation` | Tell the create page from the edit page. |
