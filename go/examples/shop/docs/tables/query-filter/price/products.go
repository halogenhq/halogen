// Package admin holds the price filter of the Go edition's page
// "QueryFilter" (docs/go/tables/query-filter.md), whose form asks for a
// range of prices.
package admin

//#region tables/query-filter/5
import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// PriceRange is the cheapest and the dearest price a customer asked about,
// in dollars.
type PriceRange struct {
	Min *numeric.Decimal `json:"min"`
	Max *numeric.Decimal `json:"max"`
}

// ProductsTable lists the products, which the team narrows to a range of
// prices.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name).Searchable()).
		Filters(
			table.NewFormQueryFilter("price", func(r *PriceRange) *form.Form {
				return form.New(
					form.NewTextInput(&r.Min).Label("From").Prefix("$").MinValue(0),
					form.NewTextInput(&r.Max).Label("To").Prefix("$").MinValue(0),
				).Columns(2)
			}).
				Label("Price").
				QueryFunc(price).
				IndicatorsFunc(func(_ context.Context, r *PriceRange) []*table.Indicator {
					var chips []*table.Indicator
					if r.Min != nil {
						chips = append(chips, table.NewIndicator("From $"+r.Min.String()).Removing(&r.Min))
					}
					if r.Max != nil {
						chips = append(chips, table.NewIndicator("Up to $"+r.Max.String()).Removing(&r.Max))
					}
					return chips
				}),
		)
}

// price keeps the products from Min to Max dollars, either bound left open.
func price(_ context.Context, query *model.Builder[models.Product], _ *models.User, r *PriceRange) *model.Builder[models.Product] {
	if r.Min != nil {
		query = query.WhereGe("price", *r.Min)
	}
	if r.Max != nil {
		query = query.WhereLe("price", *r.Max)
	}

	return query
}

//#endregion tables/query-filter/5
