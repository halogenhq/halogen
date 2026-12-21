// Package admin holds the samples of the page "DateRangePicker"
// (docs/forms/date-time-picker.md) that a panel's package holds.
package admin

//#region forms/date-time-picker/date-range-picker-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the shop's catalog, whose form sets a product's sale: its
// price and the times it runs between.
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
				form.NewTextInput(&p.Slug).
					DeriveFrom(&p.Name, schema.DeriveTransformSlug).
					Required().
					Unique(),
				form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32).Unique(),
				form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
				form.NewTreeSelect(&p.CategoryID, &p.Category, "name", "parent_id").Required(),
				form.NewSection("Sale").Columns(2).Schema(
					form.NewTextInput(&p.SalePrice).Prefix("$").MinValue(0),
					form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
						Label("Runs").
						MinutesStep(15),
				),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/date-time-picker/date-range-picker-1

var panels = halogen.For[models.User]()
