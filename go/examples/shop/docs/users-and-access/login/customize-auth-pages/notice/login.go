// Package admin holds the samples for docs/users-and-access/login.md.
package admin

//#region users-and-access/login/customize-auth-pages-1
import (
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// TeamLogin returns the panel's login page: the login form under a notice
// that the panel is for the team.
func TeamLogin() *accounts.Page[struct{}, accounts.LoginFields] {
	return accounts.NewLogin[struct{}]().Form(teamLoginForm)
}

func teamLoginForm(_ *struct{}, fields accounts.LoginFields) *form.Form {
	return form.New(
		form.NewCallout("For the shop's team").
			Description("Ask an admin for an account.").
			Status(schema.StatusInfo),
		fields.Login,
		fields.Password,
		fields.Remember,
	)
}

//#endregion users-and-access/login/customize-auth-pages-1
