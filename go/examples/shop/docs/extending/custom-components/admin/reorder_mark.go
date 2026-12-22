package admin

//#region extending/custom-components/related-custom-columns
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/table"

	"shop/admin/plugins"
	"shop/models"
	"shop/policies"
)

// MarkedTable draws each product's reorder point with ReorderMark.
func MarkedTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewRelatedCustomColumn[models.Product, *int]("reorder_below", "ReorderMark", plugins.ReorderPoints{}).
			VisibleFor(policies.CreateProduct),
	)
}

// MarkedInfolist draws the same value with ReorderMarkEntry.
func MarkedInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name),
		entries.NewRelatedCustomEntry(&p.ReorderBelow, "ReorderMarkEntry").
			VisibleFor(policies.CreateProduct),
	)
}

//#endregion extending/custom-components/related-custom-columns
