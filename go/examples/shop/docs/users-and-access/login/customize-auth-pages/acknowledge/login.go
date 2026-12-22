// Package admin holds the samples for docs/users-and-access/login.md.
package admin

//#region users-and-access/login/customize-auth-pages-5
import (
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
)

// TeamAccount is what the login page asks beside the credentials.
type TeamAccount struct {
	AcknowledgesTeamAccount bool `json:"acknowledges_team_account"`
}

// TeamLogin returns the panel's login page, which a team member accepts to
// use with their own account.
func TeamLogin() *accounts.Page[TeamAccount, accounts.LoginFields] {
	return accounts.NewLogin[TeamAccount]().Form(teamLoginForm)
}

func teamLoginForm(p *TeamAccount, fields accounts.LoginFields) *form.Form {
	return form.New(
		fields.Login,
		fields.Password,
		fields.Remember,
		form.NewCheckbox(&p.AcknowledgesTeamAccount).
			Label("I am using my own team account").
			Accepted(),
	)
}

//#endregion users-and-access/login/customize-auth-pages-5
