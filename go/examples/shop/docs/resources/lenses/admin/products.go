// Package admin holds the sample of the page "Lenses"
// (docs/resources/lenses.md).
package admin

//#region resources/lenses/1
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, with a list of the products to restock.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			View:    policies.ViewProduct,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Stock).Required().MinValue(0),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		}).
		Lenses(lowStock())
}

// The active products below 10 units, the next to restock.
func lowStock() *halogen.Lens[models.Product, models.User] {
	return panels.NewLens[models.Product]("low-stock").
		Label("To restock").
		Icon(schema.IconPackageMinus).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Description(&p.SKU).Searchable(),
				table.NewRelationshipTextColumn(&p.Category, "name").Label("Category"),
				table.NewTextColumn(&p.Stock).Numeric(0).Sortable(),
			).DefaultSort(&p.Stock, table.SortDirectionAsc)
		}).
		QueryFunc(func(_ context.Context, query *model.Builder[models.Product], _ *models.User) *model.Builder[models.Product] {
			return query.WhereEq("status", models.ProductStatusActive).Where("stock", "<", 10)
		})
}

//#endregion resources/lenses/1

var panels = halogen.For[models.User]()
