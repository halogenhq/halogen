// Package admin holds the forms/slider examples for Go Shop.
package admin

//#region forms/slider/icon-picker-1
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
				form.NewTextInput(&c.Slug).Required().Unique(),
				form.NewIconPicker(&c.Icon).HelperText("The shelf's icon in the store's menu."),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewIconColumn(&c.Icon), table.NewTextColumn(&c.Name).Searchable())
		})
}

//#endregion forms/slider/icon-picker-1

//#region forms/slider/icon-picker-2

// ShelfIcons builds the category form.
func ShelfIcons(c *models.Category) *form.Form {
	return form.New(
		form.NewIconPicker(&c.Icon).
			Only(schema.IconHeadphones, schema.IconSpeaker, schema.IconWatch, schema.IconCamera),
	)
}

//#endregion forms/slider/icon-picker-2

var panels = halogen.For[models.User]()
