// Package admin holds the password reset pages, for the Go
// edition's page "Customize account forms"
// (docs/go/users-and-access/customize-auth-pages.md).
package admin

//#region users-and-access/customize-auth-pages/6
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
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

// NewPassword returns the page that sets a new password.
func NewPassword() *accounts.Page[struct{}, accounts.ResetPasswordFields] {
	return accounts.NewResetPassword[struct{}]().Form(newPasswordForm)
}

func newPasswordForm(_ *struct{}, fields accounts.ResetPasswordFields) *form.Form {
	return form.New(
		fields.Email,
		fields.Password.HelperText("Choose a strong password."),
		fields.PasswordConfirmation,
	)
}

// Panel lets the team recover a password on pages of its own.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		PasswordResetPages(ForgotPassword(), NewPassword())
}

//#endregion users-and-access/customize-auth-pages/6
