// Package login holds the magazine's login page, where the contributors'
// portal sends its guests, since the portal has no login page of its own.
// It links new freelance writers to the portal's sign-up.
package login

import (
	"go.laravel.com/auth"
	"go.laravel.com/rate"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"

	"demo/models"
)

// Login is the login form's input.
type Login struct {
	Email    string `json:"email" transform:"lowercase"`
	Password string `json:"password"`
	Remember bool   `json:"remember"`
}

// Rules requires an email address and a password.
func (f *Login) Rules() validation.Rules {
	return validation.For(f,
		rule.Field(&f.Email, rule.Required, rule.Email),
		rule.Field(&f.Password, rule.Required),
	)
}

// Show answers the login page.
func Show(*web.Request) *web.Response {
	return web.View("auth.login", nil)
}

// Store logs a writer in, five attempts a minute for one address from one
// IP, and takes them back to the page they asked for, such as the portal, or
// else to the magazine's home page. The staff panel, which the same login
// opens, counts from it.
func Store(r *web.Request) *web.Response {
	form, err := r.Validate[Login]()
	if err != nil {
		return web.Fail(err)
	}
	if err := auth.AttemptThrottled(r, form.Email, form.Password, form.Remember, rate.PerMinute(5)); err != nil {
		return web.Fail(err)
	}
	accounts.RecordLogin(r, r.User[models.User]())

	return auth.RedirectIntendedRoute("home")
}
