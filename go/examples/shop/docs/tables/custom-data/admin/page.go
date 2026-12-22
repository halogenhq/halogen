package admin

//#region tables/custom-data/page
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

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
	return halogen.NewPage[struct{}]("Shipping rates", policies.ViewPanel).Table(source)
}

//#endregion tables/custom-data/page
