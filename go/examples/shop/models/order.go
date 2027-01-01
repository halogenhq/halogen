package models

import (
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
)

// OrderStatus is where an order is on its way to the customer. Its label,
// color and icon are the same wherever the panel shows it.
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

// OrderStatuses are the statuses of an order, in the order the panel lists
// them.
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

//#region tables/relationship-columns/open-orders

// Open keeps the orders of query that still wait to leave the warehouse.
func (Order) Open(query *model.Builder[Order]) *model.Builder[Order] {
	return query.WhereIn("status", []OrderStatus{OrderStatusPending, OrderStatusProcessing})
}

//#endregion tables/relationship-columns/open-orders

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

// Color returns the color the panel shows the status in.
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

// Icon returns the icon the panel shows beside the status.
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

// ShippingMethod is how an order reaches its customer.
type ShippingMethod string

// The ways an order ships.
const (
	ShippingMethodStandard ShippingMethod = "standard"
	ShippingMethodExpress  ShippingMethod = "express"
	ShippingMethodPickup   ShippingMethod = "pickup"
)

// Label returns the method as the panel shows it.
func (m ShippingMethod) Label() string {
	switch m {
	case ShippingMethodExpress:
		return "Express"
	case ShippingMethodPickup:
		return "Pickup"
	default:
		return "Standard"
	}
}

// Icon returns the icon the panel shows beside the method.
func (m ShippingMethod) Icon() schema.Icon {
	switch m {
	case ShippingMethodExpress:
		return schema.IconZap
	case ShippingMethodPickup:
		return schema.IconStore
	default:
		return schema.IconTruck
	}
}

// Description returns what the method promises the customer.
func (m ShippingMethod) Description() string {
	switch m {
	case ShippingMethodExpress:
		return "The next business day, for orders placed by 2 pm."
	case ShippingMethodPickup:
		return "The customer collects it from the shop's counter."
	default:
		return "3 to 5 business days."
	}
}

// Order is a customer's order, which its URLs name by its number, as in
// /admin/orders/10263/edit.
type Order struct {
	model.Model

	ID         int64       `json:"id"`
	CustomerID int64       `json:"customer_id"`
	Number     string      `json:"number"`
	Status     OrderStatus `json:"status" db:",default"`
	// Total is what the customer paid, shipping included.
	Total numeric.Decimal `json:"total"`
	// ShippingCountry is the country the order ships to.
	ShippingCountry string     `json:"shipping_country"`
	Notes           *string    `json:"notes"`
	PlacedAt        time.Time  `json:"placed_at"`
	ShippedAt       *time.Time `json:"shipped_at"`
	CreatedAt       time.Time  `json:"created_at"`
	UpdatedAt       time.Time  `json:"updated_at"`
	// LockVersion counts the order's saves, so that two of the team saving it
	// within the same second conflict.
	LockVersion    int64          `json:"lock_version" db:",default"`
	ShippingMethod ShippingMethod `json:"shipping_method" db:",default"`
	// GiftWrap ships the order wrapped, without its prices on the packing
	// slip.
	GiftWrap bool `json:"gift_wrap" db:",default"`
	// DeliverAfter is the time of day the customer asked the courier to come
	// after, as 18:30:00.
	DeliverAfter *string `json:"deliver_after"`
	// UserID is the member of the team who took the order by phone, or nil
	// for an order from the store.
	UserID *int64 `json:"user_id"`

	Customer *Customer   `json:"customer,omitzero" model:"belongs_to"`
	Items    []OrderItem `json:"items,omitzero" model:"has_many"`
	User     *User       `json:"user,omitzero" model:"belongs_to"`
	// ItemsCount is how many lines the order has, which the list loads.
	ItemsCount *int64 `json:"items_count,omitzero" model:"count"`
	// ItemsSumQuantity is how many units the order's lines hold together.
	ItemsSumQuantity *int64 `json:"items_sum_quantity,omitzero" model:"sum=items.quantity"`
	// ItemsAvgUnitPrice is the average price of the order's lines.
	ItemsAvgUnitPrice *float64 `json:"items_avg_unit_price,omitzero" model:"avg=items.unit_price"`
	// ItemsExists is whether the order has any line.
	ItemsExists *bool `json:"items_exists,omitzero" model:"exists=items"`
}

// RouteKeyName names an order in its URLs by its number.
func (Order) RouteKeyName() string {
	return "number"
}

// OrderItem is a line of an order: a product, how many of it, and the price
// the customer paid for each.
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
