// Package admin holds the Shelf page of the Go edition's page "Add pages
// under a record" (docs/go/resources/record-pages.md).
package admin

//#region resources/record-pages/2
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Shelf is where a product sits, and the manual that comes with it.
type Shelf struct {
	SKU        string           `json:"sku" db:"sku"`
	CategoryID int64            `json:"category_id"`
	Manual     *string          `json:"manual"`
	Category   *models.Category `json:"category,omitzero" model:"belongs_to"`
}

// ShelfPage moves a product to another category under another SKU, with its
// manual.
func ShelfPage() *halogen.RecordPage[Shelf, models.Product, models.User] {
	return panels.NewRecordPage[Shelf, models.Product]("Shelf").
		NavigationIcon(schema.IconWarehouse).
		Form(func(s *Shelf) *form.Form {
			return form.New(
				form.NewTextInput(&s.SKU).
					Label("SKU").
					Required().
					MaxLength(32).
					UniqueIn(func(p *models.Product) *string { return &p.SKU }),
				form.NewSelect(&s.CategoryID).Relationship(&s.Category, "name").Required(),
				form.NewFileUpload(&s.Manual).
					Disk("public").
					Directory("manuals").
					AcceptedFileTypes("application/pdf"),
			)
		}).
		MountFunc(func(_ context.Context, _ *models.User, product *models.Product) (*Shelf, error) {
			return &Shelf{SKU: product.SKU, CategoryID: product.CategoryID, Manual: product.Manual}, nil
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, product *models.Product, shelf Shelf) (*halogen.Notification, error) {
			return nil, model.Update(ctx, product, db.Values{
				"sku":         shelf.SKU,
				"category_id": shelf.CategoryID,
				"manual":      shelf.Manual,
			})
		})
}

//#endregion resources/record-pages/2
