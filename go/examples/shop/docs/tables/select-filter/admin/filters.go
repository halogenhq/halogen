package admin

import (
	"context"
	"fmt"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// StageFilter offers two of the orders' statuses, in the team's words.
func StageFilter(o *models.Order) *table.SelectFilter {
	//#region tables/select-filter/3
	return table.NewSelectFilter(&o.Status).Options(
		form.Option(string(models.OrderStatusPending), "Waiting for payment"),
		form.Option(string(models.OrderStatusProcessing), "Packing"),
	)
	//#endregion tables/select-filter/3
}

// StatusFilter offers every product status, any of several.
func StatusFilter(p *models.Product) *table.SelectFilter {
	//#region tables/select-filter/4
	return table.NewSelectFilter(&p.Status).EnumOptions(models.ProductStatuses...).Multiple()
	//#endregion tables/select-filter/4
}

// ParentFilter offers the parent categories, and the top-level ones.
func ParentFilter(c *models.Category) *table.SelectFilter {
	//#region tables/select-filter/5
	return table.NewRelationshipSelectFilter(&c.Parent, "name").
		Label("Parent").
		EmptyOption().
		EmptyOptionLabel("Top level")
	//#endregion tables/select-filter/5
}

// OpenFilter opens the orders on those still to ship.
func OpenFilter(o *models.Order) *table.SelectFilter {
	//#region tables/select-filter/6
	return table.NewSelectFilter(&o.Status).
		EnumOptions(models.OrderStatuses...).
		Multiple().
		Default([]models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing})
	//#endregion tables/select-filter/6
}

// CustomerFilter searches the customers, its first ones loaded with the
// list.
func CustomerFilter(o *models.Order) *table.SelectFilter {
	//#region tables/select-filter/7
	return table.NewRelationshipSelectFilter(&o.Customer, "name").
		Searchable().
		Preload()
	//#endregion tables/select-filter/7
}

// ShelfFilter offers the categories under another.
func ShelfFilter(p *models.Product) *table.SelectFilter {
	//#region tables/select-filter/8
	return table.NewRelationshipSelectFilter(&p.Category, "name").
		Label("Shelf").
		QueryFunc(func(_ context.Context, query *model.Builder[models.Category], _ *models.User) *model.Builder[models.Category] {
			return query.WhereNotNull("parent_id")
		})
	//#endregion tables/select-filter/8
}

// LabelledCustomerFilter names each customer with their address.
func LabelledCustomerFilter(o *models.Order) *table.SelectFilter {
	//#region tables/select-filter/9
	return table.NewRelationshipSelectFilter(&o.Customer, "name").
		Searchable().
		OptionLabelFunc(func(customer *models.Customer) string {
			return fmt.Sprintf("%s (%s)", customer.Name, customer.Email)
		})
	//#endregion tables/select-filter/9
}
