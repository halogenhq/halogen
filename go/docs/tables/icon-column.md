# Icon Column

Show a status, a yes or no answer or a list of values as icons.

## Introduction

An icon column shows an icon in place of a value. For example, you may show a clock for an order awaiting payment and a truck for one that has shipped. Pass the field to `table.NewIconColumn`, then pass each value and its icon to `Icons`:

```go title="admin/orders.go" preview="A Status column with a truck for Shipped, a package for Processing and a clock for Pending."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders shows an icon for each status.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewIconColumn(&o.Status).Icons(
					table.ValueIcon(models.OrderStatusPending, schema.IconClock),
					table.ValueIcon(models.OrderStatusShipped, schema.IconTruck),
					table.ValueIcon(models.OrderStatusProcessing, schema.IconPackage),
				),
			)
		})
}

```

If your [enum has icons](../resources/enums.md#choosing-the-icons), you don't need to list them again. Pass its constants to `EnumIcons`, as in `EnumIcons(models.OrderStatuses...)`. The `EnumColors` and `EnumLabels` methods do the same for the colors and the labels.

If a status has no icon, its cell shows a dash. If you give the same status two icons, Halogen uses the last one.

Give a column `Icons` or the `Boolean` method below, but not both. A text field may go without, because it can [name its own icon](#showing-a-stored-icon). Halogen checks this when the panel registers.

Like any [column](columns.md), an icon column may have a heading of its own and a link. To show a photo instead, use an [image column](image-column.md).

## Showing a yes or no answer

For a boolean value, use `Boolean`. It shows a green check for true and a gray cross for false:

```go title="admin/products.go" preview="A Featured column with a green check for the headphones and a gray cross for the earbuds."
table.NewIconColumn(&p.Featured).Boolean(),
```

You may replace the check using `TrueIcon`. For example, a star can mark a featured product:

```go title="admin/products.go" preview="A Featured column with a green star for the headphones and a gray cross for the earbuds."

// StarredTable gives a featured product a star in place of the check.
func StarredTable(p *models.Product) *table.Table {
	return table.New(table.NewIconColumn(&p.Featured).TrueIcon(schema.IconStar))
}

```

To change the cross to a minus sign, use `FalseIcon`:

```go title="admin/products.go" preview="A Featured column with a green check for the headphones and a gray minus for the earbuds."

// MinusTable shows a product that isn't featured as a minus.
func MinusTable(p *models.Product) *table.Table {
	return table.New(table.NewIconColumn(&p.Featured).FalseIcon(schema.IconMinus))
}

```

Both methods tell Halogen the value is a boolean, so you may leave out `Boolean`. The same applies when you change either color.

To draw the check in another color, use `TrueColor`:

```go title="admin/products.go" preview="A Featured column with an amber check for the headphones and a gray cross for the earbuds."

// AmberCheckTable draws a featured product's check in the warning color.
func AmberCheckTable(p *models.Product) *table.Table {
	return table.New(table.NewIconColumn(&p.Featured).TrueColor(schema.ColorWarning))
}

```

To change the color of the cross, use `FalseColor`:

```go title="admin/products.go" preview="A Featured column with a green check and a red cross."

// RedCrossTable highlights the cross of a product that isn't featured.
func RedCrossTable(p *models.Product) *table.Table {
	return table.New(table.NewIconColumn(&p.Featured).FalseColor(schema.ColorDanger))
}

```

## Showing a stored icon

The record may store the name of an icon, for example one that your team chose with an [icon picker](../forms/icon-picker.md). If the field holds text and you don't call `Icons`, the column draws the icon with that name:

```go title="admin/categories.go" preview="Headphones, a speaker and a watch, each beside the name of its category."

// ShelfIconsTable draws the icon that each category stores beside its name.
func ShelfIconsTable(c *models.Category) *table.Table {
	return table.New(
		table.NewIconColumn(&c.Icon),
		table.NewTextColumn(&c.Name),
	)
}

```

The name may be a [Lucide](https://lucide.dev/icons/) icon, such as `headphones`, or one of [your own](../panels/appearance.md#icon-sets), such as `custom:shop-icons-mark`. A screen reader reads the name in words. If no icon has that name, its place stays empty.

## Naming the icons

Does a check mean a product is featured or in stock? You may say what each icon means using `Labels`:

```go title="admin/products.go" preview="A check beside Featured and a cross beside Standard."
table.NewIconColumn(&p.Featured).Boolean().
	Labels(
		table.ValueLabel(true, "Featured"),
		table.ValueLabel(false, "Standard"),
	),
```

Each `table.ValueLabel` pairs a value with its label.

The label appears beside the icon, and a screen reader announces it. To save space, use `IconOnly`. The label still appears when someone hovers over the icon or focuses it:

```go title="admin/products.go" preview="A check and a cross with the labels Featured and Standard available on hover or focus."
table.NewIconColumn(&p.Featured).Boolean().
	Labels(
		table.ValueLabel(true, "Featured"),
		table.ValueLabel(false, "Standard"),
	).
	IconOnly(),
```

## Choosing colors and sizes

You may give each status a color using `Colors`:

```go title="admin/orders.go" preview="A Status column with a truck in the primary color, a blue package and an amber clock."

func statusColumn(o *models.Order) *table.IconColumn {
	return table.NewIconColumn(&o.Status).
		EnumIcons(models.OrderStatuses...).
		EnumColors(models.OrderStatuses...)
}

```

Here, `orderStatusIcons` and `orderStatusColors` pair each status with its icon and color using `table.ValueIcon` and `table.ValueColor`.

You may also give just one status a color. Here, only the clock appears in amber:

```go title="admin/orders.go" preview="A Status column with an amber clock for Pending and a truck and package in the text color."
table.NewIconColumn(&o.Status).
	EnumIcons(models.OrderStatuses...).
	Colors(table.ValueColor(models.OrderStatusPending, schema.ColorWarning)),
```

By default, icons are 20 pixels across. To show smaller icons, use `Size`:

```go title="admin/orders.go" preview="A Status column of small icons in the text color: a truck, a package and a clock."
table.NewIconColumn(&o.Status).
	EnumIcons(models.OrderStatuses...).
	Size(schema.IconSizeSM),
```

## Using the whole record

Sometimes two orders with the same status need different icons. In that case, pass a function to `IconFunc`. It runs on the server for each order. Here, a speech bubble marks open orders with a note:

```go title="admin/orders.go" preview="Two processing orders, one with a speech bubble for a note and one with the usual package."
// An order that waits on a note from the customer shows a speech bubble.
table.NewIconColumn(&o.Status).
	EnumIcons(models.OrderStatuses...).
	IconFunc(func(order *models.Order) schema.Icon {
		if order.Status.IsOpen() && order.Notes != nil {
			return schema.IconMessageSquare
		}

		return ""
	}),
```

If you want to [count each icon](summaries.md#counting-each-icon), give each value a fixed icon. Halogen rejects an icon count when a function chooses the icons.

You may choose the color in the same way using `ColorFunc`. This one draws attention to an open order that's more than two days old:

```go title="admin/orders.go" preview="A red clock for an overdue order and a truck in the primary color for a shipped order."
// An open order placed more than two days ago turns red.
table.NewIconColumn(&o.Status).
	EnumIcons(models.OrderStatuses...).
	EnumColors(models.OrderStatuses...).
	ColorFunc(func(order *models.Order) schema.Color {
		overdue := time.Now().Add(-48 * time.Hour)
		if order.Status.IsOpen() && order.PlacedAt.Before(overdue) {
			return schema.ColorDanger
		}

		return ""
	}),
```

To show more information on hover or focus, return it from `TooltipFunc`:

```go title="admin/orders.go"
table.NewIconColumn(&o.Status).
	EnumIcons(models.OrderStatuses...).
	TooltipFunc(func(_ context.Context, order *models.Order) string { return order.Status.Label() }),
```

## Showing several icons

If a customer accepts messages by email and by text, you may show both icons in one cell. Pass a list of values to `table.NewIconColumn` and give each item an icon:

```go title="admin/customers.go" preview="A Reach by column with a mail icon and a speech bubble in the first row and mail alone in the second."

func contactColumn(c *models.Customer) *table.IconColumn {
	return table.NewIconColumn(&c.ContactChannels).
		Label("Reach by").
		EnumIcons(models.ContactChannels...).
		Size(schema.IconSizeSM)
}

```

By default, all the icons stay on one line. When space is short, `Wrap` lets them continue on another:

```go title="admin/customers.go" preview="Customer names beside a narrow Via column with Ethan Carter’s mail and speech bubble icons on separate lines and Poppy Turner’s mail icon."

// ViaTable keeps the channels' column narrow, and wraps its large icons
// onto more lines.
func ViaTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		table.NewIconColumn(&c.ContactChannels).
			Label("Via").
			EnumIcons(models.ContactChannels...).
			Size(schema.IconSize2XL).
			Width("1%").
			Wrap(),
	)
}

```

You can't sort by a list. The functions in [Using the whole record](#using-the-whole-record) have no effect on one either, since each item keeps its own icon.

## Checking for related records

You may show whether a customer has ever placed an order using `table.NewExistsIconColumn`. It shows a check if they have any orders and a cross otherwise:

```go title="admin/customers.go" preview="A Has ordered column with a green check for Ethan Carter and a gray cross for Poppy Turner."
table.NewExistsIconColumn(&c.Orders).Label("Has ordered"),
```

The customer model holds the answer in a field tagged `model:"exists=orders"`.

For other ways to show related values, including a flag on a join row, see [relationship columns](relationship-columns.md).

## Sorting by the value

You may let your team sort by the stored status behind each icon using `Sortable`:

```go title="admin/orders.go" preview="A Status column with a sortable header above a truck, a package and a clock."

// SortableStatusTable sorts the orders by their stored status from the
// icons' header.
func SortableStatusTable(o *models.Order) *table.Table {
	return table.New(
		table.NewIconColumn(&o.Status).
			EnumIcons(models.OrderStatuses...).
			Sortable(),
	)
}

```

## Available methods

An icon column also has the [methods that columns share](columns.md).

| Option | Method | Does |
|---|---|---|
| Value | `NewIconColumn` | Read a value from the record, or draw the icon it names. |
| Icons | `Icons`, `EnumIcons`, `ValueIcon` | Choose an icon for each value. |
| Colors | `Colors`, `EnumColors`, `ValueColor` | Choose a color for each value. |
| Names | `Labels`, `EnumLabels`, `ValueLabel`, `IconOnly` | Name each icon and choose when to show the label. |
| Size | `Size` | Change the size of the icons. |
| Boolean | `Boolean` | Show a check or a cross. |
| Boolean icons | `TrueIcon`, `FalseIcon` | Replace either symbol. |
| Boolean colors | `TrueColor`, `FalseColor` | Change either color. |
| Record | `IconFunc`, `ColorFunc`, `TooltipFunc` | Choose an icon, color or tooltip for each row. |
| List | `NewIconColumn`, `Wrap` | Show an icon for each item and allow wrapping. |
| Relationship | `NewExistsIconColumn` | Show whether any related record exists. |
