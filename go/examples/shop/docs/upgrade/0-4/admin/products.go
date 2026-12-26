package admin

//#region upgrade/0-4/form-filter
import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// PriceCap is the dearest price a customer asked about, in dollars.
type PriceCap struct {
	Max *numeric.Decimal `json:"max"`
}

// PriceFilter keeps the products up to a price.
func PriceFilter() *table.FormQueryFilter[PriceCap] {
	return table.NewFormQueryFilter("price", func(p *PriceCap) *form.Form {
		return form.New(form.NewTextInput(&p.Max).Label("Up to").Prefix("$").MinValue(0))
	}).QueryFunc(func(_ context.Context, query *model.Builder[models.Product], _ *models.User, input *PriceCap) (*model.Builder[models.Product], error) {
		if input.Max == nil {
			return query, nil
		}

		return query.WhereLe("price", *input.Max), nil
	})
}

//#endregion upgrade/0-4/form-filter
