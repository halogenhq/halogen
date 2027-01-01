// Package admin holds the samples for docs/users/login.md.
package admin

//#region users-and-access/login/lowercase
import (
	"strings"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
)

// TeamLogin returns the panel's login page, which takes an address in any
// case.
func TeamLogin() *accounts.Page[struct{}, accounts.LoginFields] {
	return accounts.NewLogin[struct{}]().Form(teamLoginForm)
}

func teamLoginForm(_ *struct{}, fields accounts.LoginFields) *form.Form {
	return form.New(
		fields.Login.DehydrateStateFunc(func(state any) any {
			if email, ok := state.(string); ok {
				return strings.ToLower(email)
			}
			return state
		}),
		fields.Password,
		fields.Remember,
	)
}

//#endregion users-and-access/login/lowercase
