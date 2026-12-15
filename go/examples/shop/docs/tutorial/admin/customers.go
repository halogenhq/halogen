package admin

//#region tutorial/customers/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Contacts lists the customers and maintains their contact details.
func Contacts() *halogen.Resource[models.Customer, models.User] {
	return halogen.NewResource[models.Customer, models.User]().
		Policy(halogen.Policy[models.Customer, models.User]{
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

//#endregion tutorial/customers/3

//#region tutorial/orders/8

// Customers adds order counts to the contacts.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return Contacts().Table(func(c *models.Customer) *table.Table {
		return table.New(
			table.NewTextColumn(&c.Name).Description(&c.Email).Sortable().Searchable(),
			table.NewTextColumn(&c.Country).Sortable(),
			table.NewCountTextColumn(&c.Orders).Label("Orders").Sortable(),
			table.NewTextColumn(&c.CreatedAt).Label("Customer since").Date().Sortable(),
		)
	})
}

//#endregion tutorial/orders/8
