package models

import (
	"context"
	"fmt"
	"os"

	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/web"
)

// SharedAccount returns the account that a public deployment of the demo
// hands every visitor, from DEMO_LOGIN_EMAIL and DEMO_LOGIN_PASSWORD, which
// no one else's deployment sets.
func SharedAccount() (email, password string, ok bool) {
	email, password = os.Getenv("DEMO_LOGIN_EMAIL"), os.Getenv("DEMO_LOGIN_PASSWORD")

	return email, password, email != "" && password != ""
}

func (u *User) isShared() bool {
	email, _, ok := SharedAccount()

	return ok && u.Email == email
}

// Updating keeps the login and the role of the account that a public
// deployment's visitors share, whoever edits it and wherever, so that the
// next visitor gets in.
func (u *User) Updating(_ context.Context, values db.Values) error {
	if !u.isShared() {
		return nil
	}
	var invalid validation.Errors
	for _, kept := range []struct{ column, value string }{
		{"email", u.Email}, {"password", u.Password}, {"role", string(u.Role)},
	} {
		if value, ok := values[kept.column]; ok && fmt.Sprint(value) != kept.value {
			invalid.Add(kept.column, fmt.Sprintf("Visitors share this account, so its %s stays as it is.", kept.column))
		}
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

// Deleting keeps the account that a public deployment's visitors share.
func (u *User) Deleting(context.Context) error {
	if u.isShared() {
		return web.Errorf(409, "Visitors share this account, so it stays.")
	}

	return nil
}
