package admin

import (
	"context"
	"net/http"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// CheckedItemsForm puts an order back to pending once one of its lines
// changes, and keeps the lines of a shipped order.
func CheckedItemsForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/repeater/item-hooks
		form.NewHasManyRepeater(&o.Items).
			Schema(stockedItemFields).
			AfterSave(func(ctx context.Context, item *models.OrderItem) error {
				order, err := model.Find[models.Order](ctx, item.OrderID)
				if err != nil {
					return err
				}
				return model.Update(ctx, &order, db.Values{"status": models.OrderStatusPending})
			}).
			BeforeDelete(func(ctx context.Context, item *models.OrderItem) error {
				order, err := model.Find[models.Order](ctx, item.OrderID)
				if err != nil {
					return err
				}
				if order.ShippedAt != nil {
					return web.Errorf(http.StatusConflict, "This order has shipped. Its items can't be deleted.")
				}
				return nil
			}),
		//#endregion forms/repeater/item-hooks
	)
}
