package admin

//#region widgets/dashboards/widgets-2
import (
	"context"
	"strconv"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
	"shop/policies"
)

// CustomerOrders is the orders a customer placed and what they spent,
// cancelled orders left out.
type CustomerOrders struct{}

func (CustomerOrders) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	customer, err := strconv.ParseInt(c.RecordKey(), 10, 64)
	if err != nil {
		return widgets.NewStatsOverview(), nil
	}
	paid := c.Scope(model.Query[models.Order]()).
		WhereEq("customer_id", customer).
		WhereNe("status", models.OrderStatusCancelled)
	orders, err := widgets.NewStatAggregate(paid).Label("Orders").Count(ctx)
	if err != nil {
		return nil, err
	}
	spent, err := widgets.NewStatAggregate(paid).Label("Spent").Sum(ctx, func(o *models.Order) *numeric.Decimal { return &o.Total })
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(orders, spent.Money("USD")), nil
}

// Customers is the shop's customers, with their orders under the edit and
// View pages.
func Customers() *Resource[models.Customer] {
	return panels.NewResource[models.Customer]().
		Policy(Policy[models.Customer]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		FooterWidgets(widgets.New(CustomerOrders{}).On(widgets.PageEdit, widgets.PageView)).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Sortable().Searchable())
		})
}

//#endregion widgets/dashboards/widgets-2

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)
