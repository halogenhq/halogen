// Package admin holds the packing station of the Go edition's page
// "Integrate a custom page" (docs/go/pages/custom-pages.md).
package admin

import (
	"context"
	"fmt"
	"net/http"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

//#region pages/custom-pages/1

// ScanToShipProps is what the ScanToShip component receives as props.
type ScanToShipProps struct {
	// Shipped are the orders shipped in the last 12 hours, the latest first.
	Shipped []ShippedOrder `json:"shipped"`
	// ShipURL is where the component posts each number that the scanner
	// reads.
	ShipURL string `json:"shipUrl"`
}

type ShippedOrder struct {
	Number          string `json:"number"`
	ShippingCountry string `json:"shippingCountry"`
}

// ScanToShip is the station where a packer scans each packing slip.
type ScanToShip struct{}

func (ScanToShip) Component() string { return "ScanToShip" }

func (ScanToShip) Slug() string { return "scan-to-ship" }

func (ScanToShip) Title(context.Context) string { return "Scan to ship" }

func (ScanToShip) Authorize(ctx context.Context, user *models.User) error {
	return policies.ViewAnyOrders()(ctx, user)
}

func (s ScanToShip) Props(ctx context.Context, _ *models.User, _ struct{}) (ScanToShipProps, error) {
	scoped, err := Orders().ScopedQuery(ctx)
	if err != nil {
		return ScanToShipProps{}, err
	}
	orders, err := scoped.WhereEq("status", models.OrderStatusShipped).
		WhereGe("shipped_at", date.Now(ctx).Add(-12*time.Hour)).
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

// ScanInput is the order number that the scanner reads off a packing slip.
type ScanInput struct {
	Number string `json:"number"`
}

// Rules requires the number.
func (in *ScanInput) Rules() validation.Rules {
	return validation.For(in, rule.Field(&in.Number, rule.Required))
}

// Shipped is what the station tells the packer once the order shipped.
type Shipped struct {
	Message string `json:"message"`
}

// ShipScanned ships the order whose number the scanner read.
type ShipScanned struct{}

func (ShipScanned) Name() string { return "ship" }

func (ShipScanned) Handle(ctx context.Context, user *models.User, input ScanInput) (Shipped, error) {
	scoped, err := Orders().ScopedQuery(ctx)
	if err != nil {
		return Shipped{}, err
	}
	order, err := scoped.WhereEq("number", input.Number).First(ctx)
	if err != nil {
		return Shipped{}, web.Errorf(http.StatusNotFound, "No order #%s.", input.Number)
	}
	if err := policies.ShipOrder(&order)(ctx, user); err != nil {
		return Shipped{}, err
	}
	if err := model.Update(ctx, &order, db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx)}); err != nil {
		return Shipped{}, err
	}

	return Shipped{Message: fmt.Sprintf("Order #%s shipped.", order.Number)}, nil
}

// ScanToShipPage registers the station under Sales.
func ScanToShipPage() *halogen.CustomPage[models.User] {
	return halogen.NewCustomPage(ScanToShip{}).
		NavigationIcon(schema.IconScanBarcode).
		NavigationGroup("Sales").
		Handler(ShipScanned{})
}

//#endregion pages/custom-pages/1
