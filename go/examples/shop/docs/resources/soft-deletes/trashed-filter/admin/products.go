// Package admin defines the catalog with a trash for TrashedFilter.
package admin

//#region resources/soft-deletes/trashed-filter-1
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products keeps deleted products until an admin removes them permanently.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny:     policies.ViewAnyProducts,
			View:        policies.ViewProduct,
			Create:      policies.CreateProduct,
			Update:      policies.UpdateProduct,
			Delete:      policies.DeleteProduct,
			Restore:     policies.RestoreProduct,
			ForceDelete: policies.ForceDeleteProduct,
		}).
		SoftDeletes(func(p *models.Product) **time.Time { return &p.DeletedAt }).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable()).
				FiltersLayout(schema.FiltersLayoutAboveContent).
				Filters(table.NewTrashedFilter().Name("deleted").Label("Deleted products").AlwaysVisible())
		}).
		RecordActions(action.NewActionGroup(
			action.NewDeleteAction(),
			action.NewRestoreAction(),
			action.NewForceDeleteAction(),
		))
}

//#endregion resources/soft-deletes/trashed-filter-1

var panels = halogen.For[models.User]()
