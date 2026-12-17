---
title: IconColumn
description: Display typed values, boolean states, list items or relationship existence as icons, named by labels beside them or on hover.
type: reference
related:
  - tables/column-basics
  - tables/text-column
  - tables/relationship-columns
  - panels/icons
  - testing/tables
prerequisites:
  - tables
filament: IconColumn
---

`IconColumn` displays a symbol for a stored value, each item in a list or the presence of related records.

## Usage

Put the order status beside the searchable order number. In `OrderResource`, import `HasIcon` and `HasColor` so the column can use the mappings on `OrderStatus`.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders: each number beside its status as a colored icon, a truck, a package and a clock."'}

**Binds to:** a model column, a list through `IconColumn::list` or a relation through `IconColumn::exists`.

**Compiles only on:** serializable keys for value mappings, `bool` for boolean options and `ListItems` for a list. A stock count can't use boolean display.

<details>
<summary><code>boolean()</code> requires a <code>bool</code> column</summary>

```text
error[E0277]: a boolean component can't show a column of type `i32`
  --> src/admin/resources/products.rs:16:56
   |
16 |         table.columns((IconColumn::new(Product::stock).boolean(),))
   |                                                        ^^^^^^^ this column isn't `bool`
   |
   = help: the trait `halogen::Boolean` is not implemented for `i32`
   = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Value icons](#icons) | `icons` | `(value, Icon)` pairs | Maps values to symbols. |
| [Value colors](#colors) | `colors` | `(value, Color)` pairs | Maps values to panel colors. |
| [Value labels](#labels) | `labels` | `(value, label)` pairs | Names each symbol. |
| [Icons only](#icon_only) | `icon_only` | None | Shows labels on hover or focus. |
| [Size](#size) | `size` | `IconSize` | Sets the icon dimensions. |
| [Boolean display](#boolean) | `boolean` | None | Displays a check or cross. |
| [True icon](#true_icon) | `true_icon` | `Icon` | Replaces the check. |
| [False icon](#false_icon) | `false_icon` | `Icon` | Replaces the cross. |
| [True color](#true_color) | `true_color` | `Color` | Colors the true state. |
| [False color](#false_color) | `false_color` | `Color` | Colors the false state. |
| [Record icons](#icon_with) | `icon_with` | `Fn(&Order) -> Option<Icon>` | Chooses an icon for a row. |
| [Record colors](#color_with) | `color_with` | `Fn(&Order) -> Option<Color>` | Colors an icon for a row. |
| [Record tooltips](#tooltip_with) | `tooltip_with` | `Fn(&Order) -> impl Into<Option<String>>` | Supplies a row's tooltip. |
| [Sorting](#sortable) | `sortable` | None | Orders by the stored value. |
| [List of icons](#iconcolumnlist) | `IconColumn::list` | a list column | Maps each item separately. |
| [Wrapping](#wrap) | `wrap` | None | Allows several lines of icons. |
| [Related record presence](#iconcolumnexists) | `IconColumn::exists` | a relation | Shows whether related records exist. |

For labels, visibility and cell links, see [Column basics](column-basics.md).

## Icons by value

### Value icons [#icons]

In the orders column tuple, pass `IconColumn::icons` pairs for the statuses you want to mark. Import `halogen::Icon` for the clock, truck and package. Unmapped values have no symbol. A repeated key takes its last mapping.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/3]{meta='preview="A Status column with a truck for Shipped, a package for Processing and a clock for Pending."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icons)

### Value colors [#colors]

Pair the shared icons with a smaller color map. Here `Color::Warning` highlights the pending clock. Other icons keep the text color. The last color for a key wins.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/4]{meta='preview="A Status column with an amber clock for Pending and a truck and package in the text color."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.colors)

### Value labels [#labels]

Use `labels` to place a name beside each icon. Assistive technology reads that label in place of the symbol. Supply boolean keys for a boolean column, for example `[(true, "Featured"), (false, "Not featured")]`. Repeating a key replaces the label.

Without a label, the accessible name comes from the value. Boolean icons use localized yes and no names.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.labels)

### Icons only [#icon_only]

Pair `icon_only()` with `labels` when space is tight. Hovering or focusing the icon reveals its label in a tooltip. The accessible name stays available.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icon_only)

### Size

Import `IconSize` from `halogen::table`. Sizes run from `ExtraSmall` (12 pixels) to `TwoExtraLarge` (32 pixels). The default is `Large` (20 pixels). This status column uses `Small`.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/5]{meta='preview="A Status column of small icons in the text color: a truck, a package and a clock."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.size)

## Booleans

### Boolean display [#boolean]

On the products table, `boolean()` draws a success check for featured products and a danger cross for the rest. The shapes and accessible names distinguish the states without color.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/6]{meta='preview="A Featured column with a green check for the headphones and a red cross for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.boolean)

### True icon [#true_icon]

Each of the following `table` functions accepts and returns `Table<Product>`. Setting either boolean icon or color selects boolean display. Use `true_icon` to give featured products a star while retaining the cross for false.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/7]{meta='preview="A Featured column with a green star for the headphones and a red cross for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.true_icon)

### False icon [#false_icon]

For a quieter false state, set `false_icon` to `Icon::Minus`. Featured products keep their check.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/8]{meta='preview="A Featured column with a green check for the headphones and a red minus for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.false_icon)

### True color [#true_color]

This table imports `halogen::Color` and uses `true_color` to draw the check in the warning color.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/9]{meta='preview="A Featured column with an amber check for the headphones and a red cross for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.true_color)

### False color [#false_color]

To leave the success check in place and mute the cross, set `false_color` to `Color::Gray`.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/10]{meta='preview="A Featured column with a green check for the headphones and a gray cross for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.false_color)

## Icons per record

### Record icons [#icon_with]

`icon_with` receives a `&Order` on the server. An open order with notes gets `Icon::MessageSquare`. Returning `None` keeps the enum's status icon.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/11]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icon_with)

### Record colors [#color_with]

Import `laravel::time::ToSpan` for `48.hours()`. The closure returns `Some(Color::Danger)` for open orders older than that cutoff. Other rows retain the colors from `OrderStatus::colors()`.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/12]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.color_with)

### Record tooltips [#tooltip_with]

Use `tooltip_with` to return text or optional text for hover and focus. With `halogen::HasLabel` in scope, `order.status.label().text()` supplies the wording, in the request's locale.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/13]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.tooltip_with)

## Sorting

### Sorting [#sortable]

This `Table<Order>` function adds `sortable()` to the status icons. The header and **Sort by** use the stored status. See [Sort a table](sort.md) for multiple levels.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/14]{meta='preview="A Status column with a sortable header above a truck, a package and a clock."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.sortable)

## List of icons [#iconcolumnlist]

In `CustomerResource`, `IconColumn::list` reads `Customer::contact_channels`. Each `ContactChannel` supplies a small icon under **Reach by**. You can also map colors by item. An empty list uses the empty display. List columns don't offer sorting.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/15]{meta='title="src/admin/resources/customers.rs" preview="Customers with a Reach by column of small icons: a mail and a speech bubble for Ethan Carter, a mail for Poppy Turner."'}

### Wrapping [#wrap]

This customer table labels the column **Via** and sets its width to `1%`. With `wrap()`, the extra-large icons can occupy separate lines.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/16]{meta='preview="Customer names beside a narrow Via column with Ethan Carter’s mail and speech bubble icons on separate lines and Poppy Turner’s mail icon."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.wrap)

## Related record presence [#iconcolumnexists]

Add `IconColumn::exists` directly to the customer resource's column tuple. The relation path gives the boolean its name, `orders_exists`. One additional query supplies the answers for the page. The boolean icon and color options apply.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/17]{meta='preview="A Has ordered column with a green check for both customers."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.exists)

## Testing

To test the overdue color, put the [record color callback](#color_with) on the registered orders table. The test creates an order placed 72 hours ago and checks the first row's `$cells.status.color` for `danger`.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/icon_column.rs#tables/icon-column/18]{meta='title="tests/orders.rs"'}

On a populated list, isolate the order before checking row zero. Halogen omits overrides when none apply. [Test tables](../testing/tables.md) covers response assertions.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
