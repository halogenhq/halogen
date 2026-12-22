// Package admin holds the samples of the page "TextInputColumn"
// (docs/tables/editable-columns.md).
package admin

//#region tables/editable-cells/text-input-column-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products counts each product's stock in its row.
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
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewTextInputColumn(&p.Stock).Suffix("units").Width("8rem"),
			)
		})
}

//#endregion tables/editable-cells/text-input-column-1

//#region tables/editable-cells/text-input-column-6

// StockByTen steps the stock by a box of ten.
func StockByTen(p *models.Product) *table.TextInputColumn {
	return table.NewTextInputColumn(&p.Stock).Step(10)
}

//#endregion tables/editable-cells/text-input-column-6

//#region tables/editable-cells/text-input-column-7

// Price edits a product's price in dollars.
func Price(p *models.Product) *table.TextInputColumn {
	return table.NewTextInputColumn(&p.Price).
		Prefix("$").
		Width("9rem")
}

//#endregion tables/editable-cells/text-input-column-7

//#region tables/editable-cells/text-input-column-9

// StockOnSale locks the stock of a product the shop no longer sells.
func StockOnSale(p *models.Product) *table.TextInputColumn {
	return table.NewTextInputColumn(&p.Stock).DisabledFunc(func(product *models.Product) bool {
		return product.Status == models.ProductStatusArchived
	})
}

//#endregion tables/editable-cells/text-input-column-9

// StockAsEmail asks for an email address in a column of numbers, which the
// panel refuses at boot.
func StockAsEmail(p *models.Product) *table.TextInputColumn {
	return table.NewTextInputColumn(&p.Stock).Email()
}

var panels = halogen.For[models.User]()
