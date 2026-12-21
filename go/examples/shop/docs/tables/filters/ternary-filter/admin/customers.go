package admin

//#region tables/filters/ternary-filter-4
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers is the people who buy from the shop, whom the team narrows to
// those who have ordered or those who never have.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable()).
				Filters(
					table.NewQueryTernaryFilter("has_orders").
						Label("Has ordered").
						TrueLabel("Has ordered").
						FalseLabel("Never ordered").
						QueryFunc(hasOrders),
				)
		})
}

// hasOrders keeps the customers with an order, or for no, those without any.
func hasOrders(_ context.Context, query *model.Builder[models.Customer], _ *models.User, value bool) *model.Builder[models.Customer] {
	if value {
		return query.Has("orders")
	}

	return query.DoesntHave("orders")
}

//#endregion tables/filters/ternary-filter-4

var panels = halogen.For[models.User]()
