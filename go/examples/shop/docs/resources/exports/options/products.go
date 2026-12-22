// Package admin holds the products whose export asks for a discount of the page
// "Exporting" (docs/resources/exporting.md).
package admin

import (
	"context"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

//#region resources/exports/9

// PriceListOptions is what the team chooses as it exports the price list.
type PriceListOptions struct {
	// Discount is the percent that the list takes off each price, for a
	// wholesale customer.
	Discount int `json:"discount"`
}

// priceList lists the prices with the discount that the team chose.
func priceList(p *models.Product) *export.Exporter {
	return export.New(
		export.NewColumn(&p.Price).StateOptionsFunc(func(_ context.Context, p *models.Product, options PriceListOptions) any {
			return p.Price.Mul(numeric.FromInt(int64(100-options.Discount))).Div(numeric.FromInt(100), 2)
		}),
	).Options(func(in *PriceListOptions) []form.Component {
		return []form.Component{
			form.NewTextInput(&in.Discount).Suffix("%").Required().MinValue(0).MaxValue(50).Default(0),
		}
	})
}

//#endregion resources/exports/9

// Products is the catalog, whose list downloads as a customer's price list.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Export(priceList).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable(), table.NewTextColumn(&p.Price).Money("USD"))
		})
}
