---
title: IconColumn
description: Display typed values, boolean states, list items or the presence of related records as icons, named by labels beside them or on hover.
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

Put the order status beside the searchable order number. Each `OrderStatus` knows its icon and color, and two helpers pair every status with them:

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/1]{meta='title="admin/orders.go"'}

`table.ValueIcon` and `table.ValueColor` pair a value with its icon and color. The value is the field's own, such as a `models.OrderStatus`, and goes on the wire as JSON.

**Binds to:** a pointer to a field of the probe. `table.NewIconColumn` takes a column or a list such as a `db.JSON[[]T]`, and `table.NewExistsIconColumn` a relationship. The boolean setters need a `bool` field, or a pointer to one.

**Checked at boot:** the boolean setters on a field that isn't a `bool`, `Boolean` beside `Icons`, a column with neither, `Sortable` on a list, `Wrap` on a single value, and a record function over a model other than the table's.

<details>
<summary><code>Boolean</code> on the stock count</summary>

`laravel.New` returns, for Shop's products with `table.NewIconColumn(&p.Stock).Boolean()`, whose field is an `int`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 1: the stock column, whose type is int, shows yes or no, which only a bool column holds
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Value icons](#icons) | `Icons` | `...schema.ValueIcon` | Maps values to symbols. |
| [Value colors](#colors) | `Colors` | `...schema.ValueColor` | Maps values to panel colors. |
| [Value labels](#labels) | `Labels` | `...i18n.ValueLabel` | Names each symbol. |
| [Icons only](#icon_only) | `IconOnly` | None | Shows labels on hover or focus. |
| [Size](#size) | `Size` | `schema.IconSize` | Sets the icon dimensions. |
| [Boolean display](#boolean) | `Boolean` | None | Displays a check or cross. |
| [True icon](#true_icon) | `TrueIcon` | `schema.Icon` | Replaces the check. |
| [False icon](#false_icon) | `FalseIcon` | `schema.Icon` | Replaces the cross. |
| [True color](#true_color) | `TrueColor` | `schema.Color` | Colors the true state. |
| [False color](#false_color) | `FalseColor` | `schema.Color` | Colors the false state. |
| [Record icons](#icon_with) | `IconFunc` | `func(*M) schema.Icon` | Chooses an icon for a row. |
| [Record colors](#color_with) | `ColorFunc` | `func(*M) schema.Color` | Colors an icon for a row. |
| [Record tooltips](#tooltip_with) | `TooltipFunc` | `func(*M) string` | Supplies a row's tooltip. |
| [Sorting](#sortable) | `Sortable` | None | Orders by the stored value. |
| [List of icons](#iconcolumnlist) | `table.NewIconColumn` | a list field | Maps each item separately. |
| [Wrapping](#wrap) | `Wrap` | None | Allows several lines of icons. |
| [Related record presence](#iconcolumnexists) | `table.NewExistsIconColumn` | a relationship field | Shows whether related records exist. |

`M` stands for the resource's model. `Label`, `Width`, `URLFunc` and the other setters that every column shares are in the [table package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn).

## Icons by value

### Value icons [#icons]

Pass `Icons` the pairs for the statuses you want to mark, with `schema.IconClock`, `schema.IconTruck` and `schema.IconPackage` from the generated icon constants. Unmapped values have no symbol. A repeated value takes its last icon.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/3]{meta='title="admin/orders.go"'}

[`IconColumn.Icons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Icons)

### Value colors [#colors]

Pair the shared icons with a smaller color map. Here `schema.ColorWarning` highlights the pending clock. Other icons keep the text color. The last color for a value wins.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/4]{meta='title="admin/orders.go"'}

[`IconColumn.Colors` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Colors)

### Value labels [#labels]

Use `Labels` to place a name beside each icon, each pair from `table.ValueLabel` with words or an `i18n.Label`, which each request reads in its own language. Assistive technology reads that label in place of the symbol. A boolean column takes boolean values, as in `Labels(table.ValueLabel(true, "Featured"), table.ValueLabel(false, "Not featured"))`. Repeating a value replaces its label.

Without a label, the accessible name comes from the value. Boolean icons use localized yes and no names.

[`IconColumn.Labels` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Labels)

### Icons only [#icon_only]

Pair `IconOnly` with `Labels` when space is tight. Hovering or focusing the icon reveals its label in a tooltip. The accessible name stays available.

[`IconColumn.IconOnly` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.IconOnly)

### Size

`Size` takes a `schema.IconSize`, from `schema.IconSizeXS` (12 pixels) to `schema.IconSize2XL` (32 pixels). The default is `schema.IconSizeLG` (20 pixels). This status column uses `schema.IconSizeSM`, 16 pixels.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/5]{meta='title="admin/orders.go"'}

[`IconColumn.Size` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Size)

## Booleans

### Boolean display [#boolean]

On the products table, `Boolean` draws a success check for featured products and a danger cross for the rest. The shapes and accessible names distinguish the states without color.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/6]{meta='title="admin/products.go"'}

[`IconColumn.Boolean` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Boolean)

### True icon [#true_icon]

Each of the following functions takes the product probe and returns its table. Setting either boolean icon or color selects boolean display. Use `TrueIcon` to give featured products a star while retaining the cross for false.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/7]{meta='title="admin/products.go"'}

[`IconColumn.TrueIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.TrueIcon)

### False icon [#false_icon]

For a quieter false state, set `FalseIcon` to `schema.IconMinus`. Featured products keep their check.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/8]{meta='title="admin/products.go"'}

[`IconColumn.FalseIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.FalseIcon)

### True color [#true_color]

`TrueColor` draws the check in another color, here `schema.ColorWarning`.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/9]{meta='title="admin/products.go"'}

[`IconColumn.TrueColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.TrueColor)

### False color [#false_color]

To leave the success check in place and mute the cross, set `FalseColor` to `schema.ColorGray`.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/10]{meta='title="admin/products.go"'}

[`IconColumn.FalseColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.FalseColor)

## Icons per record

### Record icons [#icon_with]

`IconFunc` receives a `*models.Order` on the server, for each row. An open order with notes gets `schema.IconMessageSquare`. Returning `""` keeps the icon that `Icons` gives the status.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/11]{meta='title="admin/orders.go"'}

The row carries the icon under `$cells`, by the column's name. The panel checks at boot that the function takes the table's model, and refuses a `*models.Customer` on the orders table.

[`IconColumn.IconFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.IconFunc)

### Record colors [#color_with]

The function returns `schema.ColorDanger` for open orders placed before the cutoff, 48 hours before the request. Other rows return `""` and keep the colors that `Colors` gives their status.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/12]{meta='title="admin/orders.go"'}

[`IconColumn.ColorFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.ColorFunc)

### Record tooltips [#tooltip_with]

Use `TooltipFunc` to return the text for hover and focus, or `""` for no tooltip. `Label` on `OrderStatus` supplies the wording.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/13]{meta='title="admin/orders.go"'}

[`IconColumn.TooltipFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.TooltipFunc)

## Sorting

### Sorting [#sortable]

`Sortable` lets the header and **Sort by** order the list by the stored status. See [Sort a table](sort.md) for multiple levels.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/14]{meta='title="admin/orders.go"'}

[`Sortable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Sortable)

## List of icons [#iconcolumnlist]

`table.NewIconColumn` over a list draws each item's icon. On the customers table it reads `ContactChannels`, a `db.JSON[[]models.ContactChannel]`, and each channel supplies a small icon under **Reach by**. You can also map colors by item. An empty list uses the empty display. A list column doesn't sort, and `Sortable` on one stops the boot.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/customers.go#tables/icon-column/15]{meta='title="admin/customers.go"'}

### Wrapping [#wrap]

This customer table labels the column **Via** and sets its width to `1%`. With `Wrap`, the 32-pixel icons can occupy separate lines. A column of single values has nothing to wrap, so `Wrap` on one stops the boot.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/customers.go#tables/icon-column/16]{meta='title="admin/customers.go"'}

[`IconColumn.Wrap` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#IconColumn.Wrap)

## Related record presence [#iconcolumnexists]

`table.NewExistsIconColumn` takes the customer's `Orders` relationship and shows a check or a cross for whether the customer has any. The column is named `orders_exists`. Laravel for Go's `WithExists` loads it, without loading the orders, into the model's field `OrdersExists *bool`, tagged `json:"orders_exists,omitzero" model:"exists=orders"`.

The panel fails to boot when the model has no such field, and its error names the field to add. The boolean icon and color options apply.

::include[../../../go/examples/shop/docs/tables/icon-column/admin/customers.go#tables/icon-column/17]{meta='title="admin/customers.go"'}

[`NewExistsIconColumn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewExistsIconColumn)

## Testing

To test the overdue color, put the [record color function](#color_with) on the registered orders table. The test creates an order placed 72 hours ago and checks the first row's `$cells.status.color` for `danger`.

::include[../../../go/examples/shop/docs/tables/icon-column/tests/orders_test.go#tables/icon-column/18]{meta='title="tests/orders_test.go"'}

`withOverdueStatus`, beside the test, serves Shop's panel with `OverdueTable` as the orders table. A test of your own orders table leaves the option out. On a populated list, isolate the order before checking row zero. A row leaves out `$cells` when no function gives it a value. [Test tables](../testing/tables.md) covers response assertions.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [TextColumn](text-column.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
