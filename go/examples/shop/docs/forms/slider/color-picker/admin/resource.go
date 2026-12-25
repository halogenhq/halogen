package admin

//#region forms/slider/color-picker-1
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

//#endregion forms/slider/color-picker-1

var panels = halogen.For[models.User]()
