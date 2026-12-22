package admin

//#region extending/custom-components/related-columns
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/table"

	"shop/admin/plugins"
	"shop/models"
	"shop/policies"
)

// ReorderTable lists each product with its reorder point.
func ReorderTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewRelatedTextColumn[models.Product, *int]("reorder_below", plugins.ReorderPoints{}).
			Label("Reorder below").
			Placeholder("Default").
			VisibleFor(policies.CreateProduct),
	)
}

// ReorderInfolist shows the reorder point that the form's field holds.
func ReorderInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name),
		entries.NewRelatedTextEntry(&p.ReorderBelow).
			Label("Reorder below").
			Placeholder("Default").
			VisibleFor(policies.CreateProduct),
	)
}

//#endregion extending/custom-components/related-columns
