// Package admin holds the samples of the Go edition's page "Build a page
// from fields, tables and widgets" (docs/go/pages/schema-pages.md).
package admin

//#region pages/schema-pages/2
import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/numeric"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Arrival is a product that arrives at the warehouse.
type Arrival struct {
	Name       string          `json:"name"`
	SKU        string          `json:"sku" db:"sku"`
	CategoryID int64           `json:"category_id"`
	Price      numeric.Decimal `json:"price"`

	Category *models.Category `json:"category,omitzero" model:"belongs_to"`
}

// ReceiveStockPage enters an arrival in the catalog.
func ReceiveStockPage() *halogen.Page[Arrival, models.User] {
	return halogen.NewPage[Arrival]("Receive stock", policies.CreateProduct).
		NavigationIcon(schema.IconPackagePlus).
		Form(func(a *Arrival) *form.Form {
			return form.New(
				form.NewTextInput(&a.Name).Required().MaxLength(255),
				form.NewTextInput(&a.SKU).
					Label("SKU").
					Required().
					MaxLength(32).
					UniqueIn(func(p *models.Product) *string { return &p.SKU }),
				form.NewSelect(&a.CategoryID).Relationship(&a.Category, "name").Required(),
				form.NewTextInput(&a.Price).Prefix("$").Required().MinValue(0),
			)
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, arrival Arrival) (*halogen.Notification, error) {
			product := models.Product{
				CategoryID: arrival.CategoryID,
				Name:       arrival.Name,
				Slug:       str.Slug(arrival.Name),
				SKU:        arrival.SKU,
				Price:      arrival.Price,
			}
			if err := model.Create(ctx, &product); err != nil {
				return nil, err
			}

			return halogen.NewNotification("Product received.").Status(schema.StatusSuccess), nil
		})
}

//#endregion pages/schema-pages/2
