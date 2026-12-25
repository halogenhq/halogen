package admin

//#region resources/record-pages/1
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// StockLevel is what the Stock page edits.
type StockLevel struct {
	Stock int `json:"stock"`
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
