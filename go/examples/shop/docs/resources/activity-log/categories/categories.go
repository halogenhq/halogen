// Package admin holds the categories, whose writes the activity log leaves out,
// for docs/resources/activity-log.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories is the catalog's sections, whose writes the log leaves out.
func Categories() *halogen.Resource[models.Category, models.User] {
	return panels.NewResource[models.Category]().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		//#region resources/activity-log/without
		WithoutActivityLog().
		//#endregion resources/activity-log/without
		Form(func(c *models.Category) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

var panels = halogen.For[models.User]()
