package admin

import (
	"context"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// VersionedSettingsPage is Shop's settings page, which keeps two admins from
// overwriting each other.
func VersionedSettingsPage() *halogen.Page[shop.StoreSettings, models.User] {
	return shop.SettingsPage().
		//#region pages/schema-pages/settings-version
		VersionFunc(func(ctx context.Context, _ *models.User) (string, error) {
			setting, err := model.Query[models.Setting]().LockForUpdate().First(ctx)
			if db.IsNotFound(err) {
				return "", nil
			}
			if err != nil {
				return "", err
			}

			return setting.UpdatedAt.UTC().Format(time.RFC3339Nano), nil
		})
	//#endregion pages/schema-pages/settings-version
}
