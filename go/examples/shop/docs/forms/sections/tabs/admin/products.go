// Package admin holds the samples of the page "Tabs"
// (docs/forms/sections.md) that a panel's package holds.
package admin

//#region forms/sections/tabs-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose form splits a product's fields into tabs.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTabs().
				Tab(form.NewTab("Details").Icon(schema.IconInfo).Schema(
					form.NewTextInput(&p.Name).Required().MaxLength(255),
					form.NewTextInput(&p.Slug).Required().Unique(),
					form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Required(),
					form.NewRichEditor(&p.Description),
				)).
				Tab(form.NewTab("Pricing").Icon(schema.IconTag).Columns(3).Schema(
					form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
					form.NewTextInput(&p.SKU).Required().MaxLength(32).Unique(),
					form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
				)).
				Tab(form.NewTab("Specifications").Icon(schema.IconPackage).Schema(
					form.NewKeyValue(&p.Specifications).KeyLabel("Specification"),
				)))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/sections/tabs-1

var panels = halogen.For[models.User]()
