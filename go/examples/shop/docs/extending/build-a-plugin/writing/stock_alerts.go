// Package writing contains the examples for docs/plugins/build-a-plugin.md.
package writing

//#region extending/build-a-plugin/write-records
import (
	"context"

	"halogenhq.dev/halogen"

	"shop/models"
)

// Archive archives a product that its supplier stopped making.
func Archive(ctx context.Context, panel *halogen.Panel[models.User], user *models.User, key string) error {
	products, err := panel.Records(ctx, user, "products")
	if err != nil {
		return err
	}
	product, err := products.Read(ctx, key)
	if err != nil {
		return err
	}
	_, err = products.Update(ctx, key, product.Version, map[string]any{"status": "archived"})

	return err
}

//#endregion extending/build-a-plugin/write-records
