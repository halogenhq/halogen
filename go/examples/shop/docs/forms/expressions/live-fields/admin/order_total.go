package admin

//#region forms/expressions/running-total
import (
	"context"
	"time"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// TotalForm adds up an order's lines while someone fills them in.
func TotalForm(o *models.Order) *form.Form {
	return form.New(
		form.NewHasManyRepeater(&o.Items).
			Schema(func(i *models.OrderItem) []form.Component {
				return []form.Component{
					form.NewSelect(&i.ProductID).
						Relationship(&i.Product, &i.Product.Name).
						Label("Product").
						Required(),
					form.NewTextInput(&i.Quantity).Required().MinValue(1),
					form.NewTextInput(&i.UnitPrice).Prefix("$").Required(),
				}
			}).
			Table(
				form.NewTableColumn("Product"),
				form.NewTableColumn("Quantity"),
				form.NewTableColumn("Unit price"),
			).
			LiveDebounced(500*time.Millisecond).
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				total := numeric.FromInt(0)
				for _, item := range state.Items(&o.Items) {
					quantity := numeric.FromInt(int64(item.Quantity))
					total = total.Add(item.UnitPrice.Mul(quantity))
				}
				state.Set(&o.Total, total)

				return nil
			}),
		form.NewTextInput(&o.Total).
			Prefix("$").
			Default(numeric.FromInt(0)).
			ReadOnly(),
	)
}

//#endregion forms/expressions/running-total
