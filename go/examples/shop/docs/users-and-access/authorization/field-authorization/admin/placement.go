package admin

//#region users-and-access/authorization/field-authorization-4
import (
	"context"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// PlacementForm dates the order on the server as it is created.
func PlacementForm(o *models.Order) *form.Form {
	return form.New(
		form.NewHidden(&o.PlacedAt).FillOnCreateFunc(func(ctx context.Context) (time.Time, error) {
			return date.Now(ctx).UTC(), nil
		}),
	)
}

//#endregion users-and-access/authorization/field-authorization-4
