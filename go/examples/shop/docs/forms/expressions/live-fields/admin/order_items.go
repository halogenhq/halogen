package admin

//#region forms/expressions/live-fields-3
import (
	"context"
	"errors"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ItemsForm lists an order's lines, each of which starts at its product's
// price.
func ItemsForm(o *models.Order) *form.Form {
	return form.New(
		form.NewHasManyRepeater(&o.Items).Schema(func(i *models.OrderItem) []form.Component {
			return []form.Component{
				form.NewSelect(&i.ProductID).
					Relationship(&i.Product, &i.Product.Name).
					Required().
					AfterStateUpdated(func(ctx context.Context, state *form.State) error {
						return fillUnitPrice(ctx, state, i)
					}),
				form.NewTextInput(&i.Quantity).Required().MinValue(1),
				form.NewTextInput(&i.UnitPrice).Prefix("$").Required(),
			}
		}),
	)
}

// fillUnitPrice starts a line at its product's price, which the team can
// lower for a discount.
func fillUnitPrice(ctx context.Context, state *form.State, i *models.OrderItem) error {
	id, ok := state.Get(&i.ProductID)
	if !ok {
		return nil
	}
	product, err := model.Find[models.Product](ctx, id)
	if _, missing := errors.AsType[*db.NotFoundError](err); missing {
		return nil
	}
	if err != nil {
		return err
	}
	state.Set(&i.UnitPrice, product.Price)

	return nil
}

//#endregion forms/expressions/live-fields-3
