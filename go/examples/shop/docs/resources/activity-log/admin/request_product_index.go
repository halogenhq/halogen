package admin

//#region resources/activity-log/7
import (
	"context"
	"strconv"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	"shop/models"
)

// RequestProductIndex records that the storefront's search index needs a
// product, for the team member whose save queued it.
type RequestProductIndex struct {
	ProductID int64
	Actor     string
}

// Handle writes the job's own entry, since it runs outside the panel's
// requests.
func (j RequestProductIndex) Handle(ctx context.Context) error {
	product, err := model.Find[models.Product](ctx, j.ProductID)
	if err != nil {
		return err
	}

	return ActivityLog.Record(ctx, halogen.Activity{
		Actor:       j.Actor,
		Panel:       "/admin",
		Resource:    "products",
		RecordKey:   strconv.FormatInt(product.ID, 10),
		RecordTitle: product.Name,
		Event:       "index_requested",
	})
}

//#endregion resources/activity-log/7
