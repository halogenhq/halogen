package admin

import (
	"context"
	"net/http"

	"go.laravel.com/cache"
	"go.laravel.com/db"
	"go.laravel.com/web"

	"shop/models"

	"halogenhq.dev/halogen"
)

//#region resources/lifecycle-hooks/publishing

func checkMenu(ctx context.Context) error {
	publishing, err := cache.Has(ctx, "storefront.publishing")
	if err != nil {
		return err
	}
	if publishing {
		return web.Errorf(http.StatusConflict, "Wait for the menu to finish publishing.")
	}
	return nil
}

//#endregion resources/lifecycle-hooks/publishing

//#region resources/lifecycle-hooks/check

func checkChanges(categories *halogen.Resource[models.Category, models.User]) {
	categories.BeforeCreate(checkMenu).
		BeforeSave(func(ctx context.Context, _ *models.Category) error {
			return checkMenu(ctx)
		}).
		BeforeReorder(func(ctx context.Context, _ []*models.Category) error {
			return checkMenu(ctx)
		})
}

//#endregion resources/lifecycle-hooks/check

//#region resources/lifecycle-hooks/forget

func refreshMenu(ctx context.Context) error {
	return db.AfterCommit(ctx, func(ctx context.Context) error {
		return cache.Forget(ctx, "storefront.menu")
	})
}

//#endregion resources/lifecycle-hooks/forget

//#region resources/lifecycle-hooks/refresh

func refreshAfterChanges(categories *halogen.Resource[models.Category, models.User]) {
	refresh := func(ctx context.Context, _ *models.Category) error {
		return refreshMenu(ctx)
	}
	categories.AfterCreate(refresh).AfterSave(refresh).
		AfterReorder(func(ctx context.Context, _ []*models.Category) error {
			return refreshMenu(ctx)
		})
}

//#endregion resources/lifecycle-hooks/refresh
