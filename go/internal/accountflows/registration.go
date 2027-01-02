package accountflows

import (
	"context"
	"errors"
	"fmt"

	"go.laravel.com/rate"
	"go.laravel.com/urls"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

func checkRegistration(page *accountsession.Registration, login string) error {
	if page.Err != nil {
		return page.Err
	}
	found := false
	for _, input := range page.Form.Inputs {
		switch input.Field.Column {
		case "password", "password_confirmation":
			return fmt.Errorf("the panel supplies %s: remove it from the registration form", input.Field.Column)
		case login:
			found = true
		}
	}
	if !found {
		return fmt.Errorf("add the login field %s to the registration form", login)
	}

	return nil
}

// RegistrationURL returns the sign-up page's URL for the login page, or
// null without a sign-up page.
func (a *Accounts) RegistrationURL(ctx context.Context) schema.Nullable[string] {
	if a.Registration == nil {
		return schema.Null[string]()
	}

	return schema.NewNullable(urls.To(ctx, a.registrationPath()))
}

func (a *Accounts) registrationPath() string {
	return a.services.url("/register")
}

func (a *Accounts) showRegistration(r *web.Request) *web.Response {
	form, err := bind.Adjust(r, a.Registration.Form.Adjustments, a.Registration.Form.Schema)
	if err != nil {
		return web.Fail(err)
	}
	form.Components = append([]schema.Component{}, form.Components...)
	for _, name := range []string{"password", "password_confirmation"} {
		field := a.services.PasswordField(r, name, "auth.registration.fields."+name)
		component, err := schema.ComponentOf(schema.BuiltinComponent{TextInput: field})
		if err != nil {
			return web.Fail(err)
		}
		form.Components = append(form.Components, component)
	}

	return pages.RenderInBrowser(r, pages.AuthRegister{Form: form, IconNodes: icons.Prop(form), URL: urls.To(r, a.registrationPath()), LoginURL: urls.To(r, a.services.Login)})
}

func (a *Accounts) register(r *web.Request) *web.Response {
	body, err := r.Bind[map[string]any]()
	if err != nil {
		return web.Fail(err)
	}
	path, field := a.services.Path, a.services.LoginField
	login, _ := body[field].(string)
	for _, key := range []string{"halogen.registration.ip:" + path + "|" + r.IPNetwork(), "halogen.registration:" + path + "|" + LoginKey(login)} {
		if _, err := rate.Attempt(r, key, rate.PerMinute(2)); err != nil {
			return a.rateError(r, field, err)
		}
	}
	var input struct {
		Password string `json:"password"`
	}
	passwordErr := r.ValidateInto(&input, validate.Worded(rule.Field(&input.Password, rule.Required, rule.Password, rule.Confirmed))...)
	user, err := a.Registration.Register(r, input.Password, passwordErr)
	if err != nil {
		return web.Fail(err)
	}
	if user == nil {
		return web.Fail(errors.New("halogen: registration returned no user"))
	}
	dispatchUnlogged(r, a.users.Registered(user))
	dispatch(r, accounts.Registered{Panel: path, Actor: user.AuthIdentifier(), IP: r.IP()})
	if elsewhere := a.LogIn(r, user, false); elsewhere != nil {
		return elsewhere
	}
	accounts.RecordLogin(r, user)
	// The sign-up's own event tells of its login too.
	accountsession.PutTold(r.Session(), user, user.AuthIdentifier())
	home := urls.To(r, path)
	if a.services.Verification {
		a.services.Verify(r)
		r.Session().Put(accountsession.VerificationPromptKey, a.services.url("/verify-email"))
		r.Session().Put(a.services.Intended, home)
		return web.Redirect(urls.To(r, a.services.url("/verify-email")))
	}

	return web.Redirect(home)
}
