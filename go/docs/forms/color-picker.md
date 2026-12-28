# Color Picker

Let your team pick a color or type its code.

## Introduction

A color picker lets your team choose a color, and saves its code in a text column:

```go title="admin/categories.go" preview="An open Color picker with blue chosen and the input holding #1d4ed8."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories picks the color of a category.
func Categories() *halogen.Resource[models.Category, models.User] {
	return panels.NewResource[models.Category]().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewColorPicker(&c.Color),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
			)
		})
}

```

The square in the input opens the picker. If someone already knows the code, they may type it instead.

By default, the column holds a hexadecimal code such as `#1d4ed8`. The server refuses text that isn't a color in that format. If the column is nullable, the input also has a button to clear the color.

Like every field, a color picker has methods for its [label, help and required mark](fields.md).

## Changing the format

You may save the color in another notation using the `Format` method. In this example, the store's theme expects OKLCH:

```go title="admin/categories.go" preview="A Color input holding oklch(0.488 0.243 264.376)."

// OklchAccentForm saves the color as OKLCH.
func OklchAccentForm(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Format(schema.ColorFormatOKLCH),
	)
}

```

You may choose from these formats:

| Format | In code | Example |
|---|---|---|
| Hexadecimal | `ColorFormatHex` | `#f59e0b` |
| RGB | `ColorFormatRGB` | `rgb(245 158 11)` |
| HSL | `ColorFormatHSL` | `hsl(37.69 92.13% 50.2%)` |
| OKLCH | `ColorFormatOKLCH` | `oklch(0.7686 0.1647 70.08)` |

The constants are in the `schema` package. A picker takes one format and refuses the others.

## Choosing transparency

If the color may be see-through, you may add a slider for its transparency using `Alpha`:

```go title="admin/categories.go" preview="An open Color picker with a second slider for transparency, holding #1d4ed880."

// TranslucentAccentForm takes a color that lets others show through.
func TranslucentAccentForm(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Alpha(),
	)
}

```

The transparency becomes part of the code, as in `#1d4ed880` or `rgb(29 78 216 / 0.5)`. Without this method, the picker only offers solid colors, but the server still accepts a transparent one.

## Suggesting colors

If your store has its own colors, you may show them in the picker using `Swatches`:

```go title="admin/categories.go" preview="An open Color picker with blue, green and orange swatches at the bottom."

// ShelfColorsForm suggests the store's colors.
func ShelfColorsForm(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Swatches("#1d4ed8", "#16a34a", "#ea580c"),
	)
}

```

Your team chooses one of them with a click. They may still pick any other color.

## Setting a default value

You may start the create page with a color using the `Default` method:

```go title="admin/categories.go" preview="A Color input filled with #1d4ed8 on the create page."

// BlueAccentForm starts a category in blue.
func BlueAccentForm(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Default("#1d4ed8"),
	)
}

```

If the color depends on who opens the form, pass a function to `DefaultFunc`. A [default](fields.md#setting-a-default) never changes a record that already exists.

## Available methods

A color picker also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Color | `NewColorPicker` | Pick a color and save its code. |
| Notation | `Format` | Save RGB, HSL or OKLCH instead of hexadecimal. |
| Transparency | `Alpha` | Show a slider for transparency. |
| Palette | `Swatches` | Suggest colors in the picker. |
| Initial value | `Default`, `DefaultFunc` | Prefill the create page. |
