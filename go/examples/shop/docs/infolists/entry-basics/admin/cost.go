package admin

import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
	"shop/policies"
)

// CostInfolist shows what the shop pays for a product to the admins alone.
func CostInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/entry-basics/10
		entries.NewTextEntry(&p.Cost).
			Money("USD").
			VisibleFor(policies.ViewProductCost),
		//#endregion infolists/entry-basics/10
	)
}
