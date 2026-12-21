// Package admin holds the samples for docs/users-and-access/tenancy.md.
package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/docs/users-and-access/tenancy/ownership/models"
)

//#region users-and-access/tenancy/ownership-2

func everyone(context.Context, *models.User) error { return nil }

func admins(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

// Coupons are the selected store's discount codes, which its admins write.
func Coupons() *halogen.Resource[models.Coupon, models.User] {
	return panels.NewResource[models.Coupon]().
		Policy(halogen.Policy[models.Coupon, models.User]{
			ViewAny: func() auth.Ability[models.User] { return everyone },
			Create:  func() auth.Ability[models.User] { return admins },
			Update:  func(*models.Coupon) auth.Ability[models.User] { return admins },
			Delete:  func(*models.Coupon) auth.Ability[models.User] { return admins },
		}).
		TenantOwnershipRelationship(func(c *models.Coupon) *int64 { return &c.StoreID }).
		RecordTitleAttribute(func(c *models.Coupon) *string { return &c.Code }).
		Form(func(c *models.Coupon) *form.Form {
			return form.New(
				form.NewTextInput(&c.Code).Required().MaxLength(32).Unique(),
				form.NewTextInput(&c.PercentOff).Integer().Required().MinValue(1).MaxValue(100),
			)
		}).
		Table(func(c *models.Coupon) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Code).Searchable(),
				table.NewTextColumn(&c.PercentOff).Suffix("%"),
			)
		})
}

//#endregion users-and-access/tenancy/ownership-2

var panels = halogen.For[models.User]()
