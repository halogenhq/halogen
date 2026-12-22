package admin

//#region users-and-access/password-reset/reset-page
import (
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
)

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

//#endregion users-and-access/password-reset/reset-page
