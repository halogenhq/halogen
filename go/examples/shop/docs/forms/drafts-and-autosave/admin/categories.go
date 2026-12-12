// Package admin holds the samples of the Go edition's page "Keep drafts and
// autosave" (docs/go/forms/drafts-and-autosave.md) that a panel's package
// holds.
package admin

//#region forms/drafts-and-autosave/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories is the catalog's categories, whose short form keeps its
// buttons below its fields.
func Categories() *halogen.Resource[models.Category, models.User] {
	return halogen.NewResource[models.Category, models.User]().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		WithoutStickyFormActions().
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Slug).Required().MaxLength(255).Unique(),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

//#endregion forms/drafts-and-autosave/1
