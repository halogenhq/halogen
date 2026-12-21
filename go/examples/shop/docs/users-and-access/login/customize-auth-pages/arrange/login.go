// Package admin holds the samples for docs/users-and-access/login.md.
package admin

//#region users-and-access/login/customize-auth-pages-3
import (
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
)

// TeamLogin returns the panel's login page, whose credentials stand in a
// section.
func TeamLogin() *accounts.Page[struct{}, accounts.LoginFields] {
	return accounts.NewLogin[struct{}]().Form(teamLoginForm)
}

func teamLoginForm(_ *struct{}, fields accounts.LoginFields) *form.Form {
	return form.New(
		form.NewSection("Your account").Schema(
			fields.Login.HelperText("The address your invitation went to."),
			fields.Password,
		),
		fields.Remember,
	)
}

//#endregion users-and-access/login/customize-auth-pages-3
