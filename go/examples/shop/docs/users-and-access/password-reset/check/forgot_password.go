// Package admin holds the samples for docs/users/password-reset.md.
package admin

//#region users-and-access/password-reset/request-check
import (
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
)

// The office's address.
const office = "203.0.113.10"

// ForgotPassword returns the page that asks for a reset link, which takes
// requests from the office alone.
func ForgotPassword() *accounts.Page[struct{}, accounts.RequestPasswordResetFields] {
	return accounts.NewRequestPasswordReset[struct{}]().AuthenticateFunc(fromOffice)
}

func fromOffice(r *web.Request, _ struct{}) error {
	if r.IP() == office {
		return nil
	}

	return &web.InputError{Fields: validation.Errors{
		{Field: "email", Messages: []string{"Ask for a link from the office."}},
	}}
}

//#endregion users-and-access/password-reset/request-check
