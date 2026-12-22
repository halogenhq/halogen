// Package admin holds the samples for docs/users/authorization.md.
package admin

//#region users-and-access/authorization/field-authorization-1
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

func setsStatus() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// StatusForm lets the admins alone set the status and the shipping date.
func StatusForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Required().MaxLength(20),
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).EditableFor(setsStatus),
		form.NewDateTimePicker(&o.ShippedAt).VisibleFor(setsStatus),
	)
}

//#endregion users-and-access/authorization/field-authorization-1
