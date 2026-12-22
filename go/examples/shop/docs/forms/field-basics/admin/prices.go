package admin

//#region forms/fields/access
import (
	"context"

	"go.laravel.com/auth"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

func managePrices() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

func Prices(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Cost).VisibleFor(managePrices),
		form.NewTextInput(&p.Price).EditableFor(managePrices),
	)
}

//#endregion forms/fields/access
