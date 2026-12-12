package admin

//#region tables/custom-data/2
import (
	"cmp"
	"context"
	"slices"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// CarrierRates fetches the services available to this user in one request.
type CarrierRates func(context.Context, *models.User) ([]ShippingRate, error)

// Capabilities lists the fields the carrier's rates can be ordered by.
func (CarrierRates) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"price", "service"}}
}

// Records orders the full quote before selecting the requested page.
func (fetch CarrierRates) Records(ctx context.Context, query halogen.SourceQuery, user *models.User) (halogen.SourcePage[ShippingRate], error) {
	rates, err := fetch(ctx, user)
	if err != nil {
		return halogen.SourcePage[ShippingRate]{}, err
	}
	rows := slices.Clone(rates)
	slices.SortFunc(rows, func(a, b ShippingRate) int {
		for _, level := range query.Sort {
			order := cmp.Compare(a.Service, b.Service)
			if level.Name == "price" {
				order = a.Price.Cmp(b.Price)
			}
			if order != 0 {
				if level.Descending {
					return -order
				}
				return order
			}
		}
		return 0
	})
	start := min(query.Offset(), len(rows))
	end := start + min(query.PerPage, len(rows)-start)
	return halogen.SourcePage[ShippingRate]{Rows: rows[start:end], Total: new(len(rows))}, nil
}

// ShippingRatesPage lists the cheapest service first.
func ShippingRatesPage(fetch CarrierRates) *halogen.Page[struct{}, models.User] {
	source := halogen.NewSourceTable(fetch,
		func(r *ShippingRate) *string { return &r.Service },
		func(r *ShippingRate) *table.Table {
			return table.New(
				table.NewTextColumn(&r.Service),
				table.NewTextColumn(&r.Price).Money("USD").Sortable(),
				table.NewTextColumn(&r.Days).Numeric(0).Suffix(" days"),
			).DefaultSort(&r.Price, table.SortDirectionAsc).Paginated(2, 10, 25)
		},
	)
	return halogen.NewPage[struct{}, models.User]("Shipping rates", policies.ViewPanel).Table(source)
}

//#endregion tables/custom-data/2
