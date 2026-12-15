package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories is the catalog's shelves, in a tree, in the order of the
// store's menu, which an admin arranges from the list. A category is a few
// fields, so the list creates and edits them in its modal, with no page of
// their own.
func Categories() *halogen.Resource[models.Category, models.User] {
	return halogen.NewResource[models.Category, models.User]().
		Simple().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
			Reorder: policies.ReorderCategories,
		}).
		NavigationIcon(schema.IconFolderTree).
		NavigationGroup(catalog).
		NavigationSort(2).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		BeforeReorder(topLevelFirst).
		AfterReorder(announceFirst).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Slug).
					DeriveFrom(&c.Name, schema.DeriveTransformSlug).
					Required().
					MaxLength(255).
					Unique(),
				form.NewColorPicker(&c.Color).HelperText("The shelf's accent on the store."),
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
			).WithoutPagination().
				DefaultSort(&c.Position, table.SortDirectionAsc).
				Reorderable(&c.Position)
		})
}
