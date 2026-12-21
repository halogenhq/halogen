---
title: IconColumn
description: Display typed values, boolean states, list items or the presence of related records as icons, named by labels beside them or on hover.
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

Put the order status beside the searchable order number. Each `models.OrderStatus` knows its icon and color, and two helpers pair every status with them.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/1]{meta='title="admin/orders.go"'}

`table.ValueIcon` and `table.ValueColor` pair a value with its icon and its color. The value is the field's own, such as a `models.OrderStatus`, and goes on the wire as JSON.

**Binds to:** a pointer to a field of the probe. `table.NewIconColumn` takes a column, or a list such as a `db.JSON[[]T]`, `table.NewExistsIconColumn` a relationship, and `table.NewJoinRowIconColumn` a column of a [relation manager](../../resources/relation-managers.md)'s join row.

**Checked at boot:** the boolean setters on a field that isn't a `bool`, `Boolean` beside `Icons`, a column with neither, `Sortable` on a list, `Wrap` on a single value, and a record function over a model other than the table's.

<details>
<summary><code>Boolean</code> on the stock count</summary>

`laravel.New` returns, for Shop's products with `table.NewIconColumn(&p.Stock).Boolean()`, whose field is an `int`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 1: the stock column, whose type is int, shows yes or no, which only a bool column holds
```

</details>

A `schema.Icon` is a Lucide icon, such as `schema.IconTruck`, or a custom one that an [icon set](../../panels/branding.md#icon-sets) draws, such as `schema.CustomIcon("shop-icons-mark")`. The list's response carries the drawing of each custom icon that the column names.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Value icons](#icons) | `Icons` | `...schema.ValueIcon` | Maps values to icons. |
| [Value colors](#colors) | `Colors` | `...schema.ValueColor` | Maps values to panel colors. |
| [Value labels](#labels) | `Labels` | `...i18n.ValueLabel` | Names each icon. |
| [Icons only](#icon_only) | `IconOnly` | Nothing | Shows labels on hover or focus. |
| [Size](#size) | `Size` | `schema.IconSize` | Sets the icon dimensions. |
| [Boolean display](#boolean) | `Boolean` | Nothing | Displays a check or a cross. |
| [True icon](#true_icon) | `TrueIcon` | `schema.Icon` | Replaces the check. |
| [False icon](#false_icon) | `FalseIcon` | `schema.Icon` | Replaces the cross. |
| [True color](#true_color) | `TrueColor` | `schema.Color` | Colors the true state. |
| [False color](#false_color) | `FalseColor` | `schema.Color` | Colors the false state. |
| [Record icons](#icon_with) | `IconFunc` | `func(*M) schema.Icon` | Chooses a row's icon. |
| [Record colors](#color_with) | `ColorFunc` | `func(*M) schema.Color` | Colors a row's icon. |
| [Record tooltips](#tooltip_with) | `TooltipFunc` | `func(context.Context, *M) string` | Gives a row's tooltip. |
| [Sorting](#sortable) | `Sortable` | Nothing | Orders the list by the stored value. |
| [List of icons](#iconcolumnlist) | `table.NewIconColumn` | A list field | Maps each item separately. |
| [Wrapping](#wrap) | `Wrap` | Nothing | Lets a list's icons take several lines. |
| [Related record presence](#iconcolumnexists) | `table.NewExistsIconColumn` | A relationship field | Shows whether related records exist. |

`M` stands for the resource's model. For the label, visibility, width and cell links that every column shares, `URLFunc` included, see [Column basics](column-basics.md).

## Icons by value

### Value icons [#icons]

`Icons` takes pairs from `table.ValueIcon`, here for three of the order statuses, with the generated constants `schema.IconClock`, `schema.IconTruck` and `schema.IconPackage`. A value without an icon shows a muted dash, which assistive technology reads as **Empty**. A value given twice keeps its last icon.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/3]{meta='title="admin/orders.go"'}

[`IconColumn.Icons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Icons)

### Value colors [#colors]

`Colors` takes pairs from `table.ValueColor`. Here `schema.ColorWarning` marks the pending clock, and the other icons keep the text color. A value given twice keeps its last color.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/4]{meta='title="admin/orders.go"'}

[`IconColumn.Colors` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Colors)

### Value labels [#labels]

`Labels` puts a name beside each icon, each pair from `table.ValueLabel` with words or an `i18n.Label`, which reads in the request's locale. Assistive technology reads the label in place of the icon. A boolean column takes boolean values, as in `Labels(table.ValueLabel(true, "Featured"), table.ValueLabel(false, "Not featured"))`. A value given twice keeps its last label.

Without a label, the icon is named by its value, and a boolean icon by the catalog's yes or no.

[`IconColumn.Labels` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Labels)

### Icons only [#icon_only]

`IconOnly` shows each icon alone, for a narrow column. Hovering or focusing the icon shows its label in a tooltip, and assistive technology still reads the label.

[`IconColumn.IconOnly` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.IconOnly)

### Size

`Size` takes a `schema.IconSize`, from `schema.IconSizeXS` (12 pixels) to `schema.IconSize2XL` (32 pixels). The default is `schema.IconSizeLG` (20 pixels). This status column uses `schema.IconSizeSM`, 16 pixels.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/5]{meta='title="admin/orders.go"'}

[`IconColumn.Size` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Size)

## Booleans

### Boolean display [#boolean]

On the products table, `Boolean` draws a check in the success color for featured products and a gray cross for the rest. The shapes and their names tell the states apart without color.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/6]{meta='title="admin/products.go"'}

[`IconColumn.Boolean` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Boolean)

### True icon [#true_icon]

Each of the following functions takes the product probe and returns its table. Each true or false icon or color makes the column boolean too. `TrueIcon` gives featured products a star and keeps the cross for the rest.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/7]{meta='title="admin/products.go"'}

[`IconColumn.TrueIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.TrueIcon)

### False icon [#false_icon]

For a quieter false state, `FalseIcon` sets `schema.IconMinus`. Featured products keep their check.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/8]{meta='title="admin/products.go"'}

[`IconColumn.FalseIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.FalseIcon)

### True color [#true_color]

`TrueColor` draws the check in another color, here `schema.ColorWarning`.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/9]{meta='title="admin/products.go"'}

[`IconColumn.TrueColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.TrueColor)

### False color [#false_color]

`FalseColor` sets the cross's color, here `schema.ColorGray`, the color that it has by default. The check keeps the success color.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/10]{meta='title="admin/products.go"'}

[`IconColumn.FalseColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.FalseColor)

## Icons per record

The list runs these functions on the server, for each row of the page, and the row carries their answers under `$cells`, by the column's name. A row leaves out `$cells` where no function gives it a value. The panel checks at boot that each function takes the table's model, and refuses a `*models.Customer` on the orders table.

### Record icons [#icon_with]

`IconFunc` takes the `*models.Order` of each row and returns an icon, in place of the icon by value and the true and false icons. An open order with notes gets `schema.IconMessageSquare`. `""` keeps the status's own icon.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/11]{meta='title="admin/orders.go"'}

[`IconColumn.IconFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.IconFunc)

### Record colors [#color_with]

`ColorFunc` returns a color in place of the colors by value and the true and false colors. The function returns `schema.ColorDanger` for an open order placed more than 48 hours ago, and `""` for the other rows, which keep the colors that `Colors` gives their status.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/12]{meta='title="admin/orders.go"'}

[`IconColumn.ColorFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.ColorFunc)

### Record tooltips [#tooltip_with]

`TooltipFunc` returns the text that shows on hover and focus of the cell, or `""` for none. The status's `Label` gives the wording.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/13]{meta='title="admin/orders.go"'}

[`IconColumn.TooltipFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.TooltipFunc)

## Sorting

### Sorting [#sortable]

`Sortable` lets the header and **Sort by** order the list by the stored status. [Sort a table](sort.md) covers several levels.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/14]{meta='title="admin/orders.go"'}

[`IconColumn.Sortable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Sortable)

## List of icons [#iconcolumnlist]

`table.NewIconColumn` over a list field shows an icon for each item, keyed by the items. On the customers table it reads `ContactChannels`, a `db.JSON[[]models.ContactChannel]`, and each channel gives a small icon under **Reach by**. `Colors` and `Labels` map items too. An empty list shows the same dash. The table can't sort by a list, so `Sortable` on one stops the boot.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/customers.go#tables/icon-column/15]{meta='title="admin/customers.go"'}

### Wrapping [#wrap]

A list's icons stay on one line. This customer table labels the column **Via** and sets its width to `1%`, and with `Wrap`, the 32-pixel icons take separate lines. A column of one value has nothing to wrap, so `Wrap` on one stops the boot.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/customers.go#tables/icon-column/16]{meta='title="admin/customers.go"'}

[`IconColumn.Wrap` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Wrap)

## Related record presence [#iconcolumnexists]

`table.NewExistsIconColumn` takes the customer's `Orders` relationship and shows a check or a cross for whether the customer has any. The column is named `orders_exists`. Laravel Go's `WithExists` loads it, without loading the orders, into the model's field `OrdersExists *bool`, tagged `json:"orders_exists,omitzero" model:"exists=orders"`.

The panel fails to boot when the model has no such field, and its error names the field to add. The boolean icon and color options apply.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/customers.go#tables/icon-column/17]{meta='title="admin/customers.go"'}

[`NewExistsIconColumn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewExistsIconColumn)

## Testing

To test the overdue color, put the [record color function](#color_with) on the registered orders table. This [test](../testing/tables.md) creates an order placed 72 hours ago, searches for it, and checks the first row's `$cells.status.color` for `danger`.

::include[../../../go/examples/shop/docs/tables/icon-column/tests/orders_test.go#tables/icon-column/18]{meta='title="tests/orders_test.go"'}

`withOverdueStatus`, beside the test, serves Shop's panel with `OverdueTable` as the orders table. A test of your own orders table leaves the option out. On a populated list, find the order by its number before checking row zero.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Reference: [Icons](../../panels/branding.md#icons)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
