package admin

//#region forms/sections/tabs-9
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// SeeTotals lets an admin see and change what an order costs.
func SeeTotals() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// AdminTotalsForm shows an order's total to the admins alone. The order that
// anyone else creates needs its total from a hook.
func AdminTotalsForm(o *models.Order) *form.Form {
	return form.New(form.NewTabs().
		Tab(form.NewTab("Order").Schema(form.NewTextInput(&o.Number).Required())).
		Tab(form.NewTab("Totals").
			VisibleFor(SeeTotals).
			Schema(form.NewTextInput(&o.Total).Prefix("$").Required().Default(numeric.FromInt(0)))))
}

//#endregion forms/sections/tabs-9
