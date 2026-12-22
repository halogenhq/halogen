package admin

//#region users-and-access/policies/records
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

func adminsOnly() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// ProductPolicy also decides who reads a product, its history and the trash.
func ProductPolicy() halogen.Policy[models.Product, models.User] {
	return halogen.Policy[models.Product, models.User]{
		ViewAny:      policies.ViewAnyProducts,
		Create:       policies.CreateProduct,
		Update:       policies.UpdateProduct,
		Delete:       policies.DeleteProduct,
		View:         viewProduct,
		ViewActivity: func(*models.Product) auth.Ability[models.User] { return adminsOnly() },
		Restore:      func(*models.Product) auth.Ability[models.User] { return adminsOnly() },
		ForceDelete:  forceDeleteProduct,
	}
}

func viewProduct(product *models.Product) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin || product.Status != models.ProductStatusArchived)
	}
}

func forceDeleteProduct(*models.Product) auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return auth.Allow(false) }
}

//#endregion users-and-access/policies/records
