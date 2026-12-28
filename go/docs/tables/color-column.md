# Color Column

Show a swatch beside each color and let your team copy the values.

## Introduction

A color column shows a swatch beside a CSS color such as `#2563eb`. Pass a field that holds one color or a list to `table.NewColorColumn`:

```go title="admin/products.go" preview="Two products with a Colors column: two swatches for the headphones and one for the earbuds, each beside its hex code."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products shows the colors a product comes in.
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
				form.NewTextInput(&p.Name).Required(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
				table.NewColorColumn(&p.Colors),
			)
		})
}

```

The code beside the swatch helps your team tell similar shades apart. If the field holds a single color, you may also let them [search](searching.md) for its code using `Searchable`.

## Copying several colors

If your team needs the colors for a product page, you may add a copy button using `Copyable`. It copies every color in the cell, separated by a comma and a space.

By default, swatches stay on one line. If the field holds a list, you may let it continue on another line using `Wrap`:

```go title="admin/products.go" preview="A Comes in column with three swatches and their codes in the first row, one in the second and a copy button on each row."
table.NewColorColumn(&p.Colors).
	Label("Comes in").
	Copyable().
	Wrap(),
```

## Available methods

A color column also has the [methods that columns share](columns.md).

| Option | Method | Does |
|---|---|---|
| Colors | `NewColorColumn` | Show a swatch and the text of each color. |
| Clipboard | `Copyable` | Copy all the color values in the cell. |
| Wrapping | `Wrap` | Let swatches take more than one line. |
