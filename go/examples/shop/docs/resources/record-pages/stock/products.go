// Package admin holds the Stock page of the Go edition's page "Add pages
// under a record" (docs/go/resources/record-pages.md).
package admin

//#region resources/record-pages/1
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products gives each product its View page, its edit page and its Stock
// page, which the staff keep.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		}).
		RecordSubNavigation(panels.NewSubNavigation[models.Product]().View().Edit().Page(StockPage()))
}

// StockLevel is what the Stock page edits.
type StockLevel struct {
	Stock int `json:"stock"`
}

// Restock lets the whole team count a product's stock, though only an admin
// changes the catalog.
func Restock(*models.Product) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		return nil
	}
}

// StockPage writes the units that the team counts on the shelf.
func StockPage() *halogen.RecordPage[StockLevel, models.Product, models.User] {
	return panels.NewRecordPage[StockLevel, models.Product]("Stock").
		NavigationIcon(schema.IconWarehouse).
		VisibleFor(Restock).
		Form(func(s *StockLevel) *form.Form {
			return form.New(
				form.NewTextInput(&s.Stock).
					MinValue(0).
					Suffix("units").
					HelperText("Count the shelf, then save."),
			)
		}).
		MountFunc(func(_ context.Context, _ *models.User, product *models.Product) (*StockLevel, error) {
			return &StockLevel{Stock: product.Stock}, nil
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, product *models.Product, level StockLevel) (*halogen.Notification, error) {
			if err := model.Update(ctx, product, db.Values{"stock": level.Stock}); err != nil {
				return nil, err
			}

			return halogen.NewNotification(product.Name + " restocked.").Status(schema.StatusSuccess), nil
		}).
		SubmitFor(Restock)
}

//#endregion resources/record-pages/1
