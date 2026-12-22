// Package reading reads a panel's records in code, for
// docs/reference/panel-methods.md.
package reading

//#region reference/panel-methods/records
import (
	"context"

	"halogenhq.dev/halogen"

	"shop/models"
)

// PendingOrders returns the keys of the pending orders that user may see.
func PendingOrders(ctx context.Context, panel *halogen.Panel[models.User], user *models.User) ([]string, error) {
	orders, err := panel.Records(ctx, user, "orders")
	if err != nil {
		return nil, err
	}
	page, err := orders.List(ctx, halogen.ListQuery{Read: "pending"})
	if err != nil {
		return nil, err
	}
	keys := make([]string, len(page.Records))
	for i, order := range page.Records {
		keys[i] = order.Key
	}

	return keys, nil
}

//#endregion reference/panel-methods/records
