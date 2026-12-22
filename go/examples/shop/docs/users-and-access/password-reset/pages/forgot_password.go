// Package admin holds the samples for docs/users/password-reset.md.
package admin

//#region users-and-access/password-reset/request-page
import (
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// ForgotPassword returns the page that asks for a reset link.
func ForgotPassword() *accounts.Page[struct{}, accounts.RequestPasswordResetFields] {
	return accounts.NewRequestPasswordReset[struct{}]().Form(forgotPasswordForm)
}

func forgotPasswordForm(_ *struct{}, fields accounts.RequestPasswordResetFields) *form.Form {
	return form.New(
		form.NewCallout("Use your work address").
			Description("The link goes to the address you log in with.").
			Status(schema.StatusInfo),
		fields.Email,
	)
}

//#endregion users-and-access/password-reset/request-page
