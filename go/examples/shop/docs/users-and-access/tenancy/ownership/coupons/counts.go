package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	"shop/docs/users-and-access/tenancy/ownership/models"
)

//#region users-and-access/tenancy/outside-a-request

// CouponCounts counts the coupons of each store, by the store's slug. The
// panel is the one that registers the resource.
func CouponCounts(ctx context.Context, panel *halogen.Panel[models.User], coupons *halogen.Resource[models.Coupon, models.User]) (map[string]int, error) {
	stores, err := model.Query[models.Store]().Get(ctx)
	if err != nil {
		return nil, err
	}
	counts := map[string]int{}
	for _, store := range stores {
		inStore, err := panel.InTenant(ctx, &store)
		if err != nil {
			return nil, err
		}
		query, err := coupons.ScopedQuery(inStore)
		if err != nil {
			return nil, err
		}
		if counts[store.Slug], err = query.Count(inStore); err != nil {
			return nil, err
		}
	}

	return counts, nil
}

//#endregion users-and-access/tenancy/outside-a-request
