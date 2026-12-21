// Package models connects the contacts and catalog to orders in the Shop tutorial.
package models

//#region getting-started/tutorial-orders/3
import (
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
)

// OrderStatus tracks the order through fulfilment.
type OrderStatus string

// The statuses of an order.
const (
	// OrderStatusPending is placed, and waiting for its payment to clear.
	OrderStatusPending OrderStatus = "pending"
	// OrderStatusProcessing is paid, and being packed.
	OrderStatusProcessing OrderStatus = "processing"
	OrderStatusShipped    OrderStatus = "shipped"
	OrderStatusDelivered  OrderStatus = "delivered"
	OrderStatusCancelled  OrderStatus = "cancelled"
)

// OrderStatuses are the statuses of an order, in the order the panel lists them.
var OrderStatuses = []OrderStatus{
	OrderStatusPending,
	OrderStatusProcessing,
	OrderStatusShipped,
	OrderStatusDelivered,
	OrderStatusCancelled,
}

// IsOpen reports whether the order still waits to leave the warehouse.
func (s OrderStatus) IsOpen() bool {
	return s == OrderStatusPending || s == OrderStatusProcessing
}

// Label returns the status as the panel shows it.
func (s OrderStatus) Label() string {
	switch s {
	case OrderStatusProcessing:
		return "Processing"
	case OrderStatusShipped:
		return "Shipped"
	case OrderStatusDelivered:
		return "Delivered"
	case OrderStatusCancelled:
		return "Cancelled"
	default:
		return "Pending"
	}
}

// Color supplies the status colour for badges and buttons.
func (s OrderStatus) Color() schema.Color {
	switch s {
	case OrderStatusProcessing:
		return schema.ColorInfo
	case OrderStatusShipped:
		return schema.ColorPrimary
	case OrderStatusDelivered:
		return schema.ColorSuccess
	case OrderStatusCancelled:
		return schema.ColorDanger
	default:
		return schema.ColorWarning
	}
}

// Icon supplies the status icon.
func (s OrderStatus) Icon() schema.Icon {
	switch s {
	case OrderStatusProcessing:
		return schema.IconPackage
	case OrderStatusShipped:
		return schema.IconTruck
	case OrderStatusDelivered:
		return schema.IconPackageCheck
	case OrderStatusCancelled:
		return schema.IconCircleX
	default:
		return schema.IconClock
	}
}

// Order uses its number as its route key.
type Order struct {
	model.Model

	ID         int64       `json:"id"`
	CustomerID int64       `json:"customer_id"`
	Number     string      `json:"number"`
	Status     OrderStatus `json:"status" db:",default"`
	// Total is what the customer paid, shipping included.
	Total numeric.Decimal `json:"total"`
	// ShippingCountry is the country the order ships to.
	ShippingCountry string      `json:"shipping_country"`
	Notes           *string     `json:"notes"`
	PlacedAt        time.Time   `json:"placed_at"`
	ShippedAt       *time.Time  `json:"shipped_at"`
	CreatedAt       time.Time   `json:"created_at"`
	UpdatedAt       time.Time   `json:"updated_at"`
	Customer        *Customer   `json:"customer,omitzero" model:"belongs_to"`
	Items           []OrderItem `json:"items,omitzero" model:"has_many"`
	// ItemsCount is how many lines the order has, which the list loads.
	ItemsCount *int64 `json:"items_count,omitzero" model:"count"`
}

// RouteKeyName names an order in its URLs by its number.
func (Order) RouteKeyName() string {
	return "number"
}

// OrderItem is a line of an order: a product, how many of it, and the price the customer paid for each.
type OrderItem struct {
	model.Model

	ID        int64           `json:"id"`
	OrderID   int64           `json:"order_id"`
	ProductID int64           `json:"product_id"`
	Quantity  int32           `json:"quantity"`
	UnitPrice numeric.Decimal `json:"unit_price"`
	CreatedAt time.Time       `json:"created_at"`
	UpdatedAt time.Time       `json:"updated_at"`

	Order   *Order   `json:"order,omitzero" model:"belongs_to"`
	Product *Product `json:"product,omitzero" model:"belongs_to"`
}

//#endregion getting-started/tutorial-orders/3
