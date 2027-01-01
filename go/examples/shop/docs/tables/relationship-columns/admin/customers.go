package admin

import (
	"context"
	"time"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/relationship-columns/list

// OrderNumbersTable lists the customers with the numbers of their orders,
// the first two of them and a count of the rest.
func OrderNumbersTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		table.NewRelationshipTextColumn(&c.Orders, func(o *models.Order) *string { return &o.Number }).Label("Orders").LimitList(2),
	)
}

//#endregion tables/relationship-columns/list

//#region tables/relationship-columns/3

// OrdersTable lists the customers with how many orders each has placed.
func OrdersTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewCountTextColumn(&c.Orders).Label("Orders").Sortable(),
	)
}

//#endregion tables/relationship-columns/3

//#region tables/relationship-columns/5

// SpentTable lists the customers with what their orders came to.
func SpentTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewSumTextColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Spent").Money("USD"),
	)
}

//#endregion tables/relationship-columns/5

//#region tables/relationship-columns/sort-total

// BestCustomersTable lets the team sort the customers by what their orders
// came to.
func BestCustomersTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewSumTextColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Spent").Money("USD").Sortable(),
	)
}

//#endregion tables/relationship-columns/sort-total

//#region tables/relationship-columns/open-orders-column

// OpenOrdersTable lists the customers with how many of their orders still
// wait to leave the warehouse.
func OpenOrdersTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewCountTextColumn(&c.OpenOrders).Label("Open orders").Sortable(),
	)
}

//#endregion tables/relationship-columns/open-orders-column

//#region tables/relationship-columns/6

// AverageOrderTable lists the customers with what their average order came
// to.
func AverageOrderTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewAvgTextColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Average order").Money("USD"),
	)
}

//#endregion tables/relationship-columns/6

//#region tables/relationship-columns/max

// OrderDatesTable lists the customers with the dates of their first and
// their last order.
func OrderDatesTable(c *models.Customer) *table.Table {
	placedAt := func(o *models.Order) *time.Time { return &o.PlacedAt }

	return table.New(
		table.NewMinTextColumn(&c.Orders, placedAt).Label("First order").Date(),
		table.NewMaxTextColumn(&c.Orders, placedAt).Label("Last order").Date(),
	)
}

//#endregion tables/relationship-columns/max

//#region tables/relationship-columns/7

// ContactTable lists the customers by the number the team calls, or else
// the address it writes to.
func ContactTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewComputedTextColumn("contact", func(_ context.Context, customer *models.Customer) string {
			if customer.Phone != nil {
				return *customer.Phone
			}
			return customer.Email
		}).
			SortableBy(&c.Email).
			SearchableBy(&c.Phone, &c.Email),
	)
}

//#endregion tables/relationship-columns/7
