// Package couriers takes the courier's report in Server API and package map.
package couriers

//#region reference/server-api/1
import (
	"context"

	"halogenhq.dev/halogen"

	"shop/models"
)

var panels = halogen.For[models.User]()

// Ship marks the order that a courier picked up as shipped, for the member of staff who handed it over.
func Ship(ctx context.Context, staff *models.User, number string) error {
	panel, err := panels.Panel(ctx, "admin")
	if err != nil {
		return err
	}
	orders, err := panel.Records(ctx, staff, "orders")
	if err != nil {
		return err
	}
	_, err = orders.Run(ctx, "mark-as-shipped", halogen.RunTarget{Key: number}, nil)
	return err
}

//#endregion reference/server-api/1
