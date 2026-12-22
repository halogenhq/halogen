---
title: CheckboxList, Radio and ToggleButtons
description: Show choices together as checkboxes, radio buttons or toggle buttons.
type: reference
related:
  - forms/select
  - forms/relationship-select
  - forms/toggle
---

Show a short list of choices together so users can compare their labels and descriptions.

## CheckboxList [#checkbox-list]

`CheckboxList` writes checked values to a list column.

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with a checkbox list of newsletters in two columns, two of the three checked, each with its description."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/1]{meta='title="admin/customers.go"'}

See [Field basics](field-basics.md) for shared options and [Setter grammar](setters.md) for naming conventions.

| Option | Rust | Go | Does |
|---|---|---|---|
| Choices | `options`, `enum_options`, `option_groups` | `Options`, `EnumOptions`, `OptionGroups` | Add labelled values, enum choices or groups. |
| Details | `descriptions` | `Descriptions` | Explain each choice below its label. |
| Availability | `disabled_options_with` | `DisabledOptionsFunc` | Keep unavailable options visible and refuse their values. |
| Layout | `columns`, `grid_direction` | `Columns`, `ResponsiveColumns`, `GridDirection` | Set the column count and fill across or down. |
| Search | `searchable` | `Searchable` | Filter by label. |
| Bulk selection | `bulk_toggleable` | `BulkToggleable` | Offer controls to select or clear choices together. |
| Count | `min_items`, `max_items` | `MinItems`, `MaxItems` | Bound the number of choices. |
| Processing | `max_items_for_processing`, `without_max_items_for_processing` | `MaxItemsForProcessing`, `WithoutMaxItemsForProcessing` | Change or remove the 500-value limit before validation. |
| Relationships | `CheckboxList::belongs_to_many` | `NewBelongsToManyCheckboxList` | Synchronize related keys through the join table. |
| Custom storage | `CheckboxList::related` | `NewRelatedCheckboxList` | Load options and save through a related value. |

<details>
<summary>Fixed, grouped and enum choices</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/3]{meta='preview="A Newsletters checkbox list with two boxes, both checked."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/3]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/4]{meta='preview="A Newsletters checkbox list of the enum’s three options, with the first two choices checked and Back in stock unchecked."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/4]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/option-groups]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/option-groups]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/5]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/5]{meta='title="admin/customers.go"'}

</details>

<details>
<summary>Explain choices and limit selection</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/6]{meta='preview="A Newsletters checkbox list with a line of description under each of three newsletter choices."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/6]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/7]{meta='preview="A Newsletters checkbox list with the first two choices checked and the Back in stock box greyed out and disabled."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/7]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/8]{meta='preview="A Newsletters checkbox list with the first two choices checked and Back in stock greyed out, since two is the most it takes."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/8]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/9]{meta='preview="A Newsletters checkbox list laid out in three columns, with the first two choices checked and Back in stock unchecked."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/9]{meta='title="admin/customers.go"'}

</details>

### Store related values

For tags, use the many-to-many constructor. For a large catalog, a [relationship select](relationship-select.md) lets the user search beyond the first batch of 50. Use a related value when your application supplies both the available choices and the operation that saves them.

:::rust
Pass a name and a `RelatedValue` to `CheckboxList::related`. Set `OPTIONS` and return the record’s choices from `options`.
:::

:::go
Pass a probe field tagged `db:"-"` and a `RelatedValue` implementing `RelatedOptioner` to `form.NewRelatedCheckboxList`. Its `Options` method supplies choices for the record.
:::

An existing selection can survive when it becomes unavailable. A save rejects a disabled or unlisted value the record didn't hold before it calls :rust[`check`]:go[`Check`]. Use :rust[`load` and `save`]:go[`Load` and `Save`] for the stored choices.

<details>
<summary>Tags and record-specific choices</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/10]{meta='preview="A Tags checkbox list in three columns under a search box, with Wireless, Noise cancelling, Bestseller and Travel checked for the headphones."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/products.go#forms/checkbox-list/10]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list.rs#forms/checkbox-list/related]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/products.go#forms/checkbox-list/related]{meta='title="admin/products.go"'}

</details>

## Radio

`Radio` writes one value from a group of mutually exclusive choices.

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form ending in three shipping methods, Standard, Express and Pickup, each with its delivery time, and Express chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Choices | `options`, `enum_options`, `boolean` | `Options`, `EnumOptions`, `Boolean` | Use labelled values, an enum or yes and no. |
| Details | `descriptions`, `disabled_options_with` | `Descriptions`, `DisabledOptionsFunc` | Explain choices or disable individual values. |
| Arrangement | `inline`, `columns`, `grid_direction` | `Inline`, `Columns`, `ResponsiveColumns`, `GridDirection` | Arrange a row or fill a grid across or down. |

<details>
<summary>Choices, labels and availability</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-3]{meta='preview="A Shipping method radio with two options, ‘Standard, free over $50’ and ‘Express, $12’, and Express chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-4]{meta='preview="Standard, Express and Pickup radio options with Express selected."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-5]{meta='preview="A Gift wrap radio with Yes and No in one row, and Yes chosen for order 10263."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-5]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-6]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-7]{meta='preview="Shipping method options with delivery descriptions, and Express selected."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-7]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-8]{meta='preview="A Shipping method radio of Standard, Express and Pickup, with Express chosen and Pickup greyed out."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-8]{meta='title="admin/orders.go"'}

</details>

<details>
<summary>Rows and grids</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-9]{meta='preview="Standard, Express and Pickup radio choices in a row, with Express selected."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-9]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-10]{meta='preview="Five Status radio choices in two columns filled across, with Shipped selected."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-10]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-11]{meta='preview="Five Status radio choices filling down two columns, with Shipped selected."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-11]{meta='title="admin/orders.go"'}

</details>

## ToggleButtons [#toggle-buttons]

`ToggleButtons` presents each choice as a button and highlights the selection.

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-1]{meta='title="src/admin/resources/products.rs" preview="A product’s form ending in its status as three joined buttons, Draft, Active and Archived, with Active chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Choices | `options`, `boolean` | `Options`, `EnumOptions`, `Boolean` | Supply labelled choices or use a boolean pair. |
| List | `multiple` | `Multiple` | Allow several pressed buttons on a list column. |
| Appearance | `colors`, `icons` | `Colors`, `Icons` | Assign a color and icon by value. |
| Icon buttons | `tooltips`, `hidden_button_labels` | `Tooltips`, `HiddenButtonLabels` | Supply tooltips before hiding labels. |
| Availability | `disabled_options_with` | `DisabledOptionsFunc` | Prevent specific choices. |
| Arrangement | `grouped`, `columns`, `grid_direction` | `Grouped`, `Columns`, `ResponsiveColumns`, `GridDirection` | Join adjacent buttons or use a grid. |
| Dimensions | `size`, `full_width` | `Size`, `FullWidth` | Size the buttons or stretch across the available width. |

<details>
<summary>Boolean, multiple and icon buttons</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-3]{meta='preview="A Status field of five buttons, Pending, Processing, Shipped, Delivered and Cancelled, with Shipped chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-4]{meta='preview="A Gift wrap field of joined Yes and No buttons, with Yes chosen for order 10263."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-4]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-5]{meta='preview="A Newsletters field of three buttons with icons, the first two selected."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-6]{meta='preview="Draft, Active and Archived status buttons with Active selected in green."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-6]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-7]{meta='preview="Draft, Active and Archived status buttons with pencil, circle-check and archive icons."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-7]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-8]{meta='preview="A Newsletters field of three icon-only buttons, sparkles, percent badge and package check, with the first two chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-8]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-9]{meta='preview="Five Status buttons with Shipped selected and Delivered disabled."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-9]{meta='title="admin/products.go"'}

</details>

<details>
<summary>Group, arrange and size the buttons</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-10]{meta='preview="Joined Draft, Active and Archived status buttons with Active selected."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-10]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-11]{meta='preview="Five Status buttons in two columns filled across, with Shipped selected."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-11]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-12]{meta='preview="Five Status buttons filling down two columns, with Shipped selected."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-12]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-13]{meta='preview="Three large Status buttons, Draft, Active and Archived, stretched across the form, with Active chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-13]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-14]{meta='preview="Draft, Active and Archived buttons stretched across the Status field, with Active selected."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-14]{meta='title="admin/products.go"'}

</details>
