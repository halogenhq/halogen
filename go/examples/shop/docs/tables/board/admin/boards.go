// Package admin holds the samples of the page "Board" (docs/tables/board.md).
package admin

//#region tables/board/1
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersTable offers the orders on a board by their status.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).CardTitle(),
		table.NewTextColumn(&o.ShippingCountry).CardBadge(),
		table.NewTextColumn(&o.Total).Money("USD").CardMeta(),
	).Board(table.NewBoard(&o.Status).
		Columns(models.OrderStatuses...).
		Colors(
			table.ValueColor(models.OrderStatusPending, schema.ColorWarning),
			table.ValueColor(models.OrderStatusDelivered, schema.ColorSuccess),
		).
		Icons(table.ValueIcon(models.OrderStatusShipped, schema.IconTruck)))
}

//#endregion tables/board/1

//#region tables/board/2

// OpenOrdersTable leaves out the orders that are delivered or cancelled.
func OpenOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Board(table.NewBoard(&o.Status).Columns(
			models.OrderStatusPending,
			models.OrderStatusProcessing,
			models.OrderStatusShipped,
		))
}

//#endregion tables/board/2

//#region tables/board/3

// ProductsTable has a column for each category.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Board(table.NewBoard(&p.CategoryID).Relationship(&p.Category, "name"))
}

//#endregion tables/board/3

//#region tables/board/4

// GuardedOrdersTable lets only an admin reopen a delivered order.
func GuardedOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Board(table.NewBoard(&o.Status).
			Columns(models.OrderStatuses...).
			CanMoveFunc(reopen))
}

func reopen(_ context.Context, user *models.User, _ *models.Order, from, _ models.OrderStatus) error {
	if from == models.OrderStatusDelivered && user.Role != models.RoleAdmin {
		return auth.Deny("Only an admin reopens a delivered order.")
	}

	return nil
}

//#endregion tables/board/4
