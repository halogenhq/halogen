// Package admin holds the samples of the Go edition's page "Relation
// managers" (docs/go/resources/relation-managers.md).
package admin

//#region resources/relation-managers/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// OrdersManager lists a customer's orders under the customer.
func OrdersManager() *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.Order { return &c.Orders }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Icon(schema.IconShoppingCart).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Prefix("#").Required().MaxLength(20).Unique(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Prefix("#").Searchable(),
				table.NewTextColumn(&o.Status).
					Badge().
					Labels(statusLabels()...).
					Colors(statusColors()...),
				table.NewTextColumn(&o.Total).Money("USD"),
				table.NewTextColumn(&o.PlacedAt).DateTime().Sortable(),
			)
		})
}

// Customers shows each customer's orders on the customer's pages.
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
		RelationManagers(OrdersManager())
}

// statusLabels are the words of the order's statuses.
func statusLabels() []i18n.ValueLabel {
	labels := make([]i18n.ValueLabel, 0, len(models.OrderStatuses))
	for _, status := range models.OrderStatuses {
		labels = append(labels, table.ValueLabel(status, status.Label()))
	}

	return labels
}

// statusColors are the colors of the order's statuses.
func statusColors() []schema.ValueColor {
	colors := make([]schema.ValueColor, 0, len(models.OrderStatuses))
	for _, status := range models.OrderStatuses {
		colors = append(colors, table.ValueColor(status, status.Color()))
	}

	return colors
}

//#endregion resources/relation-managers/3

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)
