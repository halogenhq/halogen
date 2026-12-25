package admin

import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/tenancy"

	"shop/docs/users-and-access/tenancy/ownership/models"
)

//#region integrations/http-api/related-keys

// OfTheStore takes a redemption only of a coupon of the current store.
func OfTheStore(redemptions *Resource[models.Redemption]) *Resource[models.Redemption] {
	return redemptions.RulesFunc(func(r *models.Redemption) *int64 { return &r.CouponID },
		func(ctx context.Context, _ *models.Redemption) ([]validation.Rule, error) {
			store, _ := tenancy.Key[int64](ctx)
			return []validation.Rule{model.Exists[models.Coupon]("id").Where("store_id", store)}, nil
		})
}

//#endregion integrations/http-api/related-keys
