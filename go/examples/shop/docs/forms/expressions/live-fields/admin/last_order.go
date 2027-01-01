package admin

//#region forms/expressions/add-items
import (
	"context"
	"errors"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// LastOrderForm starts an order at the lines of the customer's last one.
func LastOrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, &o.Customer.Name).
			Required().
			AfterStateUpdated(func(ctx context.Context, state *form.State) error {
				return repeatLastOrder(ctx, state, o)
			}),
		form.NewHasManyRepeater(&o.Items).Schema(func(i *models.OrderItem) []form.Component {
			return []form.Component{
				form.NewSelect(&i.ProductID).Relationship(&i.Product, &i.Product.Name).Required(),
				form.NewTextInput(&i.Quantity).Required().Default(1),
				form.NewTextInput(&i.UnitPrice).Prefix("$").Required(),
			}
		}),
	)
}

func repeatLastOrder(ctx context.Context, state *form.State, o *models.Order) error {
	customer, _ := state.Get(&o.CustomerID)
	last, err := model.Query[models.Order]().
		With("items").
		WhereEq("customer_id", customer).
		OrderByDesc("placed_at").
		First(ctx)
	if _, missing := errors.AsType[*db.NotFoundError](err); missing {
		return nil
	}
	if err != nil {
		return err
	}

	for _, line := range state.Items(&o.Items) {
		if line.ProductID == 0 {
			state.RemoveItem(line)
		}
	}
	if len(state.Items(&o.Items)) > 0 {
		return nil
	}
	for _, item := range last.Items {
		if line, ok := state.AddItem(&o.Items); ok {
			state.Set(&line.ProductID, item.ProductID)
			state.Set(&line.UnitPrice, item.UnitPrice)
		}
	}

	return nil
}

//#endregion forms/expressions/add-items
