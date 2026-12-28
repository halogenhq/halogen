# Toggle

Let your team turn a setting on or off with a switch.

## Introduction

A toggle is a switch that your team turns on or off. You may add one by passing a boolean column to `form.NewToggle`:

```go title="admin/products.go" preview="A Featured switch that is on, with a line about the store’s home page under its label."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products features a product on the store's home page.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewToggle(&p.Featured).HelperText("Shown on the store's home page."),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

The field saves `true` while the switch is on and `false` while it is off.

People expect a switch to take effect as soon as they move it. Use one where that is true:

- in a form that [saves by itself](drafts-and-autosave.md)
- in a [toggle column](../tables/editable-columns.md#toggle-column)
- where it shows or hides other fields

In a form with a **Save** button, use a [checkbox](checkbox.md). To show both answers in words, use [toggle buttons](toggle-buttons.md#boolean-options).

Like every field, a toggle also has methods such as `Label` and `HelperText`. You may read about them on the [fields page](fields.md).

## Turning the switch on in advance

By default, the switch starts off on the create page. You may turn it on using the `Default` method:

```go title="admin/products.go" preview="A Featured switch that is on."

// FeaturedForm features a new product unless the user switches it off.
func FeaturedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).Default(true),
	)
}

```

If the answer depends on who is creating the record, pass a function to `DefaultFunc`. In this example, the products that an admin creates start as featured:

```go title="admin/products.go"

// AdminsFeatureForm features an admin's new product unless they say
// otherwise.
func AdminsFeatureForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).DefaultFunc(func(ctx context.Context) (bool, error) {
			return auth.User[models.User](ctx).Role == models.RoleAdmin, nil
		}),
	)
}

```

A default never changes a record that already exists.

## Adding icons

You may show an icon inside the switch using the `OnIcon` and `OffIcon` methods. The icon changes when the switch moves:

```go title="admin/products.go" preview="A Featured switch that is on, with a star inside it."

// StarredForm draws a star in the switch's thumb, struck through while the
// product isn't featured.
func StarredForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).OnIcon(schema.IconStar).OffIcon(schema.IconStarOff),
	)
}

```

## Changing the colors

By default, the switch has your panel's primary color while it is on and is gray while it is off. You may choose other colors using the `OnColor` and `OffColor` methods:

```go title="admin/products.go" preview="A Featured switch that is on, in green."

// ColoredForm colors the switch green while the product is featured and
// red while it isn't.
func ColoredForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).OnColor(schema.ColorSuccess).OffColor(schema.ColorDanger),
	)
}

```

## Placing the label above the switch

By default, the label sits beside the switch. If the other fields in the row have their labels above, you may line them up using the `WithoutInline` method:

```go title="admin/products.go" preview="A Featured label above a switch that is on."

// LabelAboveForm puts the switch under its label.
func LabelAboveForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).WithoutInline(),
	)
}

```

## Requiring the switch to be on

If nobody should save the form with the switch off, use the `Accepted` method. In this example, the gift desk requires every order to be gift-wrapped:

```go title="admin/orders.go"

// GiftDeskForm takes gift orders alone, which the desk wraps.
func GiftDeskForm(o *models.Order) *form.Form {
	return form.New(
		form.NewToggle(&o.GiftWrap).Accepted(),
	)
}

```

The server checks the answer when someone submits the form. If the switch is off, an error appears below it.

:::warning
The `Required` method doesn't do this. A switch that is off still sends `false`, which counts as a value.
:::

### Requiring the switch to be off

You may ask for the opposite using the `Declined` method:

```go title="admin/products.go"

// UnpicturedForm keeps a product off the home page until its photos are in.
func UnpicturedForm(p *models.Product) *form.Form {
	return form.New(
		form.NewToggle(&p.Featured).Declined(),
	)
}

```

If you call both methods on one toggle, the panel doesn't start.

## Available methods

A toggle also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Starting state | `Default`, `DefaultFunc` | Turn the switch on in advance on the create page. |
| Icons | `OnIcon`, `OffIcon` | Show an icon for each state. |
| Colors | `OnColor`, `OffColor` | Color each state. |
| Label position | `WithoutInline` | Put the label above the switch. |
| Agreement | `Accepted` | Require the switch to be on. |
| Refusal | `Declined` | Require the switch to be off. |
