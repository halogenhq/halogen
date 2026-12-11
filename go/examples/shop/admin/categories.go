package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories is the catalog's shelves. A category is a few fields, so the
// list creates and edits them in its modal, with no page of their own.
func Categories() *halogen.Resource[models.Category, models.User] {
	return halogen.NewResource[models.Category, models.User]().
		Simple().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Slug).
					DeriveFrom(&c.Name, schema.DeriveTransformSlug).
					Required().
					MaxLength(255).
					Unique(),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Sortable().Searchable())
		})
}
