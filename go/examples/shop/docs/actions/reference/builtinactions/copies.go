package admin

//#region actions/built-in-actions/copied-items
import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// OrderAgain copies an order with its items, under a number of its own.
func OrderAgain() action.Item {
	return action.NewReplicateAction().
		Label("Order again").
		CopiedItems(func(o *models.Order) []any { return []any{&o.Items} }).
		MutateRecordDataFunc(func(data *form.FormData[models.Order], order *models.Order) {
			data.Set(&data.Record().Number, order.Number+"-2")
			data.Set(&data.Record().Status, models.OrderStatusPending)
		})
}

//#endregion actions/built-in-actions/copied-items
