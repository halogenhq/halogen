package admin

//#region forms/icon-picker/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories picks the icon of a category.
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
				form.NewIconPicker(&c.Icon).HelperText("The shelf's icon in the store's menu."),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
			)
		})
}

//#endregion forms/icon-picker/1

var panels = halogen.For[models.User]()
