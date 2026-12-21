---
title: IconColumn
description: Display typed values, boolean states, list items or relationship existence as icons, named by labels beside them or on hover.
type: reference
related:
  - tables/column-basics
  - tables/text-column
  - tables/relationship-columns
  - panels/branding
  - testing/tables
prerequisites:
  - tables
filament: IconColumn
---

`IconColumn` displays an icon for a stored value, for each item in a list or for the presence of related records.

## Usage

Put the order status beside the searchable order number. In `OrderResource`, import `HasIcon` and `HasColor` so that the column can use the mappings on `OrderStatus`.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders: each number beside its status as a colored icon, a truck, a package and a clock."'}

**Binds to:** a model column through `IconColumn::new`, a list column through `IconColumn::list`, a relation through `IconColumn::exists`, or a column of a [relation manager](../../resources/relation-managers.md)'s join row through `IconColumn::join_row`.

**Compiles only on:** keys of the column's type for the value mappings, a `bool` column for the boolean options, and a list column for `IconColumn::list`. `sortable` exists only on a column of one stored value, and `wrap` only on a list. A stock count can't use boolean display:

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

An `Icon` is a Lucide icon, such as `Icon::Truck`, or a custom one that an [icon set](../../panels/branding.md#icon-sets) draws, such as `Icon::custom("shop-icons-mark")`. The list's response carries the drawing of each custom icon that the column names.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Value icons](#icons) | `icons` | `(value, Icon)` pairs | Maps values to icons. |
| [Value colors](#colors) | `colors` | `(value, Color)` pairs | Maps values to panel colors. |
| [Value labels](#labels) | `labels` | `(value, label)` pairs | Names each icon. |
| [Icons only](#icon_only) | `icon_only` | Nothing | Shows labels on hover or focus. |
| [Size](#size) | `size` | `IconSize` | Sets the icon dimensions. |
| [Boolean display](#boolean) | `boolean` | Nothing | Displays a check or a cross. |
| [True icon](#true_icon) | `true_icon` | `Icon` | Replaces the check. |
| [False icon](#false_icon) | `false_icon` | `Icon` | Replaces the cross. |
| [True color](#true_color) | `true_color` | `Color` | Colors the true state. |
| [False color](#false_color) | `false_color` | `Color` | Colors the false state. |
| [Record icons](#icon_with) | `icon_with` | `Fn(&M) -> Option<Icon>` | Chooses a row's icon. |
| [Record colors](#color_with) | `color_with` | `Fn(&M) -> Option<Color>` | Colors a row's icon. |
| [Record tooltips](#tooltip_with) | `tooltip_with` | `Fn(&M) -> impl Into<Option<String>>` | Gives a row's tooltip. |
| [Sorting](#sortable) | `sortable` | Nothing | Orders the list by the stored value. |
| [List of icons](#iconcolumnlist) | `IconColumn::list` | A list column | Maps each item separately. |
| [Wrapping](#wrap) | `wrap` | Nothing | Lets a list's icons take several lines. |
| [Related record presence](#iconcolumnexists) | `IconColumn::exists` | A relation | Shows whether related records exist. |

`M` stands for the resource's model. For the label, visibility, width and cell links that every column shares, see [Column basics](column-basics.md).

## Icons by value

### Value icons [#icons]

`IconColumn::icons` takes pairs of a value and the icon that it shows, here for three of the order statuses. Import `halogen::Icon` for the clock, the truck and the package. A value without an icon shows a muted dash, which assistive technology reads as **Empty**. A value given twice keeps its last icon.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/3]{meta='preview="A Status column with a truck for Shipped, a package for Processing and a clock for Pending."'}

[`icons` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icons)

### Value colors [#colors]

`colors` takes pairs of a value and a panel color. Here `Color::Warning` marks the pending clock, and the other icons keep the text color. A value given twice keeps its last color.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/4]{meta='preview="A Status column with an amber clock for Pending and a truck and package in the text color."'}

[`colors` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.colors)

### Value labels [#labels]

`labels` puts a name beside each icon, words or a [catalog's key](../../panels/languages.md#label-your-own-fields-from-a-catalog) in the request's locale, and assistive technology reads it in place of the icon. A boolean column takes boolean keys, as in `[(true, "Featured"), (false, "Not featured")]`. A value given twice keeps its last label.

Without a label, the icon is named by its value, and a boolean icon by the catalog's yes or no.

[`labels` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.labels)

### Icons only [#icon_only]

`icon_only` shows each icon alone, for a narrow column. Hovering or focusing the icon shows its label in a tooltip, and assistive technology still reads the label.

[`icon_only` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icon_only)

### Size

`size` takes an `IconSize` from `halogen::table`, from `ExtraSmall` (12 pixels) to `TwoExtraLarge` (32 pixels). The default is `Large` (20 pixels). This status column uses `Small`, 16 pixels.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/5]{meta='preview="A Status column of small icons in the text color: a truck, a package and a clock."'}

[`size` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.size)

## Booleans

### Boolean display [#boolean]

On the products table, `boolean` draws a check in the success color for featured products and a gray cross for the rest. The shapes and their names tell the states apart without color.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/6]{meta='preview="A Featured column with a green check for the headphones and a gray cross for the earbuds."'}

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.boolean)

### True icon [#true_icon]

Each of the following `table` functions takes and returns a `Table<Product>`. Each true or false icon or color makes the column boolean too. `true_icon` gives featured products a star and keeps the cross for the rest.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/7]{meta='preview="A Featured column with a green star for the headphones and a gray cross for the earbuds."'}

[`true_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.true_icon)

### False icon [#false_icon]

For a quieter false state, `false_icon` sets `Icon::Minus`. Featured products keep their check.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/8]{meta='preview="A Featured column with a green check for the headphones and a gray minus for the earbuds."'}

[`false_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.false_icon)

### True color [#true_color]

This table imports `halogen::Color` and draws the check in the warning color with `true_color`.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/9]{meta='preview="A Featured column with an amber check for the headphones and a gray cross for the earbuds."'}

[`true_color` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.true_color)

### False color [#false_color]

`false_color` sets the cross's color, here `Color::Gray`, the color that it has by default. The check keeps the success color.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/10]{meta='preview="A Featured column with a green check for the headphones and a gray cross for the earbuds."'}

[`false_color` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.false_color)

## Icons per record

The list runs these closures on the server, for each row of the page, and the row carries their answers under `$cells`, by the column's name. A row leaves out `$cells` where no closure gives it a value.

### Record icons [#icon_with]

`icon_with` takes the `&Order` of each row and returns an icon, in place of the icon by value and the true and false icons. An open order with notes gets `Icon::MessageSquare`. `None` keeps the status's own icon.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/11]

[`icon_with` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icon_with)

### Record colors [#color_with]

`color_with` returns a color in place of the colors by value and the true and false colors. Import `laravel::time::ToSpan` for `48.hours()`. The closure returns `Some(Color::Danger)` for an open order placed before that cutoff, and the other rows keep the colors of `OrderStatus::colors()`.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/12]

[`color_with` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.color_with)

### Record tooltips [#tooltip_with]

`tooltip_with` returns text, or an `Option` of it, that shows on hover and focus of the cell. With `halogen::HasLabel` in scope, `order.status.label().text()` gives the status's wording in the request's locale.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/13]

[`tooltip_with` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.tooltip_with)

## Sorting

### Sorting [#sortable]

This `Table<Order>` function adds `sortable` to the status icons. The header and **Sort by** order the list by the stored status. [Sort a table](sort.md) covers several levels.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/14]{meta='preview="A Status column with a sortable header above a truck, a package and a clock."'}

[`sortable` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.sortable)

## List of icons [#iconcolumnlist]

`IconColumn::list` shows an icon for each item of a list column, keyed by the items. In `CustomerResource`, it reads `Customer::contact_channels`, and each `ContactChannel` gives a small icon under **Reach by**. `colors` and `labels` map items too. An empty list shows the same dash, and the table can't sort by a list.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/15]{meta='title="src/admin/resources/customers.rs" preview="Customers with a Reach by column of small icons: a mail and a speech bubble for Ethan Carter, a mail for Poppy Turner."'}

### Wrapping [#wrap]

A list's icons stay on one line. This customer table labels the column **Via** and sets its width to `1%`, and with `wrap`, the 32-pixel icons take separate lines.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/16]{meta='preview="Customer names beside a narrow Via column with Ethan Carter’s mail and speech bubble icons on separate lines and Poppy Turner’s mail icon."'}

[`wrap` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.wrap)

## Related record presence [#iconcolumnexists]

`IconColumn::exists` shows a check or a cross for whether the relation relates any record. Add it to the customer resource's columns. The relation gives the column its name, `orders_exists`, and the list loads each page's answers with one more query. The boolean icon and color options apply, and the table can't sort by it.

::include[../../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/17]{meta='preview="A Has ordered column with a green check for both customers."'}

[`exists` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.exists)

## Testing

To test the overdue color, put the [record color closure](#color_with) on the registered orders table. This [test](../testing/tables.md) creates an order placed 72 hours ago, searches for it, and checks the first row's `$cells.status.color` for `danger`.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/icon_column.rs#tables/icon-column/18]{meta='title="tests/orders.rs"'}

On a populated list, find the order by its number before checking row zero.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Reference: [Icons](../../panels/branding.md#icons)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
