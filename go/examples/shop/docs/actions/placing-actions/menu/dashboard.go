// Package admin holds the dashboard's menu of actions of the Go edition's
// page "Place actions on pages" (docs/go/actions/placing-actions.md).
package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	placing "shop/docs/actions/placing-actions/admin"
	"shop/models"
	"shop/policies"
)

// ArchiveSoldOut is the page's own action, beside ReorderLowStock.
type ArchiveSoldOut = placing.ArchiveSoldOut

// ReorderLowStock asks the suppliers for the products that run low.
type ReorderLowStock struct{}

func (ReorderLowStock) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d
}

func (ReorderLowStock) Authorize(ctx context.Context, user *models.User) error {
	return policies.CreateProduct()(ctx, user)
}

func (ReorderLowStock) Handle(context.Context, *models.User, struct{}) (*action.Result, error) {
	return action.Success("The suppliers have the order."), nil
}

var panels = halogen.For[models.User]()

//#region actions/placing-actions/4

// ShopDashboard gathers the catalog's upkeep in one menu of its header.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		HeaderActions(
			action.NewActionGroup(
				action.NewPageAction(ArchiveSoldOut{}),
				action.NewActionGroup(action.NewPageAction(ReorderLowStock{})).Label("Stock"),
			).
				Label("Catalog").
				Icon(schema.IconStore).
				Button().
				Outlined().
				DropdownPlacement(schema.DropdownPlacementBottomStart),
		)
}

//#endregion actions/placing-actions/4
