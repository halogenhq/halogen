// Package admin holds the lists for "Paginate and count".
package admin

//#region tables/pagination/1
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersTable opens on fifty orders and offers both ends of the list.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Paginated(25, 50, 100).DefaultPaginationPageOption(50).ExtremePaginationLinks()
}

//#endregion tables/pagination/1

//#region tables/pagination/2

// CustomersTable counts small results exactly.
func CustomersTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name)).CountLimit(10_000).ExtremePaginationLinks()
}

//#endregion tables/pagination/2

//#region tables/pagination/3

// SimpleOrders omits the total from the order queue.
func SimpleOrders(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).SimplePaginate()
}

//#endregion tables/pagination/3

//#region tables/pagination/4

// OrderHistory pages in both directions by placement time.
func OrderHistory(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).DateTime(),
	).CursorPaginate().DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
}

//#endregion tables/pagination/4

//#region tables/pagination/5

// OrderFeed loads older orders as the team scrolls.
func OrderFeed(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).DateTime(),
	).InfiniteScroll().DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
}

//#endregion tables/pagination/5

//#region tables/pagination/6

// CategoriesTable shows the store menu on one page.
func CategoriesTable(c *models.Category) *table.Table {
	return table.New(table.NewTextColumn(&c.Name)).WithoutPagination()
}

//#endregion tables/pagination/6
