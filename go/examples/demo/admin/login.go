package admin

import (
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"

	"demo/models"
)

// The visitors of a public deployment of the demo only press "Log in".
func staffLogin() *accounts.Page[struct{}, accounts.LoginFields] {
	return accounts.NewLogin[struct{}]().Form(func(_ *struct{}, fields accounts.LoginFields) *form.Form {
		if email, password, shared := models.SharedAccount(); shared {
			fields.Login.Default(email)
			fields.Password.Default(password)
		}

		return form.New(fields.Login, fields.Password, fields.Remember)
	})
}
