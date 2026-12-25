// Package admin holds the price filter of the page "Filters"
// (docs/tables/filters.md), whose form asks for a range of prices.
package admin

import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/price-range

// PriceRange is the cheapest and the dearest price a customer asked about,
// in dollars.
type PriceRange struct {
	Min *numeric.Decimal `json:"min"`
	Max *numeric.Decimal `json:"max"`
}

//#endregion tables/filters/price-range

//#region tables/filters/query-filter-5

// PriceFilter keeps the products within a range of prices, either end of
// which may be open.
func PriceFilter() *table.FormQueryFilter[PriceRange] {
	return table.NewFormQueryFilter("price", func(r *PriceRange) *form.Form {
		return form.New(
			form.NewTextInput(&r.Min).Label("From").Prefix("$"),
			form.NewTextInput(&r.Max).Label("To").Prefix("$"),
		).Columns(2)
	}).Label("Price").QueryFunc(price)
}

func price(_ context.Context, query *model.Builder[models.Product], _ *models.User, r *PriceRange) (*model.Builder[models.Product], error) {
	if r.Min != nil {
		query = query.WhereGe("price", *r.Min)
	}
	if r.Max != nil {
		query = query.WhereLe("price", *r.Max)
	}

	return query, nil
}

//#endregion tables/filters/query-filter-5

//#region tables/filters/indicators

// PriceChips shows each end of the range as a chip of its own.
func PriceChips() *table.FormQueryFilter[PriceRange] {
	return PriceFilter().IndicatorsFunc(func(_ context.Context, r *PriceRange) []*table.Indicator {
		var chips []*table.Indicator
		if r.Min != nil {
			chips = append(chips, table.NewIndicator("From $"+r.Min.String()).Removing(&r.Min))
		}
		if r.Max != nil {
			chips = append(chips, table.NewIndicator("Up to $"+r.Max.String()).Removing(&r.Max))
		}

		return chips
	})
}

//#endregion tables/filters/indicators

//#region tables/filters/indicator-removable

// PriceChip shows one chip, which clears the whole range.
func PriceChip() *table.FormQueryFilter[PriceRange] {
	return PriceFilter().IndicatorsFunc(func(context.Context, *PriceRange) []*table.Indicator {
		return []*table.Indicator{table.NewIndicator("In the price range").Removable()}
	})
}

//#endregion tables/filters/indicator-removable
