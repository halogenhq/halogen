package admin

//#region resources/labels-and-urls/linking-3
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

func warehouseLinks(ctx context.Context, orders *halogen.Resource[models.Order, models.User], warehouse *halogen.Panel[models.User], order *models.Order) ([]string, error) {
	list, err := orders.IndexURLIn(ctx, warehouse)
	if err != nil {
		return nil, err
	}
	create, err := orders.CreateURLIn(ctx, warehouse)
	if err != nil {
		return nil, err
	}
	view, err := orders.ViewURLIn(ctx, warehouse, order)
	if err != nil {
		return nil, err
	}
	return []string{list, create, view}, nil
}

//#endregion resources/labels-and-urls/linking-3

//#region resources/labels-and-urls/linking-5

// NewOrderFor links to the order form, with customer chosen.
func NewOrderFor(ctx context.Context, orders *halogen.Resource[models.Order, models.User], customer *models.Customer) (string, error) {
	return orders.CreateURL(ctx, func(data *form.FormData[models.Order]) {
		data.Set(&data.Record().CustomerID, customer.ID)
	})
}

//#endregion resources/labels-and-urls/linking-5
