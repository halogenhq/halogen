package admin

//#region tutorial/products/10
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories edits the catalog tree in modals.
func Categories() *halogen.Resource[models.Category, models.User] {
	return halogen.NewResource[models.Category, models.User]().
		Simple().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		NavigationIcon(schema.IconFolderTree).
		NavigationGroup("Catalog").
		NavigationSort(2).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Slug).
					DeriveFrom(&c.Name, schema.DeriveTransformSlug).
					Required().
					MaxLength(255).
					Unique(),
				form.NewTreeSelect(&c.ParentID, &c.Parent, "name", "parent_id").
					Label("Parent").
					IgnoreRecord(),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name).Sortable().Searchable(),
				table.NewRelationshipTextColumn(&c.Parent, "name").
					Label("Parent").
					Placeholder("Top level"),
				table.NewCountTextColumn(&c.Products).Label("Products").Sortable(),
			)
		})
}

//#endregion tutorial/products/10
