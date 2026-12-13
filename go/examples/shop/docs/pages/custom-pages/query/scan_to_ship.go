// Package admin holds the packing station whose list goes back as far as its
// URL says, of the Go edition's page "Integrate a custom page"
// (docs/go/pages/custom-pages.md).
package admin

import (
	"context"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// ScanToShipProps is what the ScanToShip component receives as props.
type ScanToShipProps struct {
	Shipped []ShippedOrder `json:"shipped"`
}

type ShippedOrder struct {
	Number          string `json:"number"`
	ShippingCountry string `json:"shippingCountry"`
}

// ScanToShip is the station of the shipped orders of the last hours.
type ScanToShip struct{}

func (ScanToShip) Component() string { return "ScanToShip" }

func (ScanToShip) Slug() string { return "scan-to-ship" }

func (ScanToShip) Title(context.Context) string { return "Scan to ship" }

func (ScanToShip) Authorize(ctx context.Context, user *models.User) error {
	return policies.ViewAnyOrders()(ctx, user)
}

//#region pages/custom-pages/2

// ScanQuery is how far back the list of shipped orders goes, 12 hours
// unless the URL says.
type ScanQuery struct {
	Hours int `json:"hours"`
}

func (ScanToShip) Props(ctx context.Context, _ *models.User, query ScanQuery) (ScanToShipProps, error) {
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
		Get(ctx)
	// …
	props := ScanToShipProps{Shipped: []ShippedOrder{}}
	for _, order := range orders {
		props.Shipped = append(props.Shipped, ShippedOrder{Number: order.Number, ShippingCountry: order.ShippingCountry})
	}

	return props, err
}

//#endregion pages/custom-pages/2

// ScanToShipPage registers the station.
func ScanToShipPage() *halogen.RegisteredPage[models.User] {
	return halogen.NewCustomPage(ScanToShip{})
}
