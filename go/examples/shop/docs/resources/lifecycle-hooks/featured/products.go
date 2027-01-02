// Package admin keeps one product on the home page, for
// docs/resources/lifecycle-hooks.md.
package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	"shop/models"
)

//#region resources/lifecycle-hooks/one-record

// WithOneFeatured gives the products the hooks that keep one of them on the
// home page.
func WithOneFeatured(products *halogen.Resource[models.Product, models.User]) *halogen.Resource[models.Product, models.User] {
	return products.AfterCreate(featureAlone).AfterSave(featureAlone)
}

//#endregion resources/lifecycle-hooks/one-record

//#region resources/lifecycle-hooks/feature-alone

// featureAlone takes the other products off the home page once p is on it.
func featureAlone(ctx context.Context, p *models.Product) error {
	if !p.Featured {
		return nil
	}
	_, err := model.Query[models.Product]().
		Where("featured", "=", true).
		Where("id", "<>", p.ID).
		Update(ctx, db.Values{"featured": false})
	return err
}

//#endregion resources/lifecycle-hooks/feature-alone
