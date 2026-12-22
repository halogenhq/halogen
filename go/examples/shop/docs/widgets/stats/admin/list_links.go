package admin

import (
	"context"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

//#region widgets/stats/15

// ListLinks leads the pending orders to the list's Pending tab, and the
// archived products and the low stock to the list with a filter.
func ListLinks(ctx context.Context) ([]*widgets.Stat, error) {
	pending, err := widgets.NewListURL(Orders()).Tab("pending").URL(ctx)
	if err != nil {
		return nil, err
	}
	archived, err := widgets.NewListURL(Products()).
		Filter(func(p *models.Product) *models.ProductStatus { return &p.Status }, models.ProductStatusArchived).
		URL(ctx)
	if err != nil {
		return nil, err
	}
	low, err := widgets.NewListURL(Products()).FilterNamed("low_stock", "true").URL(ctx)
	if err != nil {
		return nil, err
	}

	return []*widgets.Stat{
		widgets.NewStat("Pending", 12).URL(pending),
		widgets.NewStat("Archived", 3).URL(archived),
		widgets.NewStat("Low on stock", 4).URL(low),
	}, nil
}

//#endregion widgets/stats/15
