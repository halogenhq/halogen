// Package admin holds the samples of the page "Tree" (docs/tables/tree.md).
package admin

//#region tables/tree/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories lists each category under its parent.
func Categories() *halogen.Resource[models.Category, models.User] {
	return panels.NewResource[models.Category]().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
			Reorder: policies.ReorderCategories,
		}).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required(),
				form.NewTreeSelect(&c.ParentID, &c.Parent, &c.Parent.Name, &c.Parent.ParentID).
					Label("Parent").
					IgnoreRecord(),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).
				WithoutPagination().
				DefaultSort(&c.Position, table.SortDirectionAsc).
				Tree(&c.Parent)
		})
}

//#endregion tables/tree/1

//#region tables/tree/reorder

// MenuTable lets an admin drag the categories into the order of the store's
// menu, and from one parent to another.
func MenuTable(c *models.Category) *table.Table {
	return table.New(table.NewTextColumn(&c.Name)).
		WithoutPagination().
		DefaultSort(&c.Position, table.SortDirectionAsc).
		Tree(&c.Parent).
		Reorderable(&c.Position)
}

//#endregion tables/tree/reorder

//#region tables/tree/max-depth

// TwoLevelsTable keeps the menu at two levels.
func TwoLevelsTable(c *models.Category) *table.Table {
	return table.New(table.NewTextColumn(&c.Name)).
		WithoutPagination().
		DefaultSort(&c.Position, table.SortDirectionAsc).
		Tree(&c.Parent).
		MaxDepth(2).
		Reorderable(&c.Position)
}

//#endregion tables/tree/max-depth

var panels = halogen.For[models.User]()
