package admin

import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// PreferencesInfolist shows a team member's language and time zone.
func PreferencesInfolist(u *models.User) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/language-and-time-zone
		entries.NewTextEntry(&u.Locale).LanguageName(),
		entries.NewTextEntry(&u.Timezone).TimeZoneName(),
		//#endregion infolists/text-entry/language-and-time-zone
	)
}
