---
title: Editable Columns
description: Let your team change a value in the list with a toggle, checkbox, select or text input.
type: reference
related:
  - tables/columns
  - forms/toggle
  - forms/select
  - forms/text-input
---

## Introduction

Your team counts the stock and wants to type the numbers straight into the list. An editable column puts a control in each row, so nobody has to open the edit page:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/mod.rs#tables/editable-cells/1]{meta='title="src/admin/resources/products.rs" preview="Products with a stock input, a status select and a Featured toggle in each row."'}

::include[../../go/examples/shop/docs/tables/editable-cells/admin/products.go#tables/editable-cells/1]{meta='title="admin/products.go"'}

There are four editable columns: a [toggle](#toggle-column), a [checkbox](#checkbox-column), a [select](#select-column) and a [text input](#text-input-column). The options on the [columns](columns.md) page work for them too.

## Saving a change

A change in a cell is saved like a change on the edit page. This means that:

- the form must save the same value when it edits a record, or the panel doesn't start
- the field's rules check the value
- the user needs the :rust[`update`]:go[`Update`] ability for the record
- the callbacks that run around a save also run here

If someone else changed the record after the list loaded, Halogen keeps their change. The user sees a message, and the list shows the current value. You may [turn this check off](../resources/editing-records.md#allowing-one-save-to-overwrite-another) for the resource.

### Waiting for the server

By default, a cell shows the change at once. If the value breaks a rule, the old value returns with the error below it. To show the change only after it's saved, use :rust[`without_optimistic`]:go[`WithoutOptimistic`]:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/mod.rs#tables/editable-cells/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/editable-cells/admin/products.go#tables/editable-cells/3]{meta='title="admin/products.go"'}

### Disabling a cell

You may turn off the control for some of the records using :rust[`disabled_with`]:go[`DisabledFunc`]. Here, the status of an order can't change once the order has shipped:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/mod.rs#tables/editable-cells/4]{meta='title="src/admin/resources/orders.rs" preview="A shipped order with its status as plain text, above two orders with status selects."'}

::include[../../go/examples/shop/docs/tables/editable-cells/admin/products.go#tables/editable-cells/4]{meta='title="admin/orders.go"'}

A select shows its value as plain text. The other controls stay in place, but the user can't change them. The server checks your function again and answers a refused change with a `403`.

The same happens if a user may not update a record. In a [read-only table](layout.md), no cell can be changed.

### Testing a cell

You may write to a cell from a test. This one checks that staff can't feature a product:

::include[../../rust/examples/shop/docs/tables/tests/samples/editable_cells.rs#tables/editable-cells/5]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/tables/editable-cells/tests/products_test.go#tables/editable-cells/5]{meta='title="tests/products_test.go"'}

## Toggles [#toggle-column]

A toggle column turns a yes or no value on and off. This one decides which products appear on the store's home page:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/toggle_column.rs#tables/editable-cells/toggle-column-1]{meta='title="src/admin/resources/products.rs" preview="Products with an On the home page column of toggles, the first one switched on."'}

::include[../../go/examples/shop/docs/tables/editable-cells/toggle-column/admin/products.go#tables/editable-cells/toggle-column-1]{meta='title="admin/products.go"'}

You may place an icon inside the switch for each state using :rust[`on_icon` and `off_icon`]:go[`OnIcon` and `OffIcon`]:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/toggle_column.rs#tables/editable-cells/toggle-column-4]{meta='title="src/admin/resources/products.rs" preview="A switch that is on with a star, above a switch that is off with a crossed-out eye."'}

::include[../../go/examples/shop/docs/tables/editable-cells/toggle-column/admin/featured.go#tables/editable-cells/toggle-column-4]{meta='title="admin/products.go"'}

By default, the switch has your panel's primary color when it's on and is gray when it's off. You may choose other colors using :rust[`on_color` and `off_color`]:go[`OnColor` and `OffColor`]:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/toggle_column.rs#tables/editable-cells/toggle-column-colors]{meta='title="src/admin/resources/products.rs" preview="A green switch that is on, above a red switch that is off."'}

::include[../../go/examples/shop/docs/tables/editable-cells/toggle-column/admin/featured.go#tables/editable-cells/toggle-column-colors]{meta='title="admin/products.go"'}

## Checkboxes [#checkbox-column]

A checkbox column does the same job as a toggle. It has no icons or colors of its own:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/checkbox_column.rs#tables/editable-cells/checkbox-column-1]{meta='title="src/admin/resources/products.rs" preview="Products with a Featured column of checkboxes, the first one checked."'}

::include[../../go/examples/shop/docs/tables/editable-cells/checkbox-column/admin/products.go#tables/editable-cells/checkbox-column-1]{meta='title="admin/products.go"'}

## Selects [#select-column]

A select column changes a value to one of a few choices. If the choices are an enum, pass them using :rust[`enum_options`]:go[`EnumOptions`]:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/select_column.rs#tables/editable-cells/select-column-1]{meta='title="src/admin/resources/orders.rs" preview="Orders with a status select in each row, set to Shipped, Processing and Pending."'}

::include[../../go/examples/shop/docs/tables/editable-cells/select-column/admin/orders.go#tables/editable-cells/select-column-1]{meta='title="admin/orders.go"'}

You may also list the choices yourself with the :rust[`options`]:go[`Options`] method. This lets you use your own words:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/select_column.rs#tables/editable-cells/select-column-4]{meta='title="src/admin/resources/orders.rs" preview="Three status selects with the words On its way, Packing and Waiting for payment."'}

::include[../../go/examples/shop/docs/tables/editable-cells/select-column/admin/orders.go#tables/editable-cells/select-column-4]{meta='title="admin/orders.go"'}

List each value once, or the panel doesn't start.:rust[ Each one must also be a value that the column can hold.]

### Disabling a choice

An order may have to ship through an action that also records the date. To show a choice that nobody can pick, use :rust[`disabled_options_with`]:go[`DisabledOptionsFunc`]:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/select_column.rs#tables/editable-cells/select-column-5]{meta='title="src/admin/resources/orders.rs" preview="An open status select with Shipped grayed out."'}

::include[../../go/examples/shop/docs/tables/editable-cells/select-column/admin/orders.go#tables/editable-cells/select-column-5]{meta='title="admin/orders.go"'}

The server refuses the choice too.

### Searching the choices

If the list is long, you may add a search box to it using :rust[`searchable_options`]:go[`SearchableOptions`]:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/select_column.rs#tables/editable-cells/select-column-search]{meta='title="src/admin/resources/customers.rs" preview="An open region select with a search box above a dash, California, New York and Texas."'}

::include[../../go/examples/shop/docs/tables/editable-cells/select-column/admin/customers.go#tables/editable-cells/select-column-search]{meta='title="admin/customers.go"'}

### Leaving a value empty

If the value may be empty in your model, the first choice is a dash that clears it. You may replace the dash with a :rust[`placeholder`]:go[`Placeholder`]:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/select_column.rs#tables/editable-cells/select-column-placeholder]{meta='title="src/admin/resources/customers.rs" preview="Two region selects, one with California and one with No state."'}

::include[../../go/examples/shop/docs/tables/editable-cells/select-column/admin/customers.go#tables/editable-cells/select-column-placeholder]{meta='title="admin/customers.go"'}

To stop your team from clearing a value once it's set, use :rust[`without_selectable_placeholder`]:go[`WithoutSelectablePlaceholder`]:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/select_column.rs#tables/editable-cells/select-column-required]{meta='title="src/admin/resources/customers.rs" preview="An open region select with only California, New York and Texas."'}

::include[../../go/examples/shop/docs/tables/editable-cells/select-column/admin/customers.go#tables/editable-cells/select-column-required]{meta='title="admin/customers.go"'}

### Choosing a related record

You may let your team move a product to another category from the list. :rust[Pass the product's foreign key to `SelectColumn::relationship`, followed by the column that names a category:]:go[Start from the product's foreign key. Then pass the relationship to `Relationship`, followed by the name of the column that names a category:]

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/select_column.rs#tables/editable-cells/select-column-7]{meta='title="src/admin/resources/products.rs" preview="Two category selects, set to Headphones and Speakers."'}

::include[../../go/examples/shop/docs/tables/editable-cells/select-column/admin/orders.go#tables/editable-cells/select-column-7]{meta='title="admin/products.go"'}

The product stores the ID of the category. The choices are the records that the category resource lists. They load when the select opens, and a search asks the server. For this to work:

- the related resource must be in the same panel
- the user needs its :rust[`view_any`]:go[`ViewAny`] ability
- the form needs a [relationship select](../forms/relationship-select.md) for the same value

You can't add choices of your own to this select or disable some of them. If only some categories fit, limit them on the form's select with :rust[`query_with`]:go[`QueryFunc`]. The column still lists the others, but the server refuses them.

## Text inputs [#text-input-column]

A text input column changes text or a number. It saves when the user presses Enter or leaves the input, and Escape brings back the old value:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-1]{meta='title="src/admin/resources/products.rs" preview="Products with a stock input in each row, followed by the word units."'}

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/products.go#tables/editable-cells/text-input-column-1]{meta='title="admin/products.go"'}

### Choosing the kind of input

For email addresses, use the :rust[`email`]:go[`Email`] method. Phones then show a keyboard with an @ sign:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/customers.go#tables/editable-cells/text-input-column-4]{meta='title="admin/customers.go"'}

The column doesn't check the address. Add the :rust[`email`]:go[`Email`] rule to the [form's text input](../forms/text-input.md) as well.

You may ask for another keyboard using :rust[`input_mode`]:go[`InputMode`]. The :rust[`placeholder`]:go[`Placeholder`] method shows a hint while the input is empty:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-5]{meta='title="src/admin/resources/customers.rs" preview="A phone input with +1 415 555 0142, above an empty one that reads No phone."'}

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/customers.go#tables/editable-cells/text-input-column-5]{meta='title="admin/customers.go"'}

If your products come in boxes of ten, you may let the arrows of a number input count in tens. Pass the size to :rust[`step`]:go[`Step`]:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-6]{meta='title="src/admin/resources/products.rs" preview="Two number inputs with 25 and 64."'}

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/products.go#tables/editable-cells/text-input-column-6]{meta='title="admin/products.go"'}

### Adding text and icons

You may show a currency or a unit inside the input using :rust[`prefix` and `suffix`]:go[`Prefix` and `Suffix`]. Halogen doesn't save this text:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-7]{meta='title="src/admin/resources/products.rs" preview="Two price inputs with 249.00 and 129.00 after a dollar sign."'}

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/products.go#tables/editable-cells/text-input-column-7]{meta='title="admin/products.go"'}

For an icon at the start, use :rust[`prefix_icon`]:go[`PrefixIcon`]. You may color it using :rust[`prefix_icon_color`]:go[`PrefixIconColor`]:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-prefix-icon]{meta='title="src/admin/resources/customers.rs" preview="Two phone inputs that start with a phone icon."'}

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/customers.go#tables/editable-cells/text-input-column-prefix-icon]{meta='title="admin/customers.go"'}

For an icon at the end, use :rust[`suffix_icon` and `suffix_icon_color`]:go[`SuffixIcon` and `SuffixIconColor`]:

::include[../../rust/examples/shop/docs/tables-columns/src/editable_cells/text_input_column.rs#tables/editable-cells/text-input-column-8]{meta='title="src/admin/resources/customers.rs" preview="Two email inputs that end with a gray mail icon."'}

::include[../../go/examples/shop/docs/tables/editable-cells/text-input-column/admin/customers.go#tables/editable-cells/text-input-column-8]{meta='title="admin/customers.go"'}

## Available methods

| Option | Rust | Go | Does |
|---|---|---|---|
| Column | `ToggleColumn`, `CheckboxColumn`, `SelectColumn`, `TextInputColumn` | `NewToggleColumn`, `NewCheckboxColumn`, `NewSelectColumn`, `NewTextInputColumn` | Choose the control. |
| Save first | `without_optimistic` | `WithoutOptimistic` | Show a change after it's saved. |
| Disabled | `disabled_with` | `DisabledFunc` | Turn off the control for some records. |

These methods work on a toggle:

| Option | Rust | Go | Does |
|---|---|---|---|
| Icons | `on_icon`, `off_icon` | `OnIcon`, `OffIcon` | Show an icon for each state. |
| Colors | `on_color`, `off_color` | `OnColor`, `OffColor` | Set the color of each state. |

These methods work on a select:

| Option | Rust | Go | Does |
|---|---|---|---|
| Choices | `enum_options`, `options` | `EnumOptions`, `Options` | Set the choices. |
| Disabled choices | `disabled_options_with` | `DisabledOptionsFunc` | Show choices that nobody can pick. |
| Search | `searchable_options` | `SearchableOptions` | Add a search box. |
| Empty choice | `placeholder` | `Placeholder` | Set the text for no value. |
| Required | `without_selectable_placeholder` | `WithoutSelectablePlaceholder` | Remove the empty choice. |
| Related record | `SelectColumn::relationship` | `Relationship` | Choose a related record. |

These methods work on a text input:

| Option | Rust | Go | Does |
|---|---|---|---|
| Email | `email` | `Email` | Ask for an email address. |
| Keyboard | `input_mode` | `InputMode` | Choose the keyboard on phones. |
| Hint | `placeholder` | `Placeholder` | Show text while the input is empty. |
| Step | `step` | `Step` | Set how far the arrows move a number. |
| Text | `prefix`, `suffix` | `Prefix`, `Suffix` | Show text inside the input. |
| Icons | `prefix_icon`, `suffix_icon` | `PrefixIcon`, `SuffixIcon` | Show an icon inside the input. |
| Icon colors | `prefix_icon_color`, `suffix_icon_color` | `PrefixIconColor`, `SuffixIconColor` | Color the icons. |
