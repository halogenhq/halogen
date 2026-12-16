package halogen

import (
	"context"
	"fmt"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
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
//		return form.New(form.NewCallout("For The Forge's staff").Status(schema.StatusInfo))
//	})
type AccountPage[D any] struct {
	engine *accountPage
}

// What its form collects crosses it as an any that holds a *D.
type accountPage struct {
	newData      func() any
	form         func() (bind.Form, error)
	authenticate func(ctx context.Context, data any) error
	booted       bool
	bootErr      error
	declared     schema.Form
	inputs       []bind.Input
}

// NewAccountPage returns an account page whose form collects D besides the
// panel's fields.
func NewAccountPage[D any]() *AccountPage[D] {
	return &AccountPage[D]{&accountPage{newData: func() any { return new(D) }}}
}

// Form shows the components that build returns over D's fields, such as a
// notice or a captcha, above the panel's own fields: the login, the
// password and "Remember me" on the login page, the email address on the
// page that asks for a reset link, and the email address, the new password
// and its confirmation on the page that sets it.
func (a *AccountPage[D]) Form[F FormSchema](build func(d *D) F) *AccountPage[D] {
	a.engine.form = func() (bind.Form, error) {
		probe, d := bind.NewProbe[D]()

		return build(d).BindForm(probe)
	}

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
	a.engine.authenticate = nil
	if authenticate != nil {
		a.engine.authenticate = func(ctx context.Context, data any) error { return authenticate(ctx, *rows.As[D](data)) }
	}

	return a
}

// AnyAccountPage is an account page of any data, which the panel's setters
// take.
type AnyAccountPage interface {
	accountPage() *accountPage
}

func (a *AccountPage[D]) accountPage() *accountPage { return a.engine }

func (a *accountPage) boot() error {
	if a.booted {
		return a.bootErr
	}
	a.booted = true
	if a.form == nil {
		return nil
	}
	bound, err := a.form()
	a.declared, a.inputs = bound.Schema, bound.Inputs
	a.bootErr = err

	return err
}

func (a *accountPage) columns() []string {
	names := make([]string, len(a.inputs))
	for i, input := range a.inputs {
		names[i] = input.Field.Column
	}

	return names
}

func (a *accountPage) validated(r *web.Request) (func(context.Context) error, error) {
	data := a.newData()
	if len(a.inputs) > 0 {
		if err := validate.Fill(r, "", a.inputs, schema.OperationCreate, data); err != nil {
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
	p.engine.checks.sets("Login")
	p.engine.account.login = page.accountPage()

	return p
}

// PasswordResetPages resets passwords as PasswordReset does, with request
// in place of the page that asks for a reset link and reset in place of the
// page that sets a new password.
func (p *Panel[U]) PasswordResetPages(request, reset AnyAccountPage) *Panel[U] {
	p.engine.checks.sets("PasswordResetPages")
	p.engine.passwordReset = true
	p.engine.account.requestPasswordReset, p.engine.account.resetPassword = request.accountPage(), reset.accountPage()

	return p
}

func (p *panel) accountPageProblems() []error {
	var problems []error
	for _, page := range []struct {
		name   string
		page   *accountPage
		fields []string
	}{
		{"login", p.account.login, []string{p.loginField, "password", "remember"}},
		{"request-password-reset", p.account.requestPasswordReset, []string{"email"}},
		{"reset-password", p.account.resetPassword, []string{"email", "password", "password_confirmation", "token"}},
	} {
		if page.page == nil {
			continue
		}
		if err := page.page.boot(); err != nil {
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

func accountForm(page *accountPage, fields schema.Form) schema.Form {
	if page == nil {
		return fields
	}
	fields.Components = append(append([]schema.Component{}, page.declared.Components...), fields.Components...)

	return fields
}

func accountCheck(r *web.Request, page *accountPage) (func(context.Context) error, error) {
	if page == nil {
		return func(context.Context) error { return nil }, nil
	}

	return page.validated(r)
}

func checkAccount(r *web.Request, page *accountPage) error {
	authenticate, err := accountCheck(r, page)
	if err != nil {
		return err
	}

	return authenticate(r)
}
