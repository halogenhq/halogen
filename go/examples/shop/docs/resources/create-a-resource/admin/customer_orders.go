package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// CustomerOrders is a customer's orders, under the customer's edit page,
// within the scope and the policy of the panel's order resource. List it with
// `.RelationManagers(CustomerOrders())` on the customer resource.
func CustomerOrders() *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(o *models.Customer) *[]models.Order { return &o.Orders }).
		Form(func(r *models.Order) *form.Form {
			return form.New()
		}).
		Table(func(r *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&r.ID).Label("ID").Sortable(),
			)
		}).
		RecordActions(action.NewEditAction(), action.NewDeleteAction())
}
