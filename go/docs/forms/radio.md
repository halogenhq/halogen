# Radio

Let your team choose one option from a short list that is always in view.

## Introduction

A radio shows every option at once and lets your team choose one. You may pass the options to the `Options` method:

```go title="admin/orders.go" preview="A Shipping method radio offering Standard, free over $50, and Express, $12, which is chosen."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders chooses how an order ships.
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
				form.NewRadio(&o.ShippingMethod).Options(
					form.Option("standard", "Standard, free over $50"),
					form.Option("express", "Express, $12"),
				),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
			)
		})
}

```

Each option has a value and a label. Your team sees the label, and only the value is saved. When the form is submitted, the server checks that the value is one of the options.

A radio suits a few options. If you have many, a [select](select.md) takes less space. If your column holds a list, use a [checkbox list](checkbox-list.md).

Once someone has chosen an option, they can change it to another one but can't clear it. If your team should be able to clear the field, use a select or [toggle buttons](toggle-buttons.md).

Like every field, a radio also has methods such as `Label` and `Required`. You may read about them on the [fields page](fields.md).

## Defining options

### Using an enum

If your column is an enum, you don't need to write the labels again. Pass the constants to the `EnumOptions` method, which reads the label of each one:

```go title="admin/orders.go" preview="A Shipping method radio offering Standard, Express, which is chosen, and Pickup."

var shippingMethods = []models.ShippingMethod{
	models.ShippingMethodStandard, models.ShippingMethodExpress, models.ShippingMethodPickup,
}

// Shipping offers every shipping method.
func Shipping(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...),
	)
}

```

The options appear in the order you pass the constants. The [enums page](../resources/enums.md) shows how to write the labels.

### Boolean options

For a boolean column, the `Boolean` method offers "Yes" and "No":

```go title="admin/orders.go" preview="A Gift wrap radio with Yes, which is chosen, and No in one row."

// Wrapping asks whether the order is a gift.
func Wrapping(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.GiftWrap).Boolean().Label("Gift wrap").Inline(),
	)
}

```

## Setting a default option

You may choose an option in advance on the create page using the `Default` method:

```go title="admin/orders.go" preview="A Shipping method radio with Standard chosen, above Express and Pickup."

// StandardFirst ships an order by the standard method unless told otherwise.
func StandardFirst(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).
			Default(models.ShippingMethodStandard),
	)
}

```

If the default depends on who is creating the record, pass a function to `DefaultFunc`. In this example, staff start with Pickup and admins start with Standard:

```go title="admin/orders.go"

// Counter starts a staff member on pickup, since they take the phone
// orders at the counter.
func Counter(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).
			DefaultFunc(func(ctx context.Context) (models.ShippingMethod, error) {
				if auth.User[models.User](ctx).Role == models.RoleAdmin {
					return models.ShippingMethodStandard, nil
				}
				return models.ShippingMethodPickup, nil
			}),
	)
}

```

A default never changes a record that already exists.

## Adding descriptions

If a label isn't enough, you may show a line of text under each option using the `Descriptions` method:

```go title="admin/orders.go" preview="A Shipping method radio with a description under each option, and Express chosen."

func shippingDescriptions() map[string]string {
	descriptions := make(map[string]string)
	for _, method := range shippingMethods {
		descriptions[string(method)] = method.Description()
	}
	return descriptions
}

// DeliveryTimes says how long each method takes.
func DeliveryTimes(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).Descriptions(shippingDescriptions()),
	)
}

```

You may leave out the options that need no explanation.

## Drawing the options as cards

If a choice matters, you may give each option a card of its own using the `Cards` method. The `EnumIcons` method adds an icon to each card:

```go title="admin/orders.go" preview="Standard, Express and Pickup as cards, each with an icon and a description, and Express chosen."

// MethodCards draws each method as a card with its icon.
func MethodCards(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).
			Descriptions(shippingDescriptions()).
			Cards().
			EnumIcons(shippingMethods...),
	)
}

```

A click anywhere on a card chooses its option. The cards are stacked, and you may put them in [columns](#showing-the-options-in-columns) too.

The [enums page](../resources/enums.md#choosing-the-icons) shows how to give each constant an icon. If your options aren't an enum, pass a map to the `Icons` method instead, such as `map[string]schema.Icon{"standard": schema.IconTruck}`. An icon needs `Cards`, so the panel refuses to start if you leave it out.

## Disabling options

Sometimes you want to show an option without letting anyone choose it. You may do this using the `DisabledOptionsFunc` method. In this example, nobody can collect an order while the counter is closed:

```go title="admin/orders.go" preview="A Shipping method radio with Express chosen and Pickup faded, since it is disabled."

// DeliveryOnly takes no pickup while the counter is closed.
func DeliveryOnly(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).
			DisabledOptionsFunc(func(_ context.Context, value string) bool { return value == "pickup" }),
	)
}

```

The server refuses a disabled option too.

Your function runs for each request and receives each value as text. You may read the user from its context, so you may disable an option for some people only.

## Arranging the options

### Showing the options in a row

By default, the options are stacked. You may put them beside each other using the `Inline` method:

```go title="admin/orders.go" preview="Standard, Express and Pickup beside each other, with Express chosen."

// SingleRow shows the methods beside each other.
func SingleRow(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.ShippingMethod).EnumOptions(shippingMethods...).Inline(),
	)
}

```

### Showing the options in columns

For a longer list, you may split the options into columns using the `Columns` method:

```go title="admin/orders.go" preview="Five statuses in two columns that fill row by row, with Shipped chosen."

// StatusColumns shows the statuses in two columns.
func StatusColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.Status).EnumOptions(models.OrderStatuses...).Columns(2),
	)
}

```

If the form is too narrow, the radio shows fewer columns. To choose the number for each width yourself, use the `ResponsiveColumns` method, as you may for a [checkbox list](checkbox-list.md#responsive-columns). An inline radio ignores its columns.

### Filling the columns from top to bottom

By default, the options fill each row before the next. You may fill the first column before the second using the `GridDirection` method:

```go title="admin/orders.go" preview="Five statuses in two columns that fill from top to bottom, with Shipped chosen."

// DownColumns fills the first column before the second.
func DownColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewRadio(&o.Status).EnumOptions(models.OrderStatuses...).
			Columns(2).GridDirection(schema.GridDirectionColumn),
	)
}

```

## Available methods

A radio also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Choices | `Options`, `EnumOptions` | Supply value and label pairs or enum choices. |
| Yes and no | `Boolean` | Offer both states of a boolean. |
| Starting option | `Default`, `DefaultFunc` | Choose an option in advance on the create page. |
| Details | `Descriptions` | Explain each option under its label. |
| Cards | `Cards` | Draw each option as a card. |
| Icons | `Icons`, `EnumIcons` | Show an icon on each card. |
| Unavailable choices | `DisabledOptionsFunc` | Show options that nobody can choose or save. |
| Row | `Inline` | Put the options beside each other. |
| Columns | `Columns`, `ResponsiveColumns` | Split the options into columns. |
| Fill direction | `GridDirection` | Fill the columns across or down. |
