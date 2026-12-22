package admin

import (
	"halogenhq.dev/halogen/accounts"

	registration "shop/docs/users-and-access/registration/admin"
	"shop/models"
)

// RegisterPage returns the sign-up page of registration.md.
func RegisterPage() *accounts.Registration[models.User] {
	return registration.RegisterPage()
}
