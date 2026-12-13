// Package admin holds the orders resource that counts its pending orders
// beside its item, of the Go edition's page "Organize the navigation"
// (docs/go/panels/navigation.md).
package admin

//#region panels/navigation/3
import (
	"context"
	"strconv"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Orders counts the pending orders that the user may see beside the item of
// the list.
func Orders() *halogen.Resource[models.Order, models.User] {
	orders := shopOrders()

	return orders.NavigationBadgeFunc(func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
		scoped, err := orders.ScopedQuery(ctx)
		if err != nil {
			return nil, err
		}
		pending, err := scoped.WhereEq("status", models.OrderStatusPending).Count(ctx)
		if err != nil || pending == 0 {
			return nil, err
		}

		return &schema.NavigationBadge{
			Label:   strconv.Itoa(pending),
			Color:   schema.ColorWarning,
			Tooltip: new("Pending orders"),
		}, nil
	})
}

//#endregion panels/navigation/3
