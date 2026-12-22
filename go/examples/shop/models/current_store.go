package models

//#region users-and-access/tenancy/set-up-4
import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/tenancy"
)

// CurrentStore loads the store selected by the request.
func CurrentStore(ctx context.Context) (Store, error) {
	id, ok := tenancy.Key[int64](ctx)
	if !ok {
		return Store{}, web.Errorf(404, "Store not found")
	}
	return model.Find[Store](ctx, id)
}

//#endregion users-and-access/tenancy/set-up-4
