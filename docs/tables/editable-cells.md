---
title: Editable cells
description: Edit a single value in a row using a switch, checkbox, select or text input.
type: reference
related:
  - tables/column-basics
  - tables/filters
  - resources/list-page
---

An editable cell saves one value through the resource’s form field for that column.

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells.rs#tables/editable-cells/1]{meta='title="src/admin/resources/products.rs" preview="A list of products with a stock input followed by units, a status select on Active, and a Featured switch with an amber star when on."'}

::include[../../go/examples/shop/docs/tables/editable-cells/admin/products.go#tables/editable-cells/1]{meta='title="admin/products.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Save first | `without_optimistic` | `WithoutOptimistic` | Wait for the server to save before displaying the change. |
| Disabled cells | `disabled_with` | `DisabledFunc` | Show the value but refuse changes on records that match. |

Use [Column basics](column-basics.md) for headings, visibility and width.

### Keep the form and the cell together

Declare the matching form field even if the team usually edits from the list. Put validation rules there. The server checks the record’s :rust[`update`]:go[`Update`] ability, the field rules and the row version. An optimistic edit rolls back on failure.

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells.rs#tables/editable-cells/3]

::include[../../go/examples/shop/docs/tables/editable-cells/admin/products.go#tables/editable-cells/3]{meta='title="admin/products.go"'}

The disabled check runs when the server reads a row and again on a write. A disabled cell rejects a write with `403`.

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells.rs#tables/editable-cells/4]

::include[../../go/examples/shop/docs/tables/editable-cells/admin/products.go#tables/editable-cells/4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/tests/samples/editable_cells.rs#tables/editable-cells/5]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/tables/editable-cells/tests/products_test.go#tables/editable-cells/5]{meta='title="tests/products_test.go"'}

## ToggleColumn [#toggle-column]

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/toggle_column.rs#tables/editable-cells/toggle-column-1]{meta='title="src/admin/resources/products.rs" preview="A list of products with an On the home page column of toggles, the first one switched on."'}

::include[../../go/examples/shop/docs/tables/editable-cells/toggle-column/admin/products.go#tables/editable-cells/toggle-column-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Switch icons | `on_icon`, `off_icon` | `OnIcon`, `OffIcon` | Give each state its own icon. |
| Switch colors | `on_color`, `off_color` | `OnColor`, `OffColor` | Replace primary for on or gray for off. |

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/toggle_column.rs#tables/editable-cells/toggle-column-4]{meta='preview="A Featured column of switches, the headphones’ on with an amber star and the earbuds’ off with a crossed-out eye."'}

::include[../../go/examples/shop/docs/tables/editable-cells/toggle-column/admin/products.go#tables/editable-cells/toggle-column-4]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/toggle_column.rs#tables/editable-cells/toggle-column-5]

::include[../../go/examples/shop/docs/tables/editable-cells/toggle-column/admin/products.go#tables/editable-cells/toggle-column-5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/toggle_column.rs#tables/editable-cells/toggle-column-6]

::include[../../go/examples/shop/docs/tables/editable-cells/toggle-column/admin/products.go#tables/editable-cells/toggle-column-6]{meta='title="admin/products.go"'}

## CheckboxColumn [#checkbox-column]

Use a checkbox for a boolean that needs no state-specific icons or colors. It writes the field when checked or cleared.

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/checkbox_column.rs#tables/editable-cells/checkbox-column-1]{meta='title="src/admin/resources/products.rs" preview="A list of products with a Featured column of checkboxes, the first one checked."'}

::include[../../go/examples/shop/docs/tables/editable-cells/checkbox-column/admin/products.go#tables/editable-cells/checkbox-column-1]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/checkbox_column.rs#tables/editable-cells/checkbox-column-3]

::include[../../go/examples/shop/docs/tables/editable-cells/checkbox-column/admin/products.go#tables/editable-cells/checkbox-column-3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/checkbox_column.rs#tables/editable-cells/checkbox-column-4]

::include[../../go/examples/shop/docs/tables/editable-cells/checkbox-column/admin/products.go#tables/editable-cells/checkbox-column-4]{meta='title="admin/products.go"'}

## SelectColumn [#select-column]

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/select_column.rs#tables/editable-cells/select-column-1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders with a status select in each row, on Shipped, Processing and Pending."'}

::include[../../go/examples/shop/docs/tables/editable-cells/select-column/admin/orders.go#tables/editable-cells/select-column-1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Choices | `options`, `enum_options` | `Options`, `EnumOptions` | Supply value and label pairs or the options of an enum. |
| Unavailable values | `disabled_options_with` | `DisabledOptionsFunc` | Show choices that the server refuses to save. |
| Relationship | `SelectColumn::relationship` | `Relationship` | Choose a related record by title and store its key. |
| Option search | `searchable_options` | `SearchableOptions` | Filter the choices as the user types. |
| Empty choice | `placeholder`, `without_selectable_placeholder` | `Placeholder`, `WithoutSelectablePlaceholder` | Set the prompt or prevent clearing a nullable value. |

### Limit the transitions

Disable an option to rule out a destination. Disable the entire cell to freeze a shipped order.

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/select_column.rs#tables/editable-cells/select-column-4]{meta='preview="A Status column of selects with the sample’s own labels: On its way, Packing and Waiting for payment."'}

::include[../../go/examples/shop/docs/tables/editable-cells/select-column/admin/orders.go#tables/editable-cells/select-column-4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/select_column.rs#tables/editable-cells/select-column-5]

::include[../../go/examples/shop/docs/tables/editable-cells/select-column/admin/orders.go#tables/editable-cells/select-column-5]{meta='title="admin/orders.go"'}

### Choose a related record

Register the related resource in the same panel. The choices respect its scope and require :rust[`view_any`]:go[`ViewAny`]. Use a matching relationship select on the form. Its :rust[`query_with`]:go[`QueryFunc`] can restrict the records a write accepts. Keep fixed and disabled choices off a relationship column.

:::rust
Pass the foreign key and the related model’s title column to `SelectColumn::relationship`.
:::

:::go
Start with the foreign key. Pass a pointer to the belongs-to relationship and the title column’s name to `Relationship`.
:::

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/select_column.rs#tables/editable-cells/select-column-7]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/editable-cells/select-column/admin/orders.go#tables/editable-cells/select-column-7]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/select_column.rs#tables/editable-cells/select-column-9]

::include[../../go/examples/shop/docs/tables/editable-cells/select-column/admin/orders.go#tables/editable-cells/select-column-9]{meta='title="admin/orders.go"'}

## TextInputColumn [#text-input-column]

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-1]{meta='title="src/admin/resources/products.rs" preview="A list of products with a stock input in each row, followed by units."'}

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/products.go#tables/editable-cells/text-input-column-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Input | `email`, `input_mode` | `Email`, `InputMode` | Ask for an email address or a particular keyboard. |
| Number step | `step` | `Step` | Set the interval for the number input’s arrows. |
| Empty input | `placeholder` | `Placeholder` | Show a prompt while the input is empty. |
| Units | `prefix`, `suffix` | `Prefix`, `Suffix` | Put text beside the input without saving it. |
| Icons | `prefix_icon`, `suffix_icon`, `prefix_icon_color`, `suffix_icon_color` | `PrefixIcon`, `SuffixIcon`, `PrefixIconColor`, `SuffixIconColor` | Add and color an icon at either end. |

### Match the keyboard to the value

The input controls what the browser offers. Use the form’s email rule to check the address on the server.

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-4]

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/customers.go#tables/editable-cells/text-input-column-4]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-5]{meta='preview="A Phone column of inputs, one holding +1 415 555 0142 and the other empty with No phone as its placeholder."'}

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/customers.go#tables/editable-cells/text-input-column-5]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-6]

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/products.go#tables/editable-cells/text-input-column-6]{meta='title="admin/products.go"'}

### Show units and context

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-7]{meta='preview="A Price column of inputs with a $ prefix, holding 249.00 and 129.00."'}

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/products.go#tables/editable-cells/text-input-column-7]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-8]{meta='preview="An Email column of inputs holding both customers’ addresses, each ending in a gray mail icon."'}

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/customers.go#tables/editable-cells/text-input-column-8]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-9]

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/products.go#tables/editable-cells/text-input-column-9]{meta='title="admin/products.go"'}
