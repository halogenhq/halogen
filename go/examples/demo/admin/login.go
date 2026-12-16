package admin

import (
	"os"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
)

// The visitors of a public deployment of the demo only press "Log in".
func staffLogin() *accounts.Page[struct{}, accounts.LoginFields] {
	return accounts.NewLogin[struct{}]().Form(func(_ *struct{}, fields accounts.LoginFields) *form.Form {
		if email, password, shared := sharedAccount(); shared {
			fields.Login.Default(email)
			fields.Password.Default(password)
		}

		return form.New(fields.Login, fields.Password, fields.Remember)
	})
}

// The account that a public deployment of the demo hands every visitor, which no one else's deployment sets.
func sharedAccount() (email, password string, shared bool) {
	email, password = os.Getenv("DEMO_LOGIN_EMAIL"), os.Getenv("DEMO_LOGIN_PASSWORD")

	return email, password, email != "" && password != ""
}
