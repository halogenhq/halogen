package accounts

import (
	"cmp"
	"context"
	"errors"

	"go.laravel.com/auth"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/internal/validate"
)

// Registration is a panel's sign-up page, which halogen.Panel.Registration
// offers on the login page: the host's form and the function that creates
// the user once the form and the password validate.
type Registration[U auth.Authenticatable] struct {
	bound accountsession.Registration
}

// NewRegistration collects the login and the host's other fields in D,
// which build lays out over a probe of D, in one column unless it sets its
// own, and creates the user with register. The panel adds and checks both
// password fields.
func NewRegistration[D any, U auth.Authenticatable, F interface {
	BindForm(*bind.Probe) (bind.Form, error)
}](build func(*D) F, register func(context.Context, D, string) (*U, error)) *Registration[U] {
	probe, d := bind.NewProbe[D]()
	form, err := build(d).BindForm(probe)
	form.OneColumn()
	create := func(r *web.Request, password string, passwordErr error) (auth.Authenticatable, error) {
		values, err := validate.Values(r)
		if err != nil {
			return nil, err
		}
		input, fieldsErr := validate.Input[D](r, values, form.Inputs)
		if fieldsErr != nil || passwordErr != nil {
			var invalid web.InputError
			for _, err := range []error{fieldsErr, passwordErr} {
				if err == nil {
					continue
				}
				inputErr, ok := errors.AsType[*web.InputError](err)
				if !ok {
					return nil, err
				}
				invalid.Fields = append(invalid.Fields, inputErr.Fields...)
			}
			return nil, &invalid
		}
		user, err := register(r, input, password)

		return users.Held(user), err
	}

	return &Registration[U]{bound: accountsession.Registration{Form: form, Err: err, Register: create}}
}

// BindRegistration hands the panel the bound form and the function that
// creates the user, or nil without a page.
func (page *Registration[U]) BindRegistration() *accountsession.Registration {
	if page == nil {
		return nil
	}

	return &page.bound
}

// Registered records a successful sign-up.
type Registered struct{ Panel, Actor, IP string }

// VerificationPrompt returns the URL of the panel page that asked a new
// user to verify their email, which the application's verification handler
// returns to once the link passes, or fallback's when no sign-up asked.
func VerificationPrompt(r *web.Request, fallback string) string {
	prompt, _ := r.Session().Pull[string](accountsession.VerificationPromptKey)

	return urls.To(r, cmp.Or(prompt, fallback))
}
