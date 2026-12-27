// Package models holds the status of an order on the page about enums.
package models

//#region resources/enums/1

import "halogenhq.dev/halogen/schema"

// OrderStatus is where an order is on its way to the customer.
type OrderStatus string

// The statuses of an order.
const (
	OrderStatusPending    OrderStatus = "pending"
	OrderStatusProcessing OrderStatus = "processing"
	OrderStatusShipped    OrderStatus = "shipped"
	OrderStatusDelivered  OrderStatus = "delivered"
	OrderStatusCancelled  OrderStatus = "cancelled"
)

// OrderStatuses are the statuses, in the order the panel lists them.
var OrderStatuses = []OrderStatus{
	OrderStatusPending, OrderStatusProcessing, OrderStatusShipped, OrderStatusDelivered, OrderStatusCancelled,
}

// Label returns the status as the panel shows it.
func (s OrderStatus) Label() string {
	return map[OrderStatus]string{
		OrderStatusPending:    "Pending",
		OrderStatusProcessing: "Processing",
		OrderStatusShipped:    "Shipped",
		OrderStatusDelivered:  "Delivered",
		OrderStatusCancelled:  "Cancelled",
	}[s]
}

// Color returns the color of the status.
func (s OrderStatus) Color() schema.Color {
	return map[OrderStatus]schema.Color{
		OrderStatusPending:    schema.ColorWarning,
		OrderStatusProcessing: schema.ColorInfo,
		OrderStatusShipped:    schema.ColorPrimary,
		OrderStatusDelivered:  schema.ColorSuccess,
		OrderStatusCancelled:  schema.ColorDanger,
	}[s]
}

// Icon returns the icon of the status.
func (s OrderStatus) Icon() schema.Icon {
	return map[OrderStatus]schema.Icon{
		OrderStatusPending:    schema.IconClock,
		OrderStatusProcessing: schema.IconPackage,
		OrderStatusShipped:    schema.IconTruck,
		OrderStatusDelivered:  schema.IconPackageCheck,
		OrderStatusCancelled:  schema.IconCircleX,
	}[s]
}

//#endregion resources/enums/1
