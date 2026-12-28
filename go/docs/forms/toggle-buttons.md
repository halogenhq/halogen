# Toggle Buttons

Show each option as a button that your team can press, with its own color and icon.

## Introduction

Toggle buttons show each option as a button, so your team chooses one with a single press. You may pass the constants of an enum to the `EnumOptions` method:

```go title="admin/orders.go" preview="Five Status buttons, Pending, Processing, Shipped, Delivered and Cancelled, with Shipped chosen."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders moves an order to any status.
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
				form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
			)
		})
}

```

The [enums page](../resources/enums.md) shows how to write the labels. If your column isn't an enum, pass value and label pairs to the `Options` method instead, such as `form.Option("draft", "Draft")`.

Only the option's value is saved. When the form is submitted, the server checks that the value is one of the options.

If the column is nullable, your team may press the chosen button again to clear the field. Otherwise, they can only change to another option.

Toggle buttons suit a few short labels. For longer ones, use a [radio](radio.md) or a [select](select.md).

Like every field, toggle buttons also have methods such as `Label` and `Required`. You may read about them on the [fields page](fields.md).

## Boolean options

For a boolean column, the `Boolean` method offers "Yes" and "No":

```go title="admin/orders.go" preview="A Gift wrap field of joined Yes and No buttons, with Yes chosen."

// GiftWrap asks whether the order is a gift.
func GiftWrap(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.GiftWrap).Boolean().Grouped(),
	)
}

```

## Selecting multiple options

If your column stores a list, your team may press more than one button. The `Multiple` method makes this clear in your code:

```go title="admin/customers.go" preview="Three Newsletters buttons with icons, New arrivals and Offers chosen and Back in stock not."

var newsletterIcons = map[string]schema.Icon{
	"new_arrivals": schema.IconSparkles, "offers": schema.IconBadgePercent, "back_in_stock": schema.IconPackageCheck,
}

// Newsletters signs a customer up for any of the newsletters.
func Newsletters(c *models.Customer) *form.Form {
	return form.New(
		form.NewToggleButtons(&c.Newsletters).EnumOptions(models.Newsletters...).Icons(newsletterIcons).Multiple(),
	)
}

```

The column must be able to hold a list, such as `db.JSON[[]string]`. To remove an option from the list, your team presses its button again.

## Setting a default option

You may choose an option in advance on the create page using the `Default` method:

```go title="admin/products.go" preview="Draft, Active and Archived buttons, with Draft chosen."

// DraftFirst starts a product as a draft.
func DraftFirst(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).
			Default(models.ProductStatusDraft),
	)
}

```

If the default depends on who is creating the record, pass a function to `DefaultFunc`. In this example, an admin's product starts as active:

```go title="admin/products.go"

// PublishedByOwner publishes the owner's product at once, and leaves a
// staff member's for review.
func PublishedByOwner(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).
			DefaultFunc(func(ctx context.Context) (models.ProductStatus, error) {
				if auth.User[models.User](ctx).Role == models.RoleAdmin {
					return models.ProductStatusActive, nil
				}
				return models.ProductStatusDraft, nil
			}),
	)
}

```

A default never changes a record that already exists.

## Disabling options

Sometimes you want to show an option without letting anyone choose it. You may do this using the `DisabledOptionsFunc` method. In this example, only the carrier marks an order as delivered:

```go title="admin/orders.go" preview="Five Status buttons with Shipped chosen and Delivered faded, since it is disabled."

// CarrierUpdates leaves the delivered status to the carrier.
func CarrierUpdates(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...).
			DisabledOptionsFunc(func(_ context.Context, value string) bool { return value == "delivered" }),
	)
}

```

The server refuses a disabled option too.

Your function runs for each request and receives each value as text. You may read the user from its context, so you may disable an option for some people only.

## Customizing the buttons

### Changing the colors

By default, the chosen button has your panel's primary color. You may give each option a color of its own using the `Colors` method:

```go title="admin/products.go" preview="Draft, Active and Archived buttons, with Active chosen in green."

var colors = map[string]schema.Color{
	"draft": schema.ColorGray, "active": schema.ColorSuccess, "archived": schema.ColorWarning,
}

// ColoredButtons gives each status a color of its own.
func ColoredButtons(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Colors(colors),
	)
}

```

If your [enum has colors](../resources/enums.md#choosing-the-colors), pass its constants to `EnumColors` instead, as in `EnumColors(models.ProductStatuses...)`. `EnumIcons` does the same for the icons.

A button only shows its color while it is chosen.

### Adding icons

You may show an icon before each label using the `Icons` method:

```go title="admin/products.go" preview="Draft, Active and Archived buttons, each with an icon before its label."

var icons = map[string]schema.Icon{
	"draft": schema.IconPencil, "active": schema.IconCircleCheck, "archived": schema.IconArchive,
}

// StatusIcons puts an icon before each status.
func StatusIcons(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Icons(icons),
	)
}

```

### Showing only the icons

If space is tight, you may hide the labels using the `HiddenButtonLabels` method. Every option then needs an icon and a tooltip. You set the tooltips using the `Tooltips` method:

```go title="admin/customers.go" preview="Three Newsletters buttons that show icons alone, with the first two chosen."

// CompactChoices shows the icons alone, each named by its tooltip.
func CompactChoices(c *models.Customer) *form.Form {
	return form.New(
		form.NewToggleButtons(&c.Newsletters).EnumOptions(models.Newsletters...).Icons(newsletterIcons).
			Tooltips(models.NewsletterDescriptions()).HiddenButtonLabels().Multiple(),
	)
}

```

The tooltip appears when someone points at a button. Screen readers still announce the label.

If an option has no icon or tooltip, the panel doesn't start.

You may also use tooltips on buttons that keep their labels.

### Changing the size

By default, the buttons are medium, like the other fields of a form. You may change this using the `Size` method:

```go title="admin/products.go" preview="Three large Status buttons with Active chosen."

// LargeChoices makes the buttons easier to press.
func LargeChoices(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).
			Size(schema.ActionSizeLG),
	)
}

```

## Arranging the buttons

### Joining the buttons

By default, there is a gap between the buttons. You may join them into one control using the `Grouped` method:

```go title="admin/products.go" preview="Draft, Active and Archived joined into one control, with Active chosen."

// GroupedStatus joins the buttons into one control.
func GroupedStatus(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).Grouped(),
	)
}

```

On a phone, the joined buttons fill the width of the field. If they don't fit in one row, they separate and continue on the next one. Buttons in [columns](#showing-the-buttons-in-columns) are never joined.

### Filling the width of the form

You may stretch the buttons across the field using the `FullWidth` method:

```go title="admin/products.go" preview="Draft, Active and Archived sharing the full width of the field, with Active chosen."

// WideChoices stretches the buttons across the form.
func WideChoices(p *models.Product) *form.Form {
	return form.New(
		form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...).FullWidth(),
	)
}

```

### Showing the buttons in columns

For a longer list, you may line the buttons up in columns using the `Columns` method:

```go title="admin/orders.go" preview="Five Status buttons in two columns that fill row by row, with Shipped chosen."

// StatusColumns shows the statuses in two columns.
func StatusColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...).Columns(2),
	)
}

```

To change the number of columns with the width of the form, use the `ResponsiveColumns` method, as you may for a [checkbox list](checkbox-list.md#responsive-columns).

By default, the buttons fill each row before the next. You may fill the first column before the second using the `GridDirection` method:

```go title="admin/orders.go" preview="Five Status buttons in two columns that fill from top to bottom, with Shipped chosen."

// DownColumns fills the first column before the second.
func DownColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...).
			Columns(2).GridDirection(schema.GridDirectionColumn),
	)
}

```

## Available methods

Toggle buttons also have the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Choices | `Options`, `EnumOptions` | Supply value and label pairs or enum choices. |
| Yes and no | `Boolean` | Offer both states of a boolean. |
| List column | `Multiple` | Declare that several buttons can be chosen. |
| Starting option | `Default`, `DefaultFunc` | Choose an option in advance on the create page. |
| Unavailable choices | `DisabledOptionsFunc` | Show options that nobody can choose or save. |
| Appearance | `Colors`, `EnumColors`, `Icons`, `EnumIcons` | Give each option a color or an icon. |
| Icons alone | `Tooltips`, `HiddenButtonLabels` | Explain each button and hide its label. |
| Size | `Size`, `FullWidth` | Resize the buttons or stretch them across the field. |
| Joined buttons | `Grouped` | Join the buttons into one control. |
| Columns | `Columns`, `ResponsiveColumns` | Line the buttons up in columns. |
| Fill direction | `GridDirection` | Fill the columns across or down. |
