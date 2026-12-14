package admin

//#region resources/linking/3
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// InTheWarehouse links to order's edit page in the warehouse's panel.
func InTheWarehouse(ctx context.Context, orders *halogen.Resource[models.Order, models.User], warehouse *halogen.Panel[models.User], order *models.Order) (string, error) {
	return orders.EditURLIn(ctx, warehouse, order)
}

//#endregion resources/linking/3

//#region resources/linking/5

// NewOrderFor links to the order form, with customer chosen.
func NewOrderFor(ctx context.Context, orders *halogen.Resource[models.Order, models.User], customer *models.Customer) (string, error) {
	return orders.CreateURL(ctx, func(data *form.FormData[models.Order]) {
		data.Set(&data.Record().CustomerID, customer.ID)
	})
}

//#endregion resources/linking/5
