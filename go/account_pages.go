package halogen

import (
	"context"
	"fmt"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// AccountPage is an account page of the host's in place of the panel's
// own: the login, which Panel.Login takes, or the pages that ask for a
// reset link and set a new password, which Panel.PasswordResetPages takes.
// D is what its form collects besides the panel's fields, such as a
// captcha's token, or struct{} for nothing:
//
//	halogen.NewAccountPage[struct{}]().Form(func(*struct{}) *form.Form {
//		return form.New(form.NewCallout("For The Forge's staff").Status(halogen.StatusInfo))
//	})
type AccountPage[D any] struct {
	form         func(probe *bind.Probe, p *D) (bind.Form, error)
	authenticate func(ctx context.Context, data D) error
	booted       bool
	bootErr      error
	declared     schema.Form
	inputs       []bind.Input
}

// NewAccountPage returns an account page whose form collects D besides the
// panel's fields.
func NewAccountPage[D any]() *AccountPage[D] {
	return &AccountPage[D]{}
}

// Form shows the components that build returns over D's fields, such as a
// notice or a captcha, above the panel's own fields: the login, the
// password and "Remember me" on the login page, the login on the page that
// asks for a reset link, and the login, the new password and its
// confirmation on the page that sets it.
func (a *AccountPage[D]) Form[F FormSchema](build func(d *D) F) *AccountPage[D] {
	a.form = func(probe *bind.Probe, p *D) (bind.Form, error) { return build(p).BindForm(probe) }

	return a
}

// AuthenticateFunc checks the request with what the form collected before
// the panel's own checks: before the password on the login, where a
// refusal counts as a failed attempt, before any account is looked up on
// the page that asks for a reset link, and before the token on the page
// that sets a new password. An error refuses the request, and a
// *web.InputError shows by its fields.
// Since nothing of the account is checked yet, a refusal tells nothing of
// it.
func (a *AccountPage[D]) AuthenticateFunc(authenticate func(ctx context.Context, data D) error) *AccountPage[D] {
	a.authenticate = authenticate

	return a
}

// AnyAccountPage is an account page of any data, which the panel's setters
// take.
type AnyAccountPage interface {
	bootAccount() error
	components() []schema.Component
	columns() []string
	validated(r *web.Request) (func(context.Context) error, error)
}

// bootAccount binds the page's form over D once, and returns its problems:
// a field of D that takes one of the names of the panel's fields, whose
// values would mix.
func (a *AccountPage[D]) bootAccount() error {
	if a.booted {
		return a.bootErr
	}
	a.booted = true
	if a.form == nil {
		return nil
	}
	probe, p := bind.NewProbe[D]()
	bound, err := a.form(probe, p)
	a.declared, a.inputs = bound.Schema, bound.Inputs
	a.bootErr = err

	return err
}

// components returns the components of the page's own form.
func (a *AccountPage[D]) components() []schema.Component {
	return a.declared.Components
}

// columns returns the names of the page's own fields.
func (a *AccountPage[D]) columns() []string {
	names := make([]string, len(a.inputs))
	for i, input := range a.inputs {
		names[i] = input.Field.Column
	}

	return names
}

// validated validates the page's own fields, and returns the check that
// runs its authenticate hook on their values.
func (a *AccountPage[D]) validated(r *web.Request) (func(context.Context) error, error) {
	var data D
	if len(a.inputs) > 0 {
		if err := validate.Fill(r, "", a.inputs, schema.OperationCreate, &data); err != nil {
			return nil, err
		}
	}

	return func(ctx context.Context) error {
		if a.authenticate == nil {
			return nil
		}
		return a.authenticate(ctx, data)
	}, nil
}

// Login puts page in place of the panel's login page, whose form shows the
// page's components above the login, the password and "Remember me", and
// whose AuthenticateFunc checks a login before its password.
func (p *Panel[U]) Login(page AnyAccountPage) *Panel[U] {
	p.checks.sets("Login")
	p.account.login = page

	return p
}

// PasswordResetPages resets passwords as PasswordReset does, with request
// in place of the page that asks for a reset link and reset in place of the
// page that sets a new password.
func (p *Panel[U]) PasswordResetPages(request, reset AnyAccountPage) *Panel[U] {
	p.checks.sets("PasswordResetPages")
	p.passwordReset = true
	p.account.requestPasswordReset, p.account.resetPassword = request, reset

	return p
}

// accountPageProblems returns the problems of the panel's own account
// pages: a form that doesn't bind, or a field that takes the name of one of
// the panel's.
func (p *Panel[U]) accountPageProblems() []error {
	var problems []error
	for _, page := range []struct {
		name   string
		page   AnyAccountPage
		fields []string
	}{
		{"login", p.account.login, []string{p.loginField, "password", "remember"}},
		{"request-password-reset", p.account.requestPasswordReset, []string{p.loginField}},
		{"reset-password", p.account.resetPassword, []string{p.loginField, "password", "password_confirmation", "token"}},
	} {
		if page.page == nil {
			continue
		}
		if err := page.page.bootAccount(); err != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s page: %w", p.id, page.name, err))
			continue
		}
		for _, column := range page.page.columns() {
			if slices.Contains(page.fields, column) {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s page has a field %s of its own, which the panel's field of that name takes: name it otherwise", p.id, page.name, column))
			}
		}
	}

	return problems
}

// accountForm returns the form of an account page: page's components, if
// it has its own, above the panel's fields.
func accountForm(page AnyAccountPage, fields schema.Form) schema.Form {
	if page == nil {
		return fields
	}
	fields.Components = append(append([]schema.Component{}, page.components()...), fields.Components...)

	return fields
}

// accountCheck validates the fields of page, when the panel has a page of
// its own, and returns the check of its authenticate hook.
func accountCheck(r *web.Request, page AnyAccountPage) (func(context.Context) error, error) {
	if page == nil {
		return func(context.Context) error { return nil }, nil
	}

	return page.validated(r)
}

// checkAccount validates the fields of page and runs its authenticate hook,
// when the panel has a page of its own.
func checkAccount(r *web.Request, page AnyAccountPage) error {
	authenticate, err := accountCheck(r, page)
	if err != nil {
		return err
	}

	return authenticate(r)
}
