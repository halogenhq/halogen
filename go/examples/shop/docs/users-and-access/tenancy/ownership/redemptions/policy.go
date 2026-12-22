package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/docs/users-and-access/tenancy/ownership/models"
)

var panels = halogen.For[models.User]()

func everyone(context.Context, *models.User) error { return nil }

func admins(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

var redemptionPolicy = halogen.Policy[models.Redemption, models.User]{
	ViewAny: func() auth.Ability[models.User] { return everyone },
	Create:  func() auth.Ability[models.User] { return admins },
	Update:  func(*models.Redemption) auth.Ability[models.User] { return admins },
	Delete:  func(*models.Redemption) auth.Ability[models.User] { return admins },
}
