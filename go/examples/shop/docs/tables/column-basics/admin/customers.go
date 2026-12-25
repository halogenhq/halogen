// Package admin holds the samples of the page "Column basics"
// (docs/tables/columns.md).
package admin

//#region tables/column-basics/1
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// ViewRevenue lets an admin read what the customers spend.
func ViewRevenue() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// Customers lists who buys from the shop, with how many orders each has
// placed and, for an admin, what they came to.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required())
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name).Sortable().Searchable(),
				table.NewTextColumn(&c.Phone).ToggleableHiddenByDefault(),
				table.NewTextColumn(&c.Country).
					Sortable().
					VisibleFrom(schema.ContainerSizeMD),
				table.NewCountTextColumn(&c.Orders).
					Label("Orders").
					Alignment(schema.AlignmentEnd).
					Sortable(),
				table.NewSumTextColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).
					Label("Spent").
					Money("USD").
					HeaderTooltip("Every order's total, shipping included").
					VisibleFor(ViewRevenue),
				table.NewTextColumn(&c.CreatedAt).
					Label("Customer since").
					Date().
					Sortable().
					Toggleable(),
			)
		})
}

//#endregion tables/column-basics/1

//#region tables/column-basics/2

// OrdersTable lists the customers with how many orders each has placed.
func OrdersTable(c *models.Customer) *table.Table {
	return table.New(table.NewCountTextColumn(&c.Orders).Label("Orders"))
}

//#endregion tables/column-basics/2

//#region tables/column-basics/4

// YearTable lists the customers beside a narrow count under a long header.
func YearTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		table.NewCountTextColumn(&c.Orders).
			Label("Number of orders placed").
			Width("1%").
			WrapHeader(),
	)
}

//#endregion tables/column-basics/4

//#region tables/column-basics/6

// EmailTable finds the customers by their address.
func EmailTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Email).Searchable())
}

//#endregion tables/column-basics/6

//#region tables/column-basics/7

// SignupTable shows the signup day until the user hides it.
func SignupTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.CreatedAt).Date().Toggleable())
}

//#endregion tables/column-basics/7

//#region tables/column-basics/8

// PhoneTable hides the phone numbers until the user shows them.
func PhoneTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name), table.NewTextColumn(&c.Phone).ToggleableHiddenByDefault())
}

//#endregion tables/column-basics/8

//#region tables/column-basics/9

// SpentTable shows an admin what each customer's orders came to.
func SpentTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewSumTextColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).
			Money("USD").
			VisibleFor(ViewRevenue),
	)
}

//#endregion tables/column-basics/9

//#region tables/column-basics/10

// WithheldPhoneTable shows nobody the phone numbers.
func WithheldPhoneTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Phone).Hidden())
}

//#endregion tables/column-basics/10

//#region tables/column-basics/11

// CountryTable shows the countries where the table has room for them.
func CountryTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name), table.NewTextColumn(&c.Country).VisibleFrom(schema.ContainerSizeMD))
}

//#endregion tables/column-basics/11

//#region tables/column-basics/12

// AlignedOrdersTable lines the counts up at the end of their cells.
func AlignedOrdersTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		table.NewCountTextColumn(&c.Orders).Alignment(schema.AlignmentEnd),
	)
}

//#endregion tables/column-basics/12

//#region tables/column-basics/18

// WriteToTable links each address to a message to it.
func WriteToTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Email).
			URLFunc(func(_ context.Context, customer *models.Customer) (string, error) {
				return "mailto:" + customer.Email, nil
			}),
	)
}

//#endregion tables/column-basics/18
