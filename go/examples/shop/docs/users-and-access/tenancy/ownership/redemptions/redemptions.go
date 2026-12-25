// Package admin holds the samples for docs/users/tenancy.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/docs/users-and-access/tenancy/ownership/models"
)

//#region users-and-access/tenancy/ownership-parent

// Redemptions are the coupons that the store's customers used.
func Redemptions() *halogen.Resource[models.Redemption, models.User] {
	return panels.NewResource[models.Redemption]().
		Policy(redemptionPolicy).
		TenantOwnershipRelationship(func(r *models.Redemption) **models.Coupon { return &r.Coupon }).
		Form(func(r *models.Redemption) *form.Form {
			return form.New(
				form.NewSelect(&r.CouponID).Relationship(&r.Coupon, &r.Coupon.Code).Required(),
				form.NewTextInput(&r.CustomerEmail).Email().Required(),
			)
		}).
		Table(func(r *models.Redemption) *table.Table {
			return table.New(table.NewTextColumn(&r.CustomerEmail))
		})
}

//#endregion users-and-access/tenancy/ownership-parent
