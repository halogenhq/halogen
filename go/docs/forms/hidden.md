# Hidden

Carry a value through a form without showing a control, or let the server set it when creating the record.

## Introduction

A hidden field holds a value without showing an input. In this example, customers collect the orders that the shop takes at the counter. Each order starts with that shipping method, which you set using `Default`:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders takes the orders that customers collect.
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
				form.NewHidden(&o.ShippingMethod).Default(models.ShippingMethodPickup),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
			)
		})
}

```

If a request leaves out the field when it creates an order, Halogen uses the default. On the edit page, the field holds the shipping method of the order.

:::warning
The browser sends a hidden field like any other, so the user may change its value. If only some users may change it, use [field authorization](../users/authorization.md). If nobody may, [set the value on the server](#setting-a-value-on-the-server).
:::

## Keeping a value for another field

Sometimes another field fills in the value. For example, a [file upload](file-upload.md#keeping-file-names) may keep the original name of a file in a second column. That column needs a field in the form, and your team doesn't need to see it:

```go title="admin/products.go"

// ManualForm builds the product form.
func ManualForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).AcceptedFileTypes("application/pdf").StoreFileNamesIn(&p.ManualName),
		form.NewHidden(&p.ManualName),
	)
}

```

## Setting a value on the server

Suppose you want to record who took an order by phone. Pass a function that returns the signed-in user's ID to `FillOnCreateFunc`:

```go title="admin/orders.go"
form.NewHidden(&o.UserID).FillOnCreateFunc(func(ctx context.Context) (*int64, error) {
	return &auth.User[models.User](ctx).ID, nil
}),
```

This field isn't part of the page. When someone creates an order, Halogen saves the value that your function returns, whatever the request sends. An edit doesn't change it.

## Calculating a default

If you only need a starting value, you may calculate a [default](fields.md#setting-a-default) using `DefaultFunc`. In this example, the notes of a phone order start with the name of the person who takes the call:

```go title="admin/orders.go"
form.NewHidden(&o.Notes).DefaultFunc(func(ctx context.Context) (*string, error) {
	return new("Taken by " + auth.User[models.User](ctx).Name), nil
}),
```

A field may have a default or a value that the server sets, but not both.

## Available methods

A hidden field also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Field | `NewHidden` | Carry a column's value without showing an input. |
| Suggested value | `Default`, `DefaultFunc` | Start with a fixed or calculated value on creation. |
| Server value | `FillOnCreateFunc` | Set the value on the server once, when creating the record. |
