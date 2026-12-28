# Icon Entry

Show a status or a yes or no answer as an icon beside its meaning.

## Introduction

An icon entry shows an icon beside the meaning of a value. For example, an order that is on its way shows a truck. Pass the field to `entries.NewIconEntry`, then give each value an icon, a color and a name:

```go title="admin/orders.go" preview="A truck in the primary color beside Shipped."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders shows an icon for an order's status.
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
		Infolist(func(o *models.Order) *entries.Infolist {
			return entries.New(
				entries.NewIconEntry(&o.Status).
					EnumIcons(models.OrderStatuses...).
					EnumColors(models.OrderStatuses...).
					EnumLabels(models.OrderStatuses...),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
			)
		})
}

```

The `Icons`, `Colors` and `Labels` methods each take pairs of a value and what to show for it. If the values are an enum's, as here, `EnumIcons`, `EnumColors` and `EnumLabels` read all three from [the enum](../resources/enums.md).

You may use the built-in icons or [register your own](../panels/appearance.md#icon-sets). A value that you leave out shows the entry's [placeholder](entries.md#explaining-a-value), or a dash if there's none. If you give the same value two icons, Halogen uses the last one.

## Showing a yes or no answer

For a boolean value, use `Boolean`. It shows a green check with Yes or a gray cross with No:

```go title="admin/products.go" preview="A green check beside Yes for a featured product."
entries.NewIconEntry(&p.Featured).Boolean(),
```

You may say what each answer means using `Labels`:

```go title="admin/products.go" preview="A green check beside On the home page."
entries.NewIconEntry(&p.Featured).
	Boolean().
	Labels(
		table.ValueLabel(true, "On the home page"),
		table.ValueLabel(false, "Not featured"),
	),
```

To replace the check or the cross, use `TrueIcon` and `FalseIcon`. Here, a star marks a featured product and a minus sign marks any other:

```go title="admin/products.go" preview="A green star beside Yes for a featured product."
entries.NewIconEntry(&p.Featured).TrueIcon(schema.IconStar).FalseIcon(schema.IconMinus),
```

These two methods tell Halogen that the value is a boolean, so you may leave out `Boolean`. The same applies when you change a color. Use `TrueColor` for the check:

```go title="admin/products.go" preview="A blue check beside Yes for a featured product."

// InfoFeaturedInfolist shows a featured product's check in the info color.
func InfoFeaturedInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewIconEntry(&p.Featured).TrueColor(schema.ColorInfo),
	)
}

```

Use `FalseColor` for the cross:

```go title="admin/products.go" preview="A red cross beside No for a product off the home page."
entries.NewIconEntry(&p.Featured).FalseColor(schema.ColorDanger),
```

## Showing a stored icon

The record may store the name of an icon, for example one that your team chose with an [icon picker](../forms/icon-picker.md). If the field holds text and you don't call `Icons`, the entry draws the icon with that name:

```go title="admin/categories.go" preview="Headphones as the icon of a category."
entries.NewIconEntry(&c.Icon),
```

The name may be a [Lucide](https://lucide.dev/icons/) icon, such as `headphones`, or one of [your own](../panels/appearance.md#icon-sets), such as `custom:shop-icons-mark`. A screen reader reads the name in words. If no icon has that name, its place stays empty.

## Showing the icon alone

If the label above already says enough, you may hide the text beside the icon using `IconOnly`. The text still appears when someone hovers over the icon or focuses it:

```go title="admin/products.go" preview="A green check without the word Yes beside it."

// FeaturedIconInfolist shows a featured product's check without its label
// beside it.
func FeaturedIconInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewIconEntry(&p.Featured).Boolean().IconOnly(),
	)
}

```

## Changing the size

Icons are large by default, which is 20 pixels. You may choose another size using `Size`, from 12 to 32 pixels:

```go title="admin/products.go" preview="A slightly smaller green check beside Yes."
entries.NewIconEntry(&p.Featured).Boolean().Size(schema.IconSizeMD),
```

## Showing a list of values

If the field holds a list, the entry shows an icon for each item. An item without an icon shows a dash. If you don't call `Icons`, each item names its own icon.

By default, the items stay on one line. You may let them continue on another using `Wrap`:

```go title="admin/customers.go" preview="A mail icon beside Email and a speech bubble beside SMS."

// ContactChannelsInfolist lets the channels' icons wrap.
func ContactChannelsInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewIconEntry(&c.ContactChannels).
			EnumIcons(models.ContactChannels...).
			EnumLabels(models.ContactChannels...).
			Wrap(),
	)
}

```

## Available methods

An icon entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Value | `NewIconEntry` | Read a field from the record, or draw the icon it names. |
| Meanings | `Icons`, `Colors`, `Labels`, `EnumIcons`, `EnumColors`, `EnumLabels` | Give each value an icon, a color and a name. |
| Yes or no | `Boolean` | Show a check for true and a cross for false. |
| Answer icons | `TrueIcon`, `FalseIcon` | Replace the check or the cross. |
| Answer colors | `TrueColor`, `FalseColor` | Color the check or the cross. |
| Compact | `IconOnly` | Show the meaning on hover and focus only. |
| Size | `Size` | Choose a size other than large. |
| Wrapping | `Wrap` | Let the items of a list take more than one line. |
