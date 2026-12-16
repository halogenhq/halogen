package halogen

import (
	"context"
	"errors"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/mail"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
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

// Laravel forgets the token of a link that its callback refused, and tells no listener that one was sent.
var errResetDenied = errors.New("halogen: the panel denies the user of a password reset")

// PasswordResetRequested is a guest's request for a password reset link
// for an email address, which the panel answers alike whether or not an
// account has it.
type PasswordResetRequested struct {
	Panel string
	// Email is the address as the form sent it.
	Email string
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
// a link to {panel}/reset-password/{token}, with the address in its query
// string, to the user with the address given, when the panel's access
// ability lets them in. Both pages ask for an email address, whatever
// LoginField the users log in with. Every request gets the same answer,
// after the same time, so the page tells no one who has an account, and a
// failure to queue the email is reported rather than answered.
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
	email := p.emailInputSchema(r)
	email.Autofocus = new(true)
	form := accountForm(p.account.requestPasswordReset, authForm(email))

	return pages.RenderInBrowser(r, pages.AuthRequestPasswordReset{
		Form:      form,
		IconNodes: icons.Prop(form),
		URL:       urls.To(r, p.path+"/"+p.requestPasswordResetSlug()),
		LoginURL:  p.loginURL(r),
	})
}

// An unknown address, a denied user and a failed email get the same answer, after the timebox, as a link that was sent.
func (p *Panel[U]) sendResetLink(r *web.Request) *web.Response {
	started := time.Now()
	if _, err := rate.Attempt(r, "halogen.password_reset.request:"+r.IP(), passwordResetLimit); err != nil {
		if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
			return web.Invalid("email", p.throttled(r, tooMany.RetryAfter))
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
	email, err := p.validatedEmail(r)
	if err != nil {
		return err
	}
	if err := checkAccount(r, p.account.requestPasswordReset); err != nil {
		return err
	}
	dispatch(r, PasswordResetRequested{Panel: p.path, Email: email, IP: r.IP()})
	err = auth.SendResetLinkWith(r, email, func(ctx context.Context, user *U, link string) error {
		allowed, err := isAllowed(auth.Authorize(auth.WithUser(ctx, user), p.access()))
		if err != nil {
			return err
		}
		if !allowed {
			return errResetDenied
		}
		recipient, _ := any(user).(mail.Recipient)

		return mail.To(recipient).Queue(ctx, auth.ResetPasswordEmail{URL: link})
	})
	if err != nil && !errors.Is(err, errResetDenied) {
		r.Report(err)
	}

	return nil
}

func (p *Panel[U]) validatedEmail(r *web.Request) (string, error) {
	var input struct {
		Email string `json:"email"`
	}
	label := strings.ToLower(p.trans(r, "auth.login.fields.email", nil))
	if err := r.ValidateInto(&input, rule.Field(&input.Email, rule.Required, rule.Email).Label(label)); err != nil {
		return "", err
	}

	return input.Email, nil
}

// A link that was used, replaced or sent for another address, or whose user the panel denies, shows as expired.
func (p *Panel[U]) showResetPassword(r *web.Request) *web.Response {
	token := r.PathValue("token")
	email := r.URL.Query().Get("email")
	valid := false
	if user, err := auth.ValidateResetToken[U](r, email, token); err == nil && user != nil {
		allowed, err := isAllowed(auth.Authorize(auth.WithUser(r, user), p.access()))
		if err != nil {
			return web.Fail(err)
		}
		valid = allowed
	}
	field := p.emailInputSchema(r)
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
		Email:                   email,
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
	sent, _ := body["email"].(string)
	for _, key := range []string{"halogen.password_reset.reset:" + r.IP(), "halogen.password_reset.reset:" + accountflows.LoginKey(sent)} {
		if _, err := rate.Attempt(r, key, passwordResetLimit); err != nil {
			if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
				return web.Invalid("email", p.throttled(r, tooMany.RetryAfter))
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
	email, err := p.validatedEmail(r)
	if err != nil {
		return web.Fail(err)
	}
	if err := checkAccount(r, p.account.resetPassword); err != nil {
		return web.Fail(err)
	}
	invalid := web.Invalid("email", p.trans(r, "auth.password_reset.reset.invalid", nil))
	user, err := auth.ValidateResetToken[U](r, email, form.Token)
	if err != nil || user == nil {
		return invalid
	}
	if allowed, err := isAllowed(auth.Authorize(auth.WithUser(r, user), p.access())); err != nil || !allowed {
		return invalid
	}
	if user, err = auth.ResetPassword[U](r, email, form.Token, form.Password); err != nil {
		if _, ok := errors.AsType[*web.InputError](err); ok {
			return invalid
		}
		return web.Fail(err)
	}
	dispatch(r, PasswordReset{Panel: p.path, Actor: (*user).AuthIdentifier(), IP: r.IP()})
	NewNotification(p.trans(r, "auth.password_reset.reset.done", nil)).Status(schema.StatusSuccess).send(r)

	return web.Redirect(p.loginURL(r))
}

// A password manager fills the address as the login in a panel whose users log in with it.
func (p *Panel[U]) emailInputSchema(ctx context.Context) *schema.TextInput {
	email := &schema.TextInput{
		FieldBase:    schema.FieldBase{Name: "email", Label: p.trans(ctx, "auth.login.fields.email", nil), Required: true},
		Autocomplete: schema.AutocompleteEmail,
		Type:         schema.TextInputTypeEmail,
	}
	if p.loginField == "email" {
		email.Autocomplete = schema.AutocompleteUsername
	}

	return email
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
