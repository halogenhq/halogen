// Package admin holds samples of the page "Editable Columns"
// (docs/tables/editable-columns.md).
package admin

//#region tables/editable-cells/1
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// ProductForm sets the rules for catalog edits.
func ProductForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
		form.NewSelect(&p.Status).EnumOptions(models.ProductStatuses...).Required(),
		form.NewToggle(&p.Featured),
	)
}

// ProductsTable lets admins update stock and decide what appears in the store.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name).Searchable(),
		table.NewTextInputColumn(&p.Stock).Suffix("units").Width("8rem"),
		table.NewSelectColumn(&p.Status).EnumOptions(models.ProductStatuses...),
		table.NewToggleColumn(&p.Featured).OnIcon(schema.IconStar).OnColor(schema.ColorWarning),
	)
}

//#endregion tables/editable-cells/1

//#region tables/editable-cells/3

// SavedStatus waits for the server before displaying a change.
func SavedStatus(p *models.Product) *table.SelectColumn {
	return table.NewSelectColumn(&p.Status).EnumOptions(models.ProductStatuses...).WithoutOptimistic()
}

//#endregion tables/editable-cells/3

//#region tables/editable-cells/4

// OrderStatus locks the status once the parcel leaves.
func OrderStatus(o *models.Order) *table.SelectColumn {
	return table.NewSelectColumn(&o.Status).EnumOptions(models.OrderStatuses...).
		DisabledFunc(func(order *models.Order) bool { return order.ShippedAt != nil })
}

//#endregion tables/editable-cells/4
