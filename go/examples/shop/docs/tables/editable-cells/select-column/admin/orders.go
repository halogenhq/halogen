// Package admin holds samples of the page "Editable Columns"
// (docs/tables/editable-columns.md).
package admin

//#region tables/editable-cells/select-column-1
import (
	"context"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrderForm offers each order status as a button.
func OrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Required().MaxLength(20),
		form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...),
	)
}

// OrdersTable offers the same choices in the list.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
		table.NewSelectColumn(&o.Status).EnumOptions(models.OrderStatuses...).Width("10rem"),
	)
}

//#endregion tables/editable-cells/select-column-1

//#region tables/editable-cells/select-column-4

// ShippingStages names the stages the warehouse uses.
func ShippingStages(o *models.Order) *table.SelectColumn {
	return table.NewSelectColumn(&o.Status).Options(
		form.Option("pending", "Waiting for payment"),
		form.Option("processing", "Packing"),
		form.Option("shipped", "On its way"),
	)
}

//#endregion tables/editable-cells/select-column-4

//#region tables/editable-cells/select-column-swatch

// ColoredStatus shows each status beside its color.
func ColoredStatus(o *models.Order) *table.SelectColumn {
	return table.NewSelectColumn(&o.Status).EnumOptions(models.OrderStatuses...).
		ColorFunc(func(o *models.Order) schema.Color { return o.Status.Color() })
}

//#endregion tables/editable-cells/select-column-swatch

//#region tables/editable-cells/select-column-5

// BeforeDispatch reserves shipping for the action that records the dispatch time.
func BeforeDispatch(o *models.Order) *table.SelectColumn {
	return table.NewSelectColumn(&o.Status).EnumOptions(models.OrderStatuses...).
		DisabledOptionsFunc(func(_ context.Context, value string) bool { return value == "shipped" })
}

//#endregion tables/editable-cells/select-column-5

//#region tables/editable-cells/select-column-7

// Category offers the store's categories by name.
func Category(p *models.Product) *table.SelectColumn {
	return table.NewSelectColumn(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).
		Label("Category").SearchableOptions()
}

//#endregion tables/editable-cells/select-column-7
