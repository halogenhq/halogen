package accounts

import (
	"reflect"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
)

// Page is a page of the host's in place of the panel's own: the login,
// which halogen.Panel.Login takes, or the pages that ask for a reset link
// and set a new password, which halogen.Panel.PasswordResetPages takes. D is
// what its form collects besides the panel's fields, such as a captcha's
// token, or struct{} for nothing, and F is the panel's fields, which Form
// lays out.
type Page[D, F any] struct {
	pageBinding

	page accountsession.Page[F]
}

// Its own name keeps the binding's type out of the documentation.
type pageBinding = accountsession.PageBinding

// LoginFields are the panel's fields of the login form. Each may take any
// other method of its builder.
type LoginFields struct {
	// Login is the user's login, such as their email address, which the
	// panel's LoginField names.
	Login *form.TextInput
	// Password is the password, which the user may reveal unless the panel
	// sets WithoutRevealablePasswords.
	Password *form.TextInput
	// Remember is "Remember me", which keeps the user logged in after the
	// browser closes. A panel with an IdleTimeout or a LoginLifetime hides
	// it.
	Remember *form.Checkbox
}

// RequestPasswordResetFields are the panel's fields of the form that asks
// for a reset link.
type RequestPasswordResetFields struct {
	// Email is the address of the account whose password to reset, whatever
	// the panel's users log in with.
	Email *form.TextInput
}

// ResetPasswordFields are the panel's fields of the form that sets a new
// password.
type ResetPasswordFields struct {
	// Email is the address that the link was sent to, read-only, from the
	// link.
	Email *form.TextInput
	// Password is the new password.
	Password *form.TextInput
	// PasswordConfirmation is the new password again.
	PasswordConfirmation *form.TextInput
}

// NewLogin returns a login page whose form collects D besides the login, the
// password and "Remember me":
//
//	accounts.NewLogin[struct{}]().Form(func(_ *struct{}, fields accounts.LoginFields) *form.Form {
//		return form.New(
//			form.NewCallout("For The Forge's staff").Status(schema.StatusInfo),
//			fields.Login, fields.Password, fields.Remember,
//		)
//	})
func NewLogin[D any]() *Page[D, LoginFields] {
	return newPage[D, LoginFields]()
}

// NewRequestPasswordReset returns a page that asks for a reset link, whose
// form collects D besides the email address.
func NewRequestPasswordReset[D any]() *Page[D, RequestPasswordResetFields] {
	return newPage[D, RequestPasswordResetFields]()
}

// NewResetPassword returns a page that sets a new password, whose form
// collects D besides the email address, the password and its confirmation.
func NewResetPassword[D any]() *Page[D, ResetPasswordFields] {
	return newPage[D, ResetPasswordFields]()
}

func newPage[D, F any]() *Page[D, F] {
	p := &Page[D, F]{page: accountsession.Page[F]{Data: reflect.TypeFor[D]()}}
	p.pageBinding = accountsession.PageOf(&p.page)

	return p
}

// Form lays the form out: layout returns its components, over D's fields and
// the panel's own, which it places and may change, in one column unless it
// sets its own. Without Form, the page shows the panel's fields in their
// order. A form that leaves out a field
// that the page can't do without, such as the login page's password, keeps
// the panel from booting.
func (p *Page[D, F]) Form(layout func(d *D, fields F) *form.Form) *Page[D, F] {
	p.page.Form = nil
	if layout != nil {
		p.page.Form = func(probe *bind.Probe, data any, fields F) (bind.Form, error) {
			return layout(rows.As[D](data), fields).BindForm(probe)
		}
	}

	return p
}

// AuthenticateFunc checks the request, such as the network it comes from or
// a captcha's token in what the form collected, before the panel's own
// checks: before the password on the login, where a refusal counts as a
// failed attempt, before any account is looked up on the page that asks for
// a reset link, and before the token on the page that sets a new password.
// An error refuses the request, and a *web.InputError shows by its fields.
// Since nothing of the account is checked yet, a refusal tells nothing of
// it.
func (p *Page[D, F]) AuthenticateFunc(authenticate func(r *web.Request, data D) error) *Page[D, F] {
	p.page.Authenticate = nil
	if authenticate != nil {
		p.page.Authenticate = func(r *web.Request, data any) error { return authenticate(r, *rows.As[D](data)) }
	}

	return p
}
