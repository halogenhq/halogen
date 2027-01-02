// Package admin holds the orders manager whose header acts on the customer, of
// the page "Managing Relationships" (docs/resources/managing-relationships.md).
package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/table"

	modals "shop/docs/actions/modals/admin"
	"shop/models"
)

// TakePhoneOrder places an order for the customer.
type TakePhoneOrder = modals.TakePhoneOrder

var panels = halogen.For[models.User]()

// OrdersManager lists a customer's orders, and takes the next one by phone.
func OrdersManager(orders *halogen.Resource[models.Order, models.User]) *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.Order { return &c.Orders }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		//#region resources/managing-relationships/owner-actions
		HeaderActions(
			action.NewRecordAction(TakePhoneOrder{Orders: orders}),
			action.NewURLAction[models.Customer]("Email").
				URLFunc(func(_ context.Context, customer *models.Customer) (string, error) {
					return "mailto:" + customer.Email, nil
				}),
		).
		//#endregion resources/managing-relationships/owner-actions
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Prefix("#"))
		})
}
