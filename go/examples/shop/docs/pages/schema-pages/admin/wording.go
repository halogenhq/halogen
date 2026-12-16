package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// WordedSettingsPage is Shop's settings page, worded for the user who reads
// it.
func WordedSettingsPage() *halogen.Page[shop.StoreSettings, models.User] {
	return shop.SettingsPage().
		//#region pages/schema-pages/7
		HeadingFunc(func(_ *models.User, settings *shop.StoreSettings) string {
			if settings == nil {
				return "Settings"
			}

			return settings.StoreName + " settings"
		}).
		SubheadingFunc(func(user *models.User, _ *shop.StoreSettings) string {
			if user.Role == models.RoleAdmin {
				return ""
			}

			return "Ask an admin to change these."
		}).
		SubmitLabelFunc(func(*models.User, *shop.StoreSettings) string {
			return "Save the settings"
		})
	//#endregion pages/schema-pages/7
}
