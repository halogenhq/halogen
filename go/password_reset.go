package halogen

import (
	"context"
	"errors"
	"reflect"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/mail"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/panelsession"
	"halogenhq.dev/halogen/schema"
)

// A minute, as Filament's RequestPasswordReset and ResetPassword allow.
var passwordResetLimit = rate.PerMinute(2)

// PasswordResetRequested is a guest's request for a password reset link
// for a login, which the panel answers alike whether or not an account has
// it.
type PasswordResetRequested struct {
	Panel string
	// Login is the login as the form sent it.
	Login string
	IP    string
}

// PasswordReset is a user who set a new password through a reset link,
// which logged them out of their other sessions.
type PasswordReset struct {
	Panel string
	Actor string
	IP    string
}

// PasswordReset lets users who forgot their password reset it, from a
// "Forgot password?" link on the login page: {panel}/forgot-password emails
// a link to {panel}/reset-password/{token}, with the login in its query
// string, to the user who logs in with the login given, when the panel's access ability lets them in. Every request
// gets the same answer, after the same time, so the page tells no one who
// has an account, and a failure to queue the email is reported rather than
// answered.
//
// The email is Laravel for Go's auth.ResetPasswordEmail, which the queue
// sends, so a worker must run, and the user type must be a
// mail.Recipient. A link works once, for 60 minutes, and a reset logs the
// user out of their other sessions. Laravel for Go's passwords link the
// route named password.reset, so one panel of an application resets
// passwords.
func (p *Panel[U]) PasswordReset() *Panel[U] {
	p.checks.sets("PasswordReset")
	p.passwordReset = true

	return p
}

func (p *Panel[U]) passwordResetProblems() []error {
	if !p.passwordReset {
		return nil
	}
	if _, ok := any(new(U)).(mail.Recipient); !ok {
		return []error{errors.New("halogen: the " + p.id + " panel resets passwords by email, but its user type isn't a mail.Recipient: give it a MailAddress method")}
	}

	return nil
}

func (p *Panel[U]) passwordResetRoutes(guest *routing.Router) {
	if !p.passwordReset {
		return
	}
	guest.Get("/"+p.requestPasswordResetSlug(), p.showRequestPasswordReset).Name("password.request")
	guest.Post("/"+p.requestPasswordResetSlug(), p.sendResetLink).Name("password.email")
	guest.Post("/"+p.resetPasswordSlug(), p.resetPassword).Name("password.update")
}

// The router takes /reset-password/{token} and /{tenant}/posts as equally specific, so with tenants the token leads.
func (p *Panel[U]) passwordResetLinkRoute(route *routing.Router) {
	if !p.passwordReset {
		return
	}
	route.Prefix(p.path).Middleware(p.stack()...).Without(panelsession.Ended{}).Middleware(web.MiddlewareFunc(p.guest)).
		Get(p.resetLinkPath(), p.showResetPassword).Name("password.reset")
}

func (p *Panel[U]) resetLinkPath() string {
	if p.tenancy != nil {
		return "/{token}/" + p.resetPasswordSlug()
	}

	return "/" + p.resetPasswordSlug() + "/{token}"
}

func (p *Panel[U]) showRequestPasswordReset(r *web.Request) *web.Response {
	login := p.loginInputSchema(r)
	login.Autofocus = new(true)
	form := accountForm(p.account.requestPasswordReset, authForm(login))

	return pages.RenderInBrowser(r, pages.AuthRequestPasswordReset{
		Form:      form,
		IconNodes: icons.Prop(form),
		URL:       urls.To(r, p.path+"/"+p.requestPasswordResetSlug()),
		LoginURL:  p.loginURL(r),
	})
}

// An unknown login, a denied user and a failed email get the same answer, after the timebox, as a link that was sent.
func (p *Panel[U]) sendResetLink(r *web.Request) *web.Response {
	started := time.Now()
	if _, err := rate.Attempt(r, "halogen.password_reset.request:"+r.IP(), passwordResetLimit); err != nil {
		if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
			return web.Invalid(p.loginField, p.throttled(r, tooMany.RetryAfter))
		}
		return web.Fail(err)
	}
	err := p.requestResetLink(r)
	p.waitOut(r, started)
	if err != nil {
		return web.Fail(err)
	}
	NewNotification(p.trans(r, "auth.password_reset.request.sent", nil)).Status(schema.StatusSuccess).send(r)

	return web.Back()
}

func (p *Panel[U]) requestResetLink(r *web.Request) error {
	login, err := p.validatedLogin(r)
	if err != nil {
		return err
	}
	if err := checkAccount(r, p.account.requestPasswordReset); err != nil {
		return err
	}
	dispatch(r, PasswordResetRequested{Panel: p.path, Login: login, IP: r.IP()})
	err = auth.SendResetLinkWith(r, login, func(ctx context.Context, user *U, link string) error {
		if allowed, err := isAllowed(auth.Authorize(auth.WithUser(ctx, user), p.access())); err != nil || !allowed {
			return err
		}
		recipient, _ := any(user).(mail.Recipient)

		return mail.To(recipient).Queue(ctx, auth.ResetPasswordEmail{URL: link})
	})
	if err != nil {
		r.Report(err)
	}

	return nil
}

func (p *Panel[U]) validatedLogin(r *web.Request) (string, error) {
	input := reflect.New(reflect.StructOf([]reflect.StructField{
		{Name: "Login", Type: reflect.TypeFor[string](), Tag: reflect.StructTag(`json:"` + p.loginField + `"`)},
	}))
	login := input.Elem().Field(0).Addr().Interface().(*string)
	rules := []validation.Rule{rule.Required}
	if p.loginField == "email" {
		rules = append(rules, rule.Email)
	}
	if err := r.ValidateInto(input.Interface(), rule.Field(login, rules...).Label(strings.ToLower(p.loginLabel(r)))); err != nil {
		return "", err
	}

	return *login, nil
}

// A link that was used, replaced or sent for another login, or whose user the panel denies, shows as expired.
func (p *Panel[U]) showResetPassword(r *web.Request) *web.Response {
	token := r.PathValue("token")
	login := r.URL.Query().Get("email")
	valid := false
	if user, err := auth.ValidateResetToken[U](r, login, token); err == nil && user != nil {
		allowed, err := isAllowed(auth.Authorize(auth.WithUser(r, user), p.access()))
		if err != nil {
			return web.Fail(err)
		}
		valid = allowed
	}
	field := p.loginInputSchema(r)
	field.Required = false
	field.ReadOnly = new(true)
	password := p.newPasswordSchema(r, "password", "auth.password_reset.reset.fields.password")
	password.Autofocus = new(true)
	form := accountForm(p.account.resetPassword, authForm(field, password, p.newPasswordSchema(r, "password_confirmation", "auth.password_reset.reset.fields.password_confirmation")))

	return pages.RenderInBrowser(r, pages.AuthResetPassword{
		Form:                    form,
		IconNodes:               icons.Prop(form),
		URL:                     urls.To(r, p.path+"/"+p.resetPasswordSlug()),
		Token:                   token,
		Login:                   login,
		IsExpired:               !valid,
		RequestPasswordResetURL: urls.To(r, p.path+"/"+p.requestPasswordResetSlug()),
	})
}

type newPassword struct {
	Token    string `json:"token"`
	Password string `json:"password"`
}

// The reset logs the user out of their other sessions.
func (p *Panel[U]) resetPassword(r *web.Request) *web.Response {
	body, err := r.Bind[map[string]any]()
	if err != nil {
		return web.Fail(err)
	}
	sent, _ := body[p.loginField].(string)
	for _, key := range []string{"halogen.password_reset.reset:" + r.IP(), "halogen.password_reset.reset:" + accountflows.LoginKey(sent)} {
		if _, err := rate.Attempt(r, key, passwordResetLimit); err != nil {
			if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
				return web.Invalid(p.loginField, p.throttled(r, tooMany.RetryAfter))
			}
			return web.Fail(err)
		}
	}
	var form newPassword
	if err := r.ValidateInto(&form,
		rule.Field(&form.Token, rule.Required),
		rule.Field(&form.Password, rule.Required, rule.Password, rule.Confirmed),
	); err != nil {
		return web.Fail(err)
	}
	login, err := p.validatedLogin(r)
	if err != nil {
		return web.Fail(err)
	}
	if err := checkAccount(r, p.account.resetPassword); err != nil {
		return web.Fail(err)
	}
	invalid := web.Invalid(p.loginField, p.trans(r, "auth.password_reset.reset.invalid", nil))
	user, err := auth.ValidateResetToken[U](r, login, form.Token)
	if err != nil || user == nil {
		return invalid
	}
	if allowed, err := isAllowed(auth.Authorize(auth.WithUser(r, user), p.access())); err != nil || !allowed {
		return invalid
	}
	if user, err = auth.ResetPassword[U](r, login, form.Token, form.Password); err != nil {
		if _, ok := errors.AsType[*web.InputError](err); ok {
			return invalid
		}
		return web.Fail(err)
	}
	dispatch(r, PasswordReset{Panel: p.path, Actor: (*user).AuthIdentifier(), IP: r.IP()})
	NewNotification(p.trans(r, "auth.password_reset.reset.done", nil)).Status(schema.StatusSuccess).send(r)

	return web.Redirect(p.loginURL(r))
}

func (p *Panel[U]) loginInputSchema(ctx context.Context) *schema.TextInput {
	login := &schema.TextInput{
		FieldBase:    schema.FieldBase{Name: p.loginField, Label: p.loginLabel(ctx), Required: true},
		Autocomplete: schema.AutocompleteUsername,
	}
	if p.loginField == "email" {
		login.Type = schema.TextInputTypeEmail
	}

	return login
}

func (p *Panel[U]) newPasswordSchema(ctx context.Context, name, key string) *schema.TextInput {
	return &schema.TextInput{
		FieldBase:    schema.FieldBase{Name: name, Label: p.trans(ctx, key, nil), Required: true},
		Autocomplete: schema.AutocompleteNewPassword,
		Revealable:   p.revealable(),
		Type:         schema.TextInputTypePassword,
	}
}

func authForm(inputs ...*schema.TextInput) schema.Form {
	components := make([]schema.Component, len(inputs))
	for i, input := range inputs {
		component, err := schema.ComponentOf(schema.BuiltinComponent{TextInput: input})
		if err != nil {
			// A built-in's typed props always write.
			panic(err)
		}
		components[i] = component
	}

	return schema.Form{Columns: grid.Columns(1), Components: components}
}
