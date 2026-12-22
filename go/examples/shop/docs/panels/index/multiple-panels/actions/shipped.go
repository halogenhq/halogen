// Package admin holds the message that each panel words its own way for
// docs/panels/index.md.
package admin

//#region panels/index/multiple-panels-8
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"

	"shop/models"
)

// shippedMessage tells the packer where the parcel goes, and the office its
// number.
func shippedMessage(ctx context.Context, order *models.Order) string {
	panel := halogen.For[models.User]().CurrentPanel(ctx)
	if panel != nil && panel.ID() == "warehouse" {
		return fmt.Sprintf("Order #%s is on its way to %s.", order.Number, order.ShippingCountry)
	}

	return fmt.Sprintf("Order #%s shipped.", order.Number)
}

//#endregion panels/index/multiple-panels-8
