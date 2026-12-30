# Checkbox

Let your team answer yes or no with a checkbox, or confirm a statement.

## Introduction

A checkbox lets your team answer yes or no. You may add one by passing a boolean column to `form.NewCheckbox`:

```go title="admin/orders.go" preview="A checked Gift wrap checkbox with a line about the packing slip under its label."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders asks whether the order is a gift.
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
				form.NewCheckbox(&o.GiftWrap).HelperText("Ships without its prices on the packing slip."),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
			)
		})
}

```

A checked box saves `true`, and an unchecked box saves `false`.

A checkbox suits a form that your team saves with a button. If the change is saved at once, use a [toggle](toggle.md). To offer several options, use a [checkbox list](checkbox-list.md). For a boolean column, `make:halogen-resource --generate` writes a checkbox.

Like every field, a checkbox also has methods such as `Label` and `HelperText`. You may read about them on the [fields page](fields.md).

## Checking the box in advance

By default, the box starts unchecked on the create page. You may start with it checked using the `Default` method:

```go title="admin/orders.go" preview="A checked Gift wrap checkbox."

// WrappedByDefault wraps an order unless the user unchecks the box.
func WrappedByDefault(o *models.Order) *form.Form {
	return form.New(
		form.NewCheckbox(&o.GiftWrap).Default(true),
	)
}

```

If the answer depends on who is creating the record, pass a function to `DefaultFunc`. In this example, the box starts checked for an admin:

```go title="admin/orders.go"

// OwnersGiftForm wraps the orders of the owner, who enters the gift orders
// that come by phone.
func OwnersGiftForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCheckbox(&o.GiftWrap).DefaultFunc(func(ctx context.Context) (bool, error) {
			return auth.User[models.User](ctx).Role == models.RoleAdmin, nil
		}),
	)
}

```

A default never changes a record that already exists.

## Requiring the box to be checked

Sometimes nobody should submit a form without agreeing to a statement. You may require this using the `Accepted` method. In this example, an action asks about the refund before it cancels an order:

```go title="admin/cancel_order.go"
form.NewCheckbox(&in.Refunded).
	Label("The customer's payment is refunded").
	Accepted(),
```

The server checks the answer when someone submits the form. If the box isn't checked, an error appears below it.

:::warning
The `Required` method doesn't do this. An unchecked box still sends `false`, which counts as a value.
:::

### Requiring the box to be unchecked

You may ask for the opposite using the `Declined` method. Here, the person who cancels an order must confirm that its parcel hasn't left:

```go title="admin/cancel_order.go"
form.NewCheckbox(&in.Dispatched).
	Label("The parcel has left the warehouse").
	Declined(),
```

This only checks the answer. If the action should look at the parcel itself, check that in the action.

If you call both methods on one checkbox, the panel doesn't start.

## Available methods

A checkbox also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Starting state | `Default`, `DefaultFunc` | Check the box in advance on the create page. |
| Agreement | `Accepted` | Require the box to be checked. |
| Refusal | `Declined` | Require the box to be unchecked. |
