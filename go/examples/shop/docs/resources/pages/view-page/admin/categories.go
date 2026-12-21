package admin

//#region resources/pages/view-page-5
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories reads a category in a modal over the list.
func Categories() *Resource[models.Category] {
	return panels.NewResource[models.Category]().
		Simple().
		Policy(Policy[models.Category]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Form(func(c *models.Category) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		}).
		RecordActions(action.NewActionGroup(
			action.NewViewAction().InModal(),
			action.NewEditAction(),
			action.NewDeleteAction(),
		))
}

//#endregion resources/pages/view-page-5

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)
