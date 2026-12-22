package admin

//#region resources/labels-and-urls/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories sits under the products in the Catalog group, with an open
// folder while one of its pages is open.
func Categories(products *halogen.Resource[models.Product, models.User]) *halogen.Resource[models.Category, models.User] {
	return panels.NewResource[models.Category]().
		Simple().
		NavigationIcon(schema.IconFolderTree).
		NavigationActiveIcon(schema.IconFolderOpen).
		NavigationGroup(catalog).
		NavigationParentItem(products).
		NavigationSort(2).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		Form(func(c *models.Category) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required())
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name))
		})
}

//#endregion resources/labels-and-urls/3
