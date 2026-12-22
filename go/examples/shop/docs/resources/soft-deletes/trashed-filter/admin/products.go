// Package admin defines the catalog with a trash for TrashedFilter.
package admin

//#region resources/soft-deletes/trashed-filter-1
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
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
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).Required().Unique(),
				form.NewTextInput(&p.SKU).Required().Unique(),
				form.NewTextInput(&p.Price).Required().MinValue(0),
				form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Required(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable()).
				Filters(table.NewTrashedFilter().Label("Deleted products"))
		}).
		RecordActions(action.NewActionGroup(
			action.NewDeleteAction(),
			action.NewRestoreAction(),
			action.NewForceDeleteAction(),
		))
}

//#endregion resources/soft-deletes/trashed-filter-1

var panels = halogen.For[models.User]()
