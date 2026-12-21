// Package admin holds the samples of the page "CodeEditor"
// (docs/forms/rich-editor.md) that a panel's package holds.
package admin

//#region forms/rich-editor/code-editor-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose form ends in the JSON-LD that a product's
// store page adds to its own.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).Required().Unique(),
				form.NewTextInput(&p.SKU).Required().MaxLength(32).Unique(),
				form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
				form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Required(),
				form.NewCodeEditor(&p.StructuredData).
					Label("Structured data").
					Language(schema.LanguageJSON).
					HelperText("JSON-LD that the product page adds to its own.").
					ColumnSpanFull(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/rich-editor/code-editor-1

//#region forms/rich-editor/code-editor-3

// StructuredDataForm starts a new product's structured data with its
// vocabulary.
func StructuredDataForm(p *models.Product) *form.Form {
	return form.New(
		form.NewCodeEditor(&p.StructuredData).
			Language(schema.LanguageJSON).
			Default(`{ "@context": "https://schema.org" }`),
	)
}

//#endregion forms/rich-editor/code-editor-3

var panels = halogen.For[models.User]()
