// Package admin holds the filter of the page "Filters"
// (docs/tables/filters.md) whose form chooses a related record.
package admin

import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/customer-orders

// CustomerOrders is the customer whose orders to find, and the least that
// each came to, in dollars.
type CustomerOrders struct {
	CustomerID *int64           `json:"customer_id"`
	Customer   *models.Customer `json:"customer,omitzero" model:"belongs_to"`
	MinTotal   *numeric.Decimal `json:"min_total"`
}

//#endregion tables/filters/customer-orders

//#region tables/filters/form-relationship

// CustomerOrdersFilter keeps the orders of one customer.
func CustomerOrdersFilter() *table.FormQueryFilter[CustomerOrders] {
	return table.NewFormQueryFilter("orders_of", func(o *CustomerOrders) *form.Form {
		return form.New(
			form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Label("Customer"),
			form.NewTextInput(&o.MinTotal).Label("Total from").Prefix("$"),
		).Columns(2)
	}).Label("Orders of a customer").QueryFunc(customerOrders)
}

func customerOrders(_ context.Context, query *model.Builder[models.Order], _ *models.User, o *CustomerOrders) (*model.Builder[models.Order], error) {
	if o.CustomerID != nil {
		query = query.WhereEq("customer_id", *o.CustomerID)
	}
	if o.MinTotal != nil {
		query = query.WhereGe("total", *o.MinTotal)
	}

	return query, nil
}

//#endregion tables/filters/form-relationship
