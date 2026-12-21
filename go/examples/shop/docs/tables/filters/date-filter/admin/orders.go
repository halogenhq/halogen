// Package admin holds the samples of the page "DateFilter"
// (docs/tables/filters.md).
package admin

//#region tables/filters/date-filter-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lists the orders, which a range of days that they were placed in
// narrows.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Searchable(),
				table.NewTextColumn(&o.PlacedAt).DateTime().Sortable(),
			).
				Filters(table.NewDateFilter(&o.PlacedAt).Label("Placed"))
		})
}

//#endregion tables/filters/date-filter-1

//#region tables/filters/date-filter-5

// PlacedFilter narrows the orders to a range of minutes they were placed in.
func PlacedFilter(o *models.Order) *table.DateFilter {
	return table.NewDateFilter(&o.PlacedAt).
		Label("Placed").
		Time()
}

//#endregion tables/filters/date-filter-5

var panels = halogen.For[models.User]()
