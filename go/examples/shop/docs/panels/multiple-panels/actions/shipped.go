// Package admin holds the message that each panel words its own way, of the
// Go edition's page "Run several panels" (docs/go/panels/multiple-panels.md).
package admin

//#region panels/multiple-panels/8
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"

	"shop/models"
)

// shippedMessage tells the packer where the parcel goes, and the office who
// it's for.
func shippedMessage(ctx context.Context, order *models.Order) string {
	if panel := panels.CurrentPanel(ctx); panel != nil && panel.ID() == "warehouse" {
		return fmt.Sprintf("Order #%s is on its way to %s.", order.Number, order.ShippingCountry)
	}

	return fmt.Sprintf("Order #%s shipped.", order.Number)
}

//#endregion panels/multiple-panels/8

var panels = halogen.For[models.User]()
