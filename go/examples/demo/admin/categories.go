package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// Categories is the magazine's sections, found by their slugs in URLs: a
// list that searches and sorts them by name, and the form that names them.
func Categories() *halogen.Resource[models.Category, models.User] {
	return halogen.NewResource[models.Category, models.User]().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			View:    policies.ViewCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Slug).Required().MaxLength(255),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name).Sortable().Searchable(),
				table.NewTextColumn(&c.Slug),
			)
		})
}
