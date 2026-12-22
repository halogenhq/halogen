// Package admin holds the samples of docs/forms/color-picker.md.
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/slider/color-picker-1

// AccentForm picks the category's color.
func AccentForm(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color),
	)
}

//#endregion forms/slider/color-picker-1

//#region forms/slider/color-picker-3

// OklchAccentForm saves the color as OKLCH.
func OklchAccentForm(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Format(schema.ColorFormatOKLCH),
	)
}

//#endregion forms/slider/color-picker-3

//#region forms/slider/color-picker-alpha

// TranslucentAccentForm takes a color that lets others show through.
func TranslucentAccentForm(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Alpha(),
	)
}

//#endregion forms/slider/color-picker-alpha

//#region forms/slider/color-picker-4

// ShelfColorsForm suggests the store's colors.
func ShelfColorsForm(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Swatches("#1d4ed8", "#16a34a", "#ea580c"),
	)
}

//#endregion forms/slider/color-picker-4

//#region forms/slider/color-picker-5

// BlueAccentForm starts a category in blue.
func BlueAccentForm(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Default("#1d4ed8"),
	)
}

//#endregion forms/slider/color-picker-5
