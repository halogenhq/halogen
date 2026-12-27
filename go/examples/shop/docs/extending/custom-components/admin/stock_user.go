package admin

//#region extending/custom-components/user-props
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// RestockForm lets an admin move more units with one press.
func RestockForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		StockStepper(&p.Stock, StockStepperProps{Step: 10}).
			PropsFunc(func(ctx context.Context) (any, error) {
				if auth.User[models.User](ctx).Role == models.RoleAdmin {
					return StockStepperProps{Step: 50}, nil
				}

				return StockStepperProps{Step: 10}, nil
			}),
	)
}

//#endregion extending/custom-components/user-props
