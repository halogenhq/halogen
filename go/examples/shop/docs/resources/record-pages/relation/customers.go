// Package admin holds the relation page of the page "Record Pages"
// (docs/resources/record-pages.md).
package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers gives each customer's orders a page of their own beside the
// customer's View and Edit.
func Customers() *Resource[models.Customer] {
	return panels.NewResource[models.Customer]().
		Policy(Policy[models.Customer]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		}).
		//#region resources/record-pages/4
		RecordSubNavigation(
			panels.NewSubNavigation[models.Customer]().View().Edit().Relation(OrdersManager()),
		)
	//#endregion resources/record-pages/4
}

//#region resources/record-pages/relation-url

// OrdersURL returns the URL of a customer's Orders page.
func OrdersURL(ctx context.Context, customers *Resource[models.Customer], customer *models.Customer) (string, error) {
	return customers.RelationURL(ctx, customer, OrdersManager())
}

//#endregion resources/record-pages/relation-url

// OrdersManager lists a customer's orders.
func OrdersManager() *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.Order { return &c.Orders }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20),
				form.NewTextInput(&o.Total).Required(),
				form.NewTextInput(&o.ShippingCountry).Required(),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}
