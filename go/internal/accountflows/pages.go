package accountflows

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// Page is a login or a password reset page that the panel bound: its form,
// over the host's data and the panel's input I, and the host's check.
type Page[I any] struct {
	form         bind.Form
	record       reflect.Type
	authenticate func(r *web.Request, data any) error
}

// LoginInput is what the panel reads of a login form. The login's field is
// named by the panel's LoginField.
type LoginInput struct {
	Login    string
	Password string
	Remember bool
}

// RequestPasswordResetInput is what the panel reads of a form that asks for
// a reset link.
type RequestPasswordResetInput struct {
	Email string `json:"email"`
}

// ResetPasswordInput is what the form that sets a new password writes
// through. Its email address is read-only, so the request's own names the
// account.
type ResetPasswordInput struct {
	Email                string `json:"email"`
	Password             string `json:"password"`
	PasswordConfirmation string `json:"password_confirmation"`
}

// PageSettings is what the pages' fields take of the panel.
type PageSettings struct {
	LoginField string
	Revealable bool
	// Label gives the label of a message of the panel's.
	Label func(key string) i18n.Label
}

// BindLogin binds page, or the panel's own login page for nil.
func (s PageSettings) BindLogin(page *accountsession.Page[accounts.LoginFields]) (*Page[LoginInput], error) {
	if page == nil {
		page = accounts.NewLogin[struct{}]().BindPage[accounts.LoginFields]()
	}
	input := reflect.StructOf([]reflect.StructField{
		{Name: "Login", Type: reflect.TypeFor[string](), Tag: reflect.StructTag(`json:"` + s.LoginField + `" db:"` + s.LoginField + `"`)},
		{Name: "Password", Type: reflect.TypeFor[string](), Tag: `json:"password"`},
		{Name: "Remember", Type: reflect.TypeFor[bool](), Tag: `json:"remember"`},
	})

	return bindPage(page, input, func(input *LoginInput) (accounts.LoginFields, *form.Form) {
		login := form.NewTextInput(&input.Login).Autocomplete(schema.AutocompleteUsername).Required().Autofocus()
		if s.LoginField == "email" {
			login.Label(s.Label("auth.login.fields.email")).Email()
		}
		fields := accounts.LoginFields{
			Login:    login,
			Password: s.password(&input.Password, "auth.login.fields.password").Autocomplete(schema.AutocompleteCurrentPassword),
			Remember: form.NewCheckbox(&input.Remember).Label(s.Label("auth.login.fields.remember")),
		}

		return fields, form.New(fields.Login, fields.Password, fields.Remember)
	}, []string{s.LoginField, "password"}, nil)
}

// BindRequestPasswordReset binds page, or the panel's own page that asks
// for a reset link for nil.
func (s PageSettings) BindRequestPasswordReset(page *accountsession.Page[accounts.RequestPasswordResetFields]) (*Page[RequestPasswordResetInput], error) {
	if page == nil {
		page = accounts.NewRequestPasswordReset[struct{}]().BindPage[accounts.RequestPasswordResetFields]()
	}

	return bindPage(page, reflect.TypeFor[RequestPasswordResetInput](), func(input *RequestPasswordResetInput) (accounts.RequestPasswordResetFields, *form.Form) {
		fields := accounts.RequestPasswordResetFields{Email: s.email(&input.Email).Email().Required().Autofocus()}

		return fields, form.New(fields.Email)
	}, []string{"email"}, nil)
}

// BindResetPassword binds page, or the panel's own page that sets a new
// password for nil.
func (s PageSettings) BindResetPassword(page *accountsession.Page[accounts.ResetPasswordFields]) (*Page[ResetPasswordInput], error) {
	if page == nil {
		page = accounts.NewResetPassword[struct{}]().BindPage[accounts.ResetPasswordFields]()
	}

	return bindPage(page, reflect.TypeFor[ResetPasswordInput](), func(input *ResetPasswordInput) (accounts.ResetPasswordFields, *form.Form) {
		fields := accounts.ResetPasswordFields{
			Email:                s.email(&input.Email).Email().ReadOnly(),
			Password:             s.password(&input.Password, "auth.password_reset.reset.fields.password").Autocomplete(schema.AutocompleteNewPassword).Autofocus(),
			PasswordConfirmation: s.password(&input.PasswordConfirmation, "auth.password_reset.reset.fields.password_confirmation").Autocomplete(schema.AutocompleteNewPassword),
		}

		return fields, form.New(fields.Email, fields.Password, fields.PasswordConfirmation)
	}, []string{"password", "password_confirmation"}, []string{"token"})
}

// A password manager fills the address as the login in a panel whose users log in with it.
func (s PageSettings) email(field *string) *form.TextInput {
	autocomplete := schema.AutocompleteEmail
	if s.LoginField == "email" {
		autocomplete = schema.AutocompleteUsername
	}

	return form.NewTextInput(field).Label(s.Label("auth.login.fields.email")).Autocomplete(autocomplete)
}

func (s PageSettings) password(field *string, key string) *form.TextInput {
	password := form.NewTextInput(field).Label(s.Label(key)).Password().Required()
	if s.Revealable {
		password.Revealable()
	}

	return password
}

// The stored type is I under the wire's names, and required are the fields
// that the panel can't do without. A field of the host's takes none of the
// panel's names, nor one of reserved.
func bindPage[I, F any](page *accountsession.Page[F], stored reflect.Type, fields func(input *I) (F, *form.Form), required, reserved []string) (*Page[I], error) {
	record := reflect.New(reflect.StructOf([]reflect.StructField{{Name: "Data", Type: page.Data}, {Name: "Input", Type: stored}}))
	data, input := partsOf[I](record)
	probe := bind.ProbeOver(record.Interface())
	supplied, own := fields(input)
	var bound bind.Form
	var err error
	if page.Form == nil {
		bound, err = own.BindForm(probe)
	} else {
		bound, err = page.Form(probe, data, supplied)
	}

	bound.OneColumn()

	names := slices.Clone(reserved)
	for i := range stored.NumField() {
		names = append(names, stored.Field(i).Tag.Get("json"))
	}
	var problems []error
	for _, input := range bound.Inputs {
		if column := input.Field.Column; input.Field.Index[0] == 0 && slices.Contains(names, column) {
			problems = append(problems, fmt.Errorf("it has a field %s of its own, which the panel's field of that name takes: name it otherwise", column))
		}
	}
	if len(problems) > 0 {
		return nil, errors.Join(problems...)
	}
	if err != nil {
		return nil, err
	}
	problems = append(bind.UniqueProblems(bound.Inputs), bind.StateProblems(bound, "its form")...)
	for _, name := range required {
		if !slices.ContainsFunc(bound.Inputs, func(input bind.Input) bool {
			return input.Field.Column == name && input.Writes(schema.OperationCreate)
		}) {
			problems = append(problems, fmt.Errorf("its form doesn't submit the panel's %s field, which the page can't do without: add it to what Form returns", name))
		}
	}

	return &Page[I]{form: bound, record: record.Type().Elem(), authenticate: page.Authenticate}, errors.Join(problems...)
}

// I differs from the record's type in its tags alone.
func partsOf[I any](record reflect.Value) (data any, input *I) {
	data = record.Elem().Field(0).Addr().Interface()
	input = record.Elem().Field(1).Addr().Convert(reflect.TypeFor[*I]()).Interface().(*I)

	return data, input
}

// Form returns the page's form for the request on ctx.
func (p *Page[I]) Form(ctx context.Context) (schema.Form, error) {
	return bind.Adjust(ctx, p.form.Adjustments, p.form.Schema)
}

// Read validates the form that the request's body holds, and returns the
// panel's input and the host's check of its own.
func (p *Page[I]) Read(r *web.Request) (input *I, authenticate func() error, err error) {
	record := reflect.New(p.record)
	values, err := validate.Values(r)
	if err != nil {
		return nil, nil, err
	}
	checked, err := validate.Check(r, validate.Form{Inputs: p.form.Inputs, Operation: schema.OperationCreate, Values: values})
	if err == nil {
		err = checked.Into(record.Interface())
	}
	if err != nil {
		return nil, nil, err
	}
	data, input := partsOf[I](record)

	return input, func() error {
		if p.authenticate == nil {
			return nil
		}

		return p.authenticate(r, data)
	}, nil
}
