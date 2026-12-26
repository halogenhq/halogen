package admin

//#region getting-started/tutorial-orders/view-page-8
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"shop/models"
)

func updateTotal(ctx context.Context, item *models.OrderItem) error {
	order, err := model.Find[models.Order](ctx, item.OrderID)
	if err != nil {
		return err
	}
	items, err := model.Query[models.OrderItem]().WhereEq("order_id", order.ID).Get(ctx)
	if err != nil {
		return err
	}
	total := numeric.FromInt(0)
	for _, item := range items {
		total = total.Add(item.UnitPrice.Mul(numeric.FromInt(int64(item.Quantity))))
	}

	return model.Update(ctx, &order, db.Values{"total": total})
}

//#endregion getting-started/tutorial-orders/view-page-8
