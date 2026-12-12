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

	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

const (
	pageRequestPasswordReset = "Halogen/Auth/RequestPasswordReset"
	pageResetPassword        = "Halogen/Auth/ResetPassword"
)

// passwordResetLimit is how many reset links one address asks for, and how
// many resets one address or one login tries, a minute, as Filament's
// RequestPasswordReset and ResetPassword allow.
var passwordResetLimit = rate.PerMinute(2)

// resetTimebox is how long a request for a link takes at least, whatever it
// found, so that its time tells no one who has an account.
const resetTimebox = 500 * time.Millisecond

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
	p.passwordReset = true

	return p
}

// passwordResetProblems returns what keeps the password reset from working:
// a user type that isn't a mail.Recipient.
func (p *Panel[U]) passwordResetProblems() []error {
	if !p.passwordReset {
		return nil
	}
	if _, ok := any(new(U)).(mail.Recipient); !ok {
		return []error{errors.New("halogen: the " + p.id + " panel resets passwords by email, but its user type isn't a mail.Recipient: give it a MailAddress method")}
	}

	return nil
}

// passwordResetRoutes registers the guest routes of the password reset:
// the page that asks for a link and its form's post, and the page that the
// link opens and its form's post.
func (p *Panel[U]) passwordResetRoutes(guest *routing.Router) {
	if !p.passwordReset {
		return
	}
	guest.Get("/forgot-password", p.showRequestPasswordReset).Name("password.request")
	guest.Post("/forgot-password", p.sendResetLink).Name("password.email")
	guest.Post("/reset-password", p.resetPassword).Name("password.update")
}

// passwordResetLinkRoute registers the page that the reset link opens,
// GET {panel}/reset-password/{token}, under the name password.reset, by
// which Laravel for Go's passwords link it. The router takes
// /reset-password/{token} and a tenant's /{tenant}/posts as equally
// specific, so a panel with tenants takes the token first, as
// {panel}/{token}/reset-password.
func (p *Panel[U]) passwordResetLinkRoute(route *routing.Router) {
	if !p.passwordReset {
		return
	}
	route.Prefix(p.path).Middleware(p.stack()...).Middleware(web.MiddlewareFunc(p.guest)).
		Get(p.resetLinkPath(), p.showResetPassword).Name("password.reset")
}

// resetLinkPath is the path of the reset link's page under the panel.
func (p *Panel[U]) resetLinkPath() string {
	if p.tenancy != nil {
		return "/{token}/reset-password"
	}

	return "/reset-password/{token}"
}

// showRequestPasswordReset renders the form that asks for the login of the
// account to reset, GET {panel}/forgot-password.
func (p *Panel[U]) showRequestPasswordReset(r *web.Request) *web.Response {
	login := p.loginInputSchema(r)
	login.Autofocus = new(true)

	return render(pageRequestPasswordReset, schema.AuthRequestPasswordResetProps{
		Form:     authForm(login),
		URL:      urls.To(r, p.path+"/forgot-password"),
		LoginURL: urls.To(r, p.path+"/login"),
	}, nil)
}

// sendResetLink emails a link to the reset page to the user who logs in
// with the login given, when the panel lets them in, POST
// {panel}/forgot-password. An unknown login, a user whom the panel denies,
// a second request within a minute of a link and an email that fails to
// queue get the same answer as a link sent, and the failure is reported.
// The answer, invalid input included, comes once resetTimebox has passed
// since the request came in. Over the address's limit, the login field
// names the seconds to wait, at once.
func (p *Panel[U]) sendResetLink(r *web.Request) *web.Response {
	started := time.Now()
	if _, err := rate.Attempt(r, "halogen.password_reset.request:"+r.IP(), passwordResetLimit); err != nil {
		if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
			return web.Invalid(p.loginField, p.throttled(r, tooMany.RetryAfter))
		}
		return web.Fail(err)
	}
	err := p.requestResetLink(r)
	waitOut(r, started.Add(resetTimebox))
	if err != nil {
		return web.Fail(err)
	}
	NewNotification(p.trans(r, "auth.password_reset.request.sent", nil)).Status(StatusSuccess).send(r)

	return web.Back()
}

// requestResetLink validates the request for a link and sends it, when the
// login finds a user whom the panel lets in.
func (p *Panel[U]) requestResetLink(r *web.Request) error {
	login, err := p.validatedLogin(r)
	if err != nil {
		return err
	}
	dispatch(r, PasswordResetRequested{Panel: p.path, Login: login, IP: r.IP()})
	err = auth.SendResetLinkWith(r, login, func(ctx context.Context, user *U, link string) error {
		if allowed, err := isAllowed(auth.Authorize(auth.WithUser(ctx, user), p.access)); err != nil || !allowed {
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

// validatedLogin returns the request's login, once it is a valid login.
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

// showResetPassword renders the form that sets a new password, GET
// {panel}/reset-password/{token}, which the link in the email opens with
// the login in its query string. A link that was used, replaced, sent for
// another login or is older than 60 minutes, or whose user the panel
// denies, shows as expired.
func (p *Panel[U]) showResetPassword(r *web.Request) *web.Response {
	token := r.PathValue("token")
	login := r.URL.Query().Get("email")
	valid := false
	if user, err := auth.ValidateResetToken[U](r, login, token); err == nil && user != nil {
		allowed, err := isAllowed(auth.Authorize(auth.WithUser(r, user), p.access))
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

	return render(pageResetPassword, schema.AuthResetPasswordProps{
		Form:                    authForm(field, password, p.newPasswordSchema(r, "password_confirmation", "auth.password_reset.reset.fields.password_confirmation")),
		URL:                     urls.To(r, p.path+"/reset-password"),
		Token:                   token,
		Login:                   login,
		IsExpired:               !valid,
		RequestPasswordResetURL: urls.To(r, p.path+"/forgot-password"),
	}, nil)
}

// newPassword is the form that sets a new password through a link.
type newPassword struct {
	Token    string `json:"token"`
	Password string `json:"password"`
}

// resetPassword sets the new password, POST {panel}/reset-password, and
// leads to the login page. The token works once, and the reset logs the
// user out of their other sessions. A token that doesn't work, or whose
// user the panel denies, is an error on the login field, and the password
// stays. Over the limit of the address or of the login, the login field
// names the seconds to wait.
func (p *Panel[U]) resetPassword(r *web.Request) *web.Response {
	body, err := r.Bind[map[string]any]()
	if err != nil {
		return web.Fail(err)
	}
	sent, _ := body[p.loginField].(string)
	for _, key := range []string{"halogen.password_reset.reset:" + r.IP(), "halogen.password_reset.reset:" + strings.ToLower(sent)} {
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
	invalid := web.Invalid(p.loginField, p.trans(r, "auth.password_reset.reset.invalid", nil))
	user, err := auth.ValidateResetToken[U](r, login, form.Token)
	if err != nil || user == nil {
		return invalid
	}
	if allowed, err := isAllowed(auth.Authorize(auth.WithUser(r, user), p.access)); err != nil || !allowed {
		return invalid
	}
	if user, err = auth.ResetPassword[U](r, login, form.Token, form.Password); err != nil {
		if _, ok := errors.AsType[*web.InputError](err); ok {
			return invalid
		}
		return web.Fail(err)
	}
	dispatch(r, PasswordReset{Panel: p.path, Actor: (*user).AuthIdentifier(), IP: r.IP()})
	NewNotification(p.trans(r, "auth.password_reset.reset.done", nil)).Status(StatusSuccess).send(r)

	return web.Redirect(urls.To(r, p.path+"/login"))
}

// loginInputSchema returns the login field of the account pages: the
// panel's login, as an email address when its users log in with one.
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

// newPasswordSchema returns a field of a new password, named name and
// labelled by the message of key, revealable.
func (p *Panel[U]) newPasswordSchema(ctx context.Context, name, key string) *schema.TextInput {
	return &schema.TextInput{
		FieldBase:    schema.FieldBase{Name: name, Label: p.trans(ctx, key, nil), Required: true},
		Autocomplete: schema.AutocompleteNewPassword,
		Revealable:   new(true),
		Type:         schema.TextInputTypePassword,
	}
}

// authForm returns the one-column form of an account page with inputs.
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

// waitOut waits until deadline, or until the request on ctx ends.
func waitOut(ctx context.Context, deadline time.Time) {
	timer := time.NewTimer(time.Until(deadline))
	defer timer.Stop()
	select {
	case <-timer.C:
	case <-ctx.Done():
	}
}
