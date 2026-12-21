// Package admin holds the sample of the page "Declarations, the schema and
// the renderer" (docs/getting-started/how-it-works.md) that a panel's
// package holds.
package admin

//#region getting-started/how-it-works/schema-and-renderers-1
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ProductForm binds a product's SKU and its category.
func ProductForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32),
		form.NewSelect(&p.CategoryID).
			Relationship(&p.Category, "name").
			Label("Category").
			Searchable().
			Required(),
	)
}

//#endregion getting-started/how-it-works/schema-and-renderers-1
