package admin

//#region infolists/entry-basics/18
import (
	"context"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"

	"shop/models"
	"shop/policies"
)

// PurchasingInfolist shows the cost and the margin of a product that has a
// cost, to the admins alone.
func PurchasingInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		form.NewSection("Purchasing").
			VisibleFor(policies.ViewProductCost).
			VisibleFunc(func(p *models.Product) bool { return p.Cost != nil }).
			Schema(
				entries.NewTextEntry(&p.Cost).Money("USD"),
				entries.NewComputedTextEntry("margin", func(_ context.Context, p *models.Product) *numeric.Decimal {
					if p.Cost == nil {
						return nil
					}
					return new(p.Price.Sub(*p.Cost))
				}).Money("USD"),
			),
	)
}

//#endregion infolists/entry-basics/18
