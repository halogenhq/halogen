// Package admin holds the samples of the Go edition's page "IconColumn"
// (docs/go/tables/icon-column.md) that a panel's package holds.
package admin

//#region tables/icon-column/1
import (
	"context"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lists each order's number beside its status, as an icon in the
// status's color.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Searchable(),
				table.NewIconColumn(&o.Status).
					Icons(orderStatusIcons()...).
					Colors(orderStatusColors()...),
			)
		})
}

// orderStatusIcons are the icons of the order's statuses.
func orderStatusIcons() []schema.ValueIcon {
	icons := make([]schema.ValueIcon, 0, len(models.OrderStatuses))
	for _, status := range models.OrderStatuses {
		icons = append(icons, table.ValueIcon(status, status.Icon()))
	}

	return icons
}

// orderStatusColors are the colors of the order's statuses.
func orderStatusColors() []schema.ValueColor {
	colors := make([]schema.ValueColor, 0, len(models.OrderStatuses))
	for _, status := range models.OrderStatuses {
		colors = append(colors, table.ValueColor(status, status.Color()))
	}

	return colors
}

//#endregion tables/icon-column/1

var panels = halogen.For[models.User]()

// ThreeStatusesTable marks the orders that wait or travel, and leaves the
// delivered and cancelled ones without an icon.
func ThreeStatusesTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/icon-column/3
		table.NewIconColumn(&o.Status).Icons(
			table.ValueIcon(models.OrderStatusPending, schema.IconClock),
			table.ValueIcon(models.OrderStatusShipped, schema.IconTruck),
			table.ValueIcon(models.OrderStatusProcessing, schema.IconPackage),
		),
		//#endregion tables/icon-column/3
	)
}

// PendingInAmberTable shows every status's icon, and only the pending
// clock in a color.
func PendingInAmberTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/icon-column/4
		table.NewIconColumn(&o.Status).
			Icons(orderStatusIcons()...).
			Colors(table.ValueColor(models.OrderStatusPending, schema.ColorWarning)),
		//#endregion tables/icon-column/4
	)
}

// SmallIconsTable draws the status icons at 16 pixels.
func SmallIconsTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/icon-column/5
		table.NewIconColumn(&o.Status).
			Icons(orderStatusIcons()...).
			Size(schema.IconSizeSM),
		//#endregion tables/icon-column/5
	)
}

// NotedTable shows a speech bubble for an open order with notes.
func NotedTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/icon-column/11
		// An order that waits on a note from the customer shows a speech bubble.
		table.NewIconColumn(&o.Status).
			Icons(orderStatusIcons()...).
			IconFunc(func(order *models.Order) schema.Icon {
				if order.Status.IsOpen() && order.Notes != nil {
					return schema.IconMessageSquare
				}

				return ""
			}),
		//#endregion tables/icon-column/11
	)
}

// OverdueTable lists the orders by number, with the status of an open
// order placed more than two days ago in red.
func OverdueTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
		//#region tables/icon-column/12
		// An open order placed more than two days ago turns red.
		table.NewIconColumn(&o.Status).
			Icons(orderStatusIcons()...).
			Colors(orderStatusColors()...).
			ColorFunc(func(order *models.Order) schema.Color {
				overdue := time.Now().Add(-48 * time.Hour)
				if order.Status.IsOpen() && order.PlacedAt.Before(overdue) {
					return schema.ColorDanger
				}

				return ""
			}),
		//#endregion tables/icon-column/12
	)
}

// StatusTooltipTable names each order's status on hover and focus of its
// icon.
func StatusTooltipTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/icon-column/13
		table.NewIconColumn(&o.Status).
			Icons(orderStatusIcons()...).
			TooltipFunc(func(_ context.Context, order *models.Order) string { return order.Status.Label() }),
		//#endregion tables/icon-column/13
	)
}

//#region tables/icon-column/14

// SortableStatusTable sorts the orders by their stored status from the
// icons' header.
func SortableStatusTable(o *models.Order) *table.Table {
	return table.New(
		table.NewIconColumn(&o.Status).
			Icons(orderStatusIcons()...).
			Sortable(),
	)
}

//#endregion tables/icon-column/14
