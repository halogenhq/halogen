// Package admin holds the pagination samples of the page "Sorting & Pagination"
// (docs/tables/sorting-and-pagination.md).
package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/search/pagination-1

// OrdersTable opens on fifty orders.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Paginated(25, 50, 100).DefaultPaginationPageOption(50)
}

//#endregion tables/search/pagination-1

//#region tables/sorting-and-pagination/all-records

// AllOrders offers every order on one page.
func AllOrders(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Paginated(25, 50).AllPaginationPageOption()
}

//#endregion tables/sorting-and-pagination/all-records

//#region tables/sorting-and-pagination/extreme-links

// BothEnds links to the first page and the last.
func BothEnds(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).ExtremePaginationLinks()
}

//#endregion tables/sorting-and-pagination/extreme-links

//#region tables/search/pagination-2

// CustomersTable counts small results exactly.
func CustomersTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name)).CountLimit(10_000)
}

//#endregion tables/search/pagination-2

//#region tables/search/pagination-3

// SimpleOrders omits the total from the order queue.
func SimpleOrders(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).SimplePaginate()
}

//#endregion tables/search/pagination-3

//#region tables/search/pagination-4

// OrderHistory pages in both directions by placement time.
func OrderHistory(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).DateTime(),
	).CursorPaginate().DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
}

//#endregion tables/search/pagination-4

//#region tables/search/pagination-5

// OrderFeed loads older orders as the team scrolls.
func OrderFeed(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).DateTime(),
	).InfiniteScroll().DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
}

//#endregion tables/search/pagination-5

//#region tables/search/pagination-6

// CategoriesTable shows the store menu on one page.
func CategoriesTable(c *models.Category) *table.Table {
	return table.New(table.NewTextColumn(&c.Name)).WithoutPagination()
}

//#endregion tables/search/pagination-6

//#region tables/sorting-and-pagination/selection-limit

// SmallBatches lets the team select 200 orders at most.
func SmallBatches(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).MaxSelectableRecords(200)
}

//#endregion tables/sorting-and-pagination/selection-limit

//#region tables/sorting-and-pagination/current-page-only

// PageByPage selects the orders of one page at a time.
func PageByPage(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).SelectCurrentPageOnly()
}

//#endregion tables/sorting-and-pagination/current-page-only

//#region tables/sorting-and-pagination/lazy-loaded

// LateOrders shows the table before its orders arrive.
func LateOrders(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).LazyLoaded()
}

//#endregion tables/sorting-and-pagination/lazy-loaded
