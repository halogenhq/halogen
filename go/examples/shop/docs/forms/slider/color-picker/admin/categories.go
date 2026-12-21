// Package admin holds the forms/slider examples for Go Shop.
package admin

//#region forms/slider/color-picker-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories returns the shop's category resource.
func Categories() *halogen.Resource[models.Category, models.User] {
	return panels.NewResource[models.Category]().
		Simple().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Slug).DeriveFrom(&c.Name, schema.DeriveTransformSlug).Required().Unique(),
				form.NewColorPicker(&c.Color).
					Swatches("#1d4ed8", "#0891b2", "#7c3aed", "#16a34a", "#ea580c", "#db2777").
					HelperText("The shelf's accent on the store."),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable(), table.NewColorColumn(&c.Color).Label("Accent"))
		})
}

//#endregion forms/slider/color-picker-1

//#region forms/slider/color-picker-3

// ThemeAccent builds the category form.
func ThemeAccent(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Format(schema.ColorFormatOKLCH),
	)
}

//#endregion forms/slider/color-picker-3

//#region forms/slider/color-picker-4

// ShelfColors builds the category form.
func ShelfColors(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Swatches("#1d4ed8", "#16a34a", "#ea580c"),
	)
}

//#endregion forms/slider/color-picker-4

//#region forms/slider/color-picker-5

// BlueAccent builds the category form.
func BlueAccent(c *models.Category) *form.Form {
	return form.New(
		form.NewColorPicker(&c.Color).Default("#1d4ed8"),
	)
}

//#endregion forms/slider/color-picker-5

var panels = halogen.For[models.User]()
