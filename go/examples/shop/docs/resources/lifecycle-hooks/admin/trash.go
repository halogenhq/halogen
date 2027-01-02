package admin

import (
	"context"
	"net/http"

	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"

	"shop/models"
)

//#region resources/lifecycle-hooks/restore

func checkRestores(products *halogen.Resource[models.Product, models.User]) {
	products.BeforeRestore(func(ctx context.Context, product *models.Product) error {
		taken, err := model.Query[models.Product]().
			WhereEq("name", product.Name).
			WhereNull("deleted_at").
			Exists(ctx)
		if err != nil {
			return err
		}
		if taken {
			return web.Errorf(http.StatusConflict, "Another product is called %s. Rename it first.", product.Name)
		}
		return nil
	})
}

//#endregion resources/lifecycle-hooks/restore
