// Package admin holds the samples of the page "Checkbox"
// (docs/forms/checkbox.md).
package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/toggle/checkbox-1

// GiftWrapForm asks whether the order is a gift.
func GiftWrapForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCheckbox(&o.GiftWrap).HelperText("Ships without its prices on the packing slip."),
	)
}

//#endregion forms/toggle/checkbox-1

//#region forms/toggle/checkbox-3

// WrappedByDefault wraps an order unless the user unchecks the box.
func WrappedByDefault(o *models.Order) *form.Form {
	return form.New(
		form.NewCheckbox(&o.GiftWrap).Default(true),
	)
}

//#endregion forms/toggle/checkbox-3

//#region forms/toggle/checkbox-default-with

// OwnersGiftForm wraps the orders of the owner, who enters the gift orders
// that come by phone.
func OwnersGiftForm(o *models.Order) *form.Form {
	return form.New(
		form.NewCheckbox(&o.GiftWrap).DefaultFunc(func(ctx context.Context) (bool, error) {
			return auth.User[models.User](ctx).Role == models.RoleAdmin, nil
		}),
	)
}

//#endregion forms/toggle/checkbox-default-with
