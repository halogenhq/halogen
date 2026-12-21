package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/select/time-zone

// TimeZoneForm chooses the time zone that a team member works in.
func TimeZoneForm(u *models.User) *form.Form {
	return form.New(form.NewTimeZoneSelect(&u.Timezone))
}

//#endregion forms/select/time-zone

//#region forms/select/only

// LanguageForm chooses one of the panel's two languages.
func LanguageForm(u *models.User) *form.Form {
	return form.New(form.NewLanguageSelect(&u.Locale).Only("en", "es"))
}

//#endregion forms/select/only
