package admin

//#region getting-started/tutorial-orders/customers-3
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Contacts lists the customers and maintains their contact details.
func Contacts() *Resource[models.Customer] {
	return panels.NewResource[models.Customer]().
		Policy(Policy[models.Customer]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		NavigationIcon(schema.IconUsers).
		NavigationGroup("Sales").
		NavigationSort(2).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Phone).Tel().MaxLength(32),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
			)
		}).
		Table(contactTable)
}

func contactTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name).Description(&c.Email).Sortable().Searchable(),
		table.NewTextColumn(&c.Country).Sortable(),
		table.NewTextColumn(&c.CreatedAt).Label("Customer since").Date().Sortable(),
	)
}

//#endregion getting-started/tutorial-orders/customers-3

//#region getting-started/tutorial-orders/8

// Customers adds order counts to the contacts.
func Customers() *Resource[models.Customer] {
	return Contacts().Table(func(c *models.Customer) *table.Table {
		return table.New(
			table.NewTextColumn(&c.Name).Description(&c.Email).Sortable().Searchable(),
			table.NewTextColumn(&c.Country).Sortable(),
			table.NewCountTextColumn(&c.Orders).Label("Orders").Sortable(),
			table.NewTextColumn(&c.CreatedAt).Label("Customer since").Date().Sortable(),
		)
	})
}

//#endregion getting-started/tutorial-orders/8
