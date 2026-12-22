// Package admin holds the samples of the page "Board" (docs/tables/board.md).
package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/board/1

// OrdersTable offers the orders on a board by their status.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).CardTitle(),
		table.NewTextColumn(&o.ShippingCountry).CardBadge(),
		table.NewTextColumn(&o.Total).Money("USD").CardMeta(),
	).Board(table.NewBoard(&o.Status).Columns(models.OrderStatuses...))
}

// OrderForm holds the field that a move on the board writes.
func OrderForm(o *models.Order) *form.Form {
	return form.New(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).Required())
}

//#endregion tables/board/1

//#region tables/board/columns

// OpenOrdersTable leaves out the orders that are delivered or cancelled.
func OpenOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Board(table.NewBoard(&o.Status).Columns(
			models.OrderStatusPending,
			models.OrderStatusProcessing,
			models.OrderStatusShipped,
		))
}

//#endregion tables/board/columns

//#region tables/board/relationship

// ProductsTable has a column for each category.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Board(table.NewBoard(&p.CategoryID).Relationship(&p.Category, "name"))
}

//#endregion tables/board/relationship

//#region tables/board/colors

// ColoredOrdersTable colors the heading of each status.
func ColoredOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Board(table.NewBoard(&o.Status).
			Columns(models.OrderStatuses...).
			Colors(
				table.ValueColor(models.OrderStatusPending, schema.ColorWarning),
				table.ValueColor(models.OrderStatusProcessing, schema.ColorInfo),
				table.ValueColor(models.OrderStatusShipped, schema.ColorPrimary),
				table.ValueColor(models.OrderStatusDelivered, schema.ColorSuccess),
				table.ValueColor(models.OrderStatusCancelled, schema.ColorDanger),
			))
}

//#endregion tables/board/colors

//#region tables/board/icons

// PicturedOrdersTable shows an icon in the heading of each status.
func PicturedOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Board(table.NewBoard(&o.Status).
			Columns(models.OrderStatuses...).
			Icons(
				table.ValueIcon(models.OrderStatusPending, schema.IconClock),
				table.ValueIcon(models.OrderStatusProcessing, schema.IconPackage),
				table.ValueIcon(models.OrderStatusShipped, schema.IconTruck),
				table.ValueIcon(models.OrderStatusDelivered, schema.IconPackageCheck),
				table.ValueIcon(models.OrderStatusCancelled, schema.IconCircleX),
			))
}

//#endregion tables/board/icons

//#region tables/board/can-move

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

//#endregion tables/board/can-move
