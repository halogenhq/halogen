package widgets

import (
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// Summary is the orders' number, total and date alone.
func Summary() *widgets.TableWidget[models.Order] {
	//#region widgets/dashboards/table-widgets-2
	return widgets.NewTableWidget[models.Order]().
		Columns(func(o *models.Order) []any { return []any{&o.Number, &o.Total, &o.PlacedAt} })
	//#endregion widgets/dashboards/table-widgets-2
}

// LargeOrders is the orders of 500 dollars or more.
func LargeOrders() *widgets.TableWidget[models.Order] {
	//#region widgets/dashboards/table-widgets-3
	// The large orders, which the team checks before they ship.
	return widgets.NewTableWidget[models.Order]().
		Scope(func(orders *model.Builder[models.Order]) *model.Builder[models.Order] {
			return orders.WhereGe("total", numeric.FromInt(500))
		})
	//#endregion widgets/dashboards/table-widgets-3
}

// Pending is the orders under the pending tab.
func Pending() *widgets.TableWidget[models.Order] {
	//#region widgets/dashboards/table-widgets-4
	return widgets.NewTableWidget[models.Order]().Tab("pending")
	//#endregion widgets/dashboards/table-widgets-4
}

// Largest is the orders, the largest first.
func Largest() *widgets.TableWidget[models.Order] {
	//#region widgets/dashboards/table-widgets-5
	return widgets.NewTableWidget[models.Order]().
		DefaultSort(func(o *models.Order) *numeric.Decimal { return &o.Total }, table.SortDirectionDesc)
	//#endregion widgets/dashboards/table-widgets-5
}

// TenAPage is the orders, ten a page.
func TenAPage() *widgets.TableWidget[models.Order] {
	//#region widgets/dashboards/table-widgets-6
	return widgets.NewTableWidget[models.Order]().PerPage(10)
	//#endregion widgets/dashboards/table-widgets-6
}

// Latest is the five orders placed last.
func Latest() *widgets.TableWidget[models.Order] {
	//#region widgets/dashboards/table-widgets-7
	return widgets.NewTableWidget[models.Order]().
		DefaultSort(func(o *models.Order) *time.Time { return &o.PlacedAt }, table.SortDirectionDesc).
		Limit(5)
	//#endregion widgets/dashboards/table-widgets-7
}

// Archived is the products filtered by their status.
func Archived() *widgets.TableWidget[models.Product] {
	//#region widgets/dashboards/table-filter
	return widgets.NewTableWidget[models.Product]().Filter("status", models.ProductStatusArchived)
	//#endregion widgets/dashboards/table-filter
}

// Last is five orders without a search.
func Last() *widgets.TableWidget[models.Order] {
	//#region widgets/dashboards/without-search
	return widgets.NewTableWidget[models.Order]().Limit(5).WithoutSearch()
	//#endregion widgets/dashboards/without-search
}

// FirstPage is the first page of the orders.
func FirstPage() *widgets.TableWidget[models.Order] {
	//#region widgets/dashboards/without-pagination
	return widgets.NewTableWidget[models.Order]().WithoutPagination()
	//#endregion widgets/dashboards/without-pagination
}
