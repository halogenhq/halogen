// Package admin holds the samples of the Go edition's page "Let users
// reorder records" (docs/go/tables/reordering.md).
package admin

//#region tables/reordering/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories lists the categories in the order of the store's menu, which
// an admin arranges by dragging them.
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
			return form.New(form.NewTextInput(&c.Name).Required())
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).
				WithoutPagination().
				DefaultSort(&c.Position, table.SortDirectionAsc).
				Reorderable(&c.Position)
		})
}

//#endregion tables/reordering/1

//#region tables/reordering/3

// RankingTable puts the category with the highest position on top.
func RankingTable(c *models.Category) *table.Table {
	return table.New(table.NewTextColumn(&c.Name)).
		WithoutPagination().
		DefaultSort(&c.Position, table.SortDirectionDesc).
		Reorderable(&c.Position).
		ReorderDirection(table.SortDirectionDesc)
}

//#endregion tables/reordering/3

var panels = halogen.For[models.User]()
