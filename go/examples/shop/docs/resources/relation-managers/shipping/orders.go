package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region resources/relation-managers/7

// OrdersManager ships a customer's open orders from their rows.
func OrdersManager() *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.Order { return &c.Orders }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Prefix("#").Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Prefix("#").Searchable())
		}).
		RecordActions(
			action.NewRecordAction(MarkAsShipped{}),
			action.NewEditAction(),
			action.NewDeleteAction(),
		)
}

//#endregion resources/relation-managers/7

var panels = halogen.For[models.User]()
