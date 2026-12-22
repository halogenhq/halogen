package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	station "shop/docs/panels/pages/custom-pages/admin"
	"shop/models"
)

// Orders is Shop's own orders resource, as a reader's admin package holds
// it.
func Orders() *halogen.Resource[models.Order, models.User] { return shop.Orders() }

// The page's own types, which its first sample declares.
type (
	ScanToShipProps = station.ScanToShipProps
	ShippedOrder    = station.ShippedOrder
	ShipScanned     = station.ShipScanned
)
