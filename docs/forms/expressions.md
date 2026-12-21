---
title: Expressions and live fields
description: React to form values in the browser, fetch dependent choices and transform values before saving.
type: how-to
related:
  - forms/field-basics
  - forms/validation
  - forms/select
  - forms/setters
---

Use an expression when the answer depends on values already in the form. For example, show the shipping date for shipped and delivered orders, but require it only when the order is shipped.

::include[../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/1]{meta='title="src/admin/resources/orders.rs" preview="An order form with #10263, Shipped chosen among the status buttons and a required Shipped at picker holding its November 15 ship date."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/1]{meta='title="admin/orders.go"'}

## Build a condition

Start with :rust[`field` and a typed column]:go[`form.Field` and a probe field pointer]. The browser evaluates the condition as the user edits. The server evaluates it again on submission.

| Option | Rust | Go | Does |
|---|---|---|---|
| Choice | `eq`, `is_in` | `Eq`, `IsIn` | Match a value or a member of a set. |
| Presence | `filled`, `blank` | `Filled`, `Blank` | Check for content. Null, whitespace and empty lists count as blank. |
| Boolean | `is_true` | `IsTrue` | Check that a switch is on. |
| Order | `gt`, `gte`, `lt`, `lte` | `GT`, `GTE`, `LT`, `LTE`, `GTField`, `GTEField`, `LTField`, `LTEField` | Compare numbers or dates with a value or another field. |
| Text | `contains`, `starts_with` | `Contains`, `StartsWith` | Match a substring or prefix. |
| List | `count_gt` | `CountGt` | Check that the list has more than a given number of items. |
| Logic | `and`, `or`, `not` | `And`, `Or`, `Not` | Combine or negate conditions. |

Apply the result with the [field state options](field-basics.md#common-options). A field excluded from submission reads as null. Keeping an expression-hidden value submits it for validation and saving. An operation restriction or policy denial still applies.

<details>
<summary>Combine conditions, disable input and retain hidden values</summary>

::include[../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/2]{meta='preview="An Active status select and Stock input holding 25 above the Featured switch, which is on."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/2]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/3]{meta='preview="A Shipped status select and a Notes textarea without a required mark."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/4]{meta='preview="A Shipped status select above a disabled Shipping country input holding United States."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/5]{meta='title="src/admin/resources/products.rs" preview="Aria Wireless Headphones with Active status, Stock 25 units and the Featured switch on, with no Running low warning."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/6]{meta='title="admin/products.go"'}

</details>

<details>
<summary>Combine operations with conditions or disable the form</summary>

::include[../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/7]{meta='preview="An order’s Edit form with Number 10263 and Customer id Ethan Carter disabled, Shipped status and a Shipped at date of November 15, 2026."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/7]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/8]{meta='preview="A Shipped status select and Shipped at picker on the order’s Edit form."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/8]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/9]{meta='title="admin/orders.go"'}

</details>

## Dependent options [#dependent-options]

Load regions from the country with :rust[`Select::options_with`]:go[`form.Select.OptionsFunc`]. When the country changes, the form reloads choices and clears a selection absent from the results. The server checks the selection against the submitted country. A blank parent offers no options.

::include[../../rust/examples/shop/docs/forms/src/expressions/dependent_options.rs#forms/expressions/dependent-options-1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/dependent-options/admin/customers.go#forms/expressions/dependent-options-1]{meta='title="admin/customers.go"'}

:::rust
Pass one column or a tuple of two to four columns. The async callback receives their typed values in order.
:::

:::go
Pass the callback first and the parent pointers after it. The callback receives the context and the parent values as strings in declaration order.
:::

<details>
<summary>Query subcategories or read several parent fields</summary>

::include[../../rust/examples/shop/docs/forms/src/expressions/dependent_options.rs#forms/expressions/dependent-options-2]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/dependent-options/admin/categories.go#forms/expressions/dependent-options-2]{meta='title="admin/categories.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions/dependent_options.rs#forms/expressions/dependent-options-3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/dependent-options/admin/orders.go#forms/expressions/dependent-options-3]{meta='title="admin/orders.go"'}

</details>

## Live fields [#live-fields]

To fill the shipping country from a customer record, attach :rust[`after_state_updated`]:go[`AfterStateUpdated`] to the customer select. The hook runs on the server without saving. The page ignores a response overtaken by a later change.

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-fields-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/orders.go#forms/expressions/live-fields-1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Timing | `live`, `live_on_blur`, `live_debounced` | `Live`, `LiveOnBlur`, `LiveDebounced` | Send changes immediately, when focus leaves or after a pause. |
| Values | `get`, `set`, `operation` | `Get`, `Set`, `Operation` | Read or set a field and inspect the current operation. |
| Choices | `set_options` | `SetOptions` | Narrow the choices shown. The original source still validates submissions. |
| Presentation | `set_hidden`, `set_disabled`, `set_required` | `SetHidden`, `SetDisabled`, `SetRequired` | Change the page state. Keep enforcement in the field rules. |

Use :rust[`FormState`]:go[`form.State`] in the hook. A hook can read only visible values and set only editable ones. Inside a repeater, update the item whose input changed.

<details>
<summary>Delay a request, fill an item price and update an action modal</summary>

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-fields-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/order_number.go#forms/expressions/live-fields-2]{meta='title="admin/order_number.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-fields-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/order_items.go#forms/expressions/live-fields-3]{meta='title="admin/order_items.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-fields-4]{meta='title="src/admin/actions/ship_with_carrier.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/ship_with_carrier.go#forms/expressions/live-fields-4]{meta='title="admin/ship_with_carrier.go"'}

</details>

<details>
<summary>Check a live change in Shop</summary>

::include[../../rust/examples/shop/docs/forms/tests/samples/expressions.rs#forms/expressions/live-fields-5]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/tests/orders_test.go#forms/expressions/live-fields-5]{meta='title="tests/orders_test.go"'}

</details>

## Transform values [#transforming-values]

Choose the point at which the value should change. For a unique email address, normalize before validation. For a price displayed in a different unit, convert it in both directions.

| Option | Rust | Go | Does |
|---|---|---|---|
| Derivation | `derive_from`, `derive_from_template` | `DeriveFrom`, `DeriveFromTemplate` | Follow a source field or fill `{}` slots from several values until the user edits the target. |
| Cleaning | `strip_characters`, `trim`, `without_trim` | `StripCharacters`, `Trim`, `WithoutTrim` | Remove specified characters before trimming. Keep surrounding whitespace by opting out. |
| Hydration | `after_state_hydrated` | `AfterStateHydrated` | Change the typed value loaded from the record or a Create default. |
| Display | `format_state_with` | `FormatStateFunc` | Convert a stored value to the form's representation. |
| Submission | `dehydrate_state_with` | `DehydrateStateFunc` | Convert cleaned input before validation. |
| Write | `mutate_dehydrated_state_with` | `MutateDehydratedStateFunc` | Change a typed value after validation. |

<details>
<summary>Build a slug or combine two inputs</summary>

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/products.go#forms/expressions/transforming-values-1]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/listing.go#forms/expressions/transforming-values-2]{meta='title="admin/listing.go"'}

</details>

<details>
<summary>Normalize text and convert units before validation or writing</summary>

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/customers.go#forms/expressions/transforming-values-3]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/customers.go#forms/expressions/transforming-values-4]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-5]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/customers.go#forms/expressions/transforming-values-5]{meta='title="admin/customers.go"'}

</details>

<details>
<summary>Adjust the loaded value and format it for display</summary>

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/sku.go#forms/expressions/transforming-values-6]{meta='title="admin/sku.go"'}

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-7]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/parcel.go#forms/expressions/transforming-values-7]{meta='title="admin/parcel.go"'}

</details>
