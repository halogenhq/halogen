// Package admin holds the packing station whose list goes back as far as its
// URL says for docs/panels/custom-pages.md.
package admin

import (
	"context"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// ScanToShip is the station of the shipped orders of the last hours.
type ScanToShip struct{}

func (ScanToShip) Component() string { return "ScanToShip" }

func (ScanToShip) Slug() string { return "scan-to-ship" }

func (ScanToShip) Title(context.Context) string { return "Scan to ship" }

func (ScanToShip) Authorize(ctx context.Context, user *models.User) error {
	return policies.ViewAnyOrders()(ctx, user)
}

//#region panels/pages/scan-query

// ScanQuery is how far back the list of shipped orders goes, 12 hours
// unless the address says.
type ScanQuery struct {
	Hours int `json:"hours"`
}

//#endregion panels/pages/scan-query

//#region panels/pages/custom-pages-2

func (s ScanToShip) Props(ctx context.Context, _ *models.User, query ScanQuery) (ScanToShipProps, error) {
	hours := min(max(query.Hours, 1), 72)
	if query.Hours == 0 {
		hours = 12
	}
	scoped, err := Orders().ScopedQuery(ctx)
	if err != nil {
		return ScanToShipProps{}, err
	}
	orders, err := scoped.WhereEq("status", models.OrderStatusShipped).
		WhereGe("shipped_at", date.Now(ctx).Add(-time.Duration(hours)*time.Hour)).
		OrderByDesc("shipped_at").
		Get(ctx)
	if err != nil {
		return ScanToShipProps{}, err
	}
	shipURL, err := halogen.HandlerURL(ctx, s, ShipScanned{})
	if err != nil {
		return ScanToShipProps{}, err
	}
	props := ScanToShipProps{Shipped: []ShippedOrder{}, ShipURL: shipURL}
	for _, order := range orders {
		props.Shipped = append(props.Shipped, ShippedOrder{Number: order.Number, ShippingCountry: order.ShippingCountry})
	}

	return props, nil
}

//#endregion panels/pages/custom-pages-2

// ScanToShipPage registers the station.
func ScanToShipPage() *halogen.CustomPage[models.User] {
	return halogen.NewCustomPage(ScanToShip{}).Handler(ShipScanned{})
}
