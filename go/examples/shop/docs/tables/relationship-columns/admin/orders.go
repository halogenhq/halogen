// Package admin holds the samples of the Go edition's page "Relationship
// and aggregate columns" (docs/go/tables/relationship-columns.md).
package admin

//#region tables/relationship-columns/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lists each order beside its customer, its count of lines and the
// units they hold.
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
			return form.New(form.NewTextInput(&o.Number).Required())
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Searchable(),
				table.NewRelationshipTextColumn(&o.Customer, "name").
					Label("Customer").
					Sortable().
					Searchable(),
				table.NewCountTextColumn(&o.Items).Label("Lines").Sortable(),
				table.NewSumTextColumn(&o.Items, "quantity").Label("Units"),
			)
		})
}

//#endregion tables/relationship-columns/1

//#region tables/relationship-columns/2

// CustomerTable lists the orders by their customer's name.
func CustomerTable(o *models.Order) *table.Table {
	return table.New(
		table.NewRelationshipTextColumn(&o.Customer, "name").Label("Customer"),
	)
}

//#endregion tables/relationship-columns/2

var panels = halogen.For[models.User]()
