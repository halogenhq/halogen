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
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/panelsession"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/validate"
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
// which logged them out of their other sessions and ended their access tokens
// and connected clients.
type PasswordReset struct {
	Panel string
	Actor string
	IP    string
}

// PasswordChanged is a user who changed their password on the profile, which
// asks for the old one.
type PasswordChanged struct {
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
// The email is Laravel Go's auth.ResetPasswordEmail, which the queue
// sends, so a worker must run, and the user type must be a
// mail.Recipient. A link works once, for 60 minutes. A reset logs the user
// out of their other sessions, and ends their access tokens and connected
// clients in every panel of their user type, each with its own event. A
// change of the password on the profile keeps both. Laravel Go's passwords
// link the route named password.reset, so one panel of an application resets
// passwords.
func (p *Panel[U]) PasswordReset() *Panel[U] {
	p.engine.checks.sets("PasswordReset")
	p.engine.passwordReset = true

	return p
}

func (p *panel) passwordResetProblems() []error {
	if !p.passwordReset {
		return nil
	}
	if _, ok := p.users.New().(mail.Recipient); !ok {
		return []error{errors.New("halogen: the " + p.id + " panel resets passwords by email, but its user type isn't a mail.Recipient: give it a MailAddress method")}
	}

	return nil
}

func (p *panel) passwordResetRoutes(guest *routing.Router) {
	if !p.passwordReset {
		return
	}
	guest.Get("/forgot-password", p.showRequestPasswordReset).Name("password.request")
	guest.Post("/forgot-password", p.sendResetLink).Name("password.email")
	guest.Post("/reset-password", p.resetPassword).Name("password.update")
}

func (p *panel) passwordResetLinkRoute(route *routing.Router) {
	if !p.passwordReset {
		return
	}
	route.Prefix(p.path).Middleware(p.stack()...).Without(panelsession.Ended{}).Middleware(web.MiddlewareFunc(p.guest)).
		Get(p.resetLinkPath(), p.showResetPassword).Name("password.reset")
}

// The router takes /reset-password/{token} and /{tenant}/posts as equally specific, so the token leads beside a tenant
// that is the path's first segment.
func (p *panel) resetLinkPath() string {
	if p.tenancy != nil && p.tenantOptions.domain == "" && p.tenantOptions.prefix == "" {
		return "/{token}/reset-password"
	}

	return "/reset-password/{token}"
}

func (p *panel) showRequestPasswordReset(r *web.Request) *web.Response {
	form, err := p.account.pages.requestPasswordReset.Form(r)
	if err != nil {
		return web.Fail(err)
	}

	return pages.RenderInBrowser(r, pages.AuthRequestPasswordReset{
		Form:      form,
		IconNodes: icons.Prop(form),
		URL:       urls.To(r, p.basePath()+"/forgot-password"),
		LoginURL:  p.loginURL(r),
	})
}

// An unknown address, a denied user and a failed email get the same answer, after the timebox, as a link that was sent.
func (p *panel) sendResetLink(r *web.Request) *web.Response {
	started := time.Now()
	if _, err := rate.Attempt(r, "halogen.password_reset.request:"+r.IPNetwork(), passwordResetLimit); err != nil {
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

	return web.Back()
}

func (p *panel) requestResetLink(r *web.Request) error {
	input, authenticate, err := p.account.pages.requestPasswordReset.Read(r)
	if err != nil {
		return err
	}
	if err := authenticate(); err != nil {
		return err
	}
	dispatch(r, PasswordResetRequested{Panel: p.path, Email: input.Email, IP: r.IP()})
	err = p.users.SendResetLink(r, input.Email, func(ctx context.Context, user auth.Authenticatable, link string) error {
		allowed, err := p.access.Allows(p.users.With(ctx, user))
		if err != nil {
			return err
		}
		if !allowed {
			return errResetDenied
		}
		recipient, _ := user.(mail.Recipient)

		return mail.To(recipient).Locale(readerLocale(ctx, user)).Queue(ctx, auth.ResetPasswordEmail{URL: link})
	})
	if err != nil && !errors.Is(err, errResetDenied) {
		r.Report(err)
	}

	return nil
}

// The form's email address is read-only, so it submits none: the request's own is the link's.
func (p *panel) validatedEmail(r *web.Request) (string, error) {
	var input struct {
		Email string `json:"email"`
	}
	label := strings.ToLower(p.trans(r, "auth.login.fields.email", nil))
	if err := r.ValidateInto(&input, validate.Worded(rule.Field(&input.Email, rule.Required, rule.Email).Label(label))...); err != nil {
		return "", err
	}

	return input.Email, nil
}

// A link that was used, replaced or sent for another address, or whose user the panel denies, shows as expired.
func (p *panel) showResetPassword(r *web.Request) *web.Response {
	token := r.PathValue("token")
	email := r.URL.Query().Get("email")
	user, err := p.users.ValidateResetToken(r, email, token)
	valid := err == nil
	if valid {
		valid, err = p.access.Allows(p.users.With(r, user))
	}
	if err != nil && !errors.Is(err, auth.ErrInvalidResetToken) {
		return web.Fail(err)
	}
	form, err := p.account.pages.resetPassword.Form(r)
	if err != nil {
		return web.Fail(err)
	}

	return pages.RenderInBrowser(r, pages.AuthResetPassword{
		Form:                    form,
		IconNodes:               icons.Prop(form),
		URL:                     urls.To(r, p.basePath()+"/reset-password"),
		Token:                   token,
		Email:                   email,
		IsExpired:               !valid,
		RequestPasswordResetURL: urls.To(r, p.basePath()+"/forgot-password"),
	})
}

type newPassword struct {
	Token    string `json:"token"`
	Password string `json:"password"`
}

// Whoever took over the account may have made a token or connected a client, which outlive its sessions.
func (p *panel) resetPassword(r *web.Request) *web.Response {
	body, err := r.Bind[map[string]any]()
	if err != nil {
		return web.Fail(err)
	}
	sent, _ := body["email"].(string)
	for _, key := range []string{"halogen.password_reset.reset:" + r.IPNetwork(), "halogen.password_reset.reset:" + accountflows.LoginKey(sent)} {
		if _, err := rate.Attempt(r, key, passwordResetLimit); err != nil {
			if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
				return web.Invalid("email", p.throttled(r, tooMany.RetryAfter))
			}
			return web.Fail(err)
		}
	}
	var form newPassword
	if err := r.ValidateInto(&form, validate.Worded(
		rule.Field(&form.Token, rule.Required),
		rule.Field(&form.Password, rule.Required, rule.Password, rule.Confirmed),
	)...); err != nil {
		return web.Fail(err)
	}
	_, authenticate, err := p.account.pages.resetPassword.Read(r)
	if err != nil {
		return web.Fail(err)
	}
	email, err := p.validatedEmail(r)
	if err != nil {
		return web.Fail(err)
	}
	if err := authenticate(); err != nil {
		return web.Fail(err)
	}
	invalid := web.Invalid("email", p.trans(r, "auth.password_reset.reset.invalid", nil))
	user, err := p.users.ValidateResetToken(r, email, form.Token)
	if errors.Is(err, auth.ErrInvalidResetToken) {
		return invalid
	}
	if err != nil {
		return web.Fail(err)
	}
	if allowed, err := p.access.Allows(p.users.With(r, user)); err != nil || !allowed {
		return invalid
	}
	if user, err = p.users.ResetPassword(r, email, form.Token, form.Password); err != nil {
		if errors.Is(err, auth.ErrInvalidResetToken) {
			return invalid
		}
		return web.Fail(err)
	}
	p.keepOtherUserTypes(r)
	dispatch(r, PasswordReset{Panel: p.path, Actor: user.AuthIdentifier(), IP: r.IP()})
	// In no transaction, since a token issued before its commit would still find the client's consent.
	ended := false
	for _, keeper := range p.accessKeepers(registry.From(r)) {
		had, err := keeper.endAccessOf(r, user.AuthIdentifier())
		if err != nil {
			return web.Fail(err)
		}
		ended = ended || had
	}
	done := NewNotification(p.trans(r, "auth.password_reset.reset.done", nil)).Status(schema.StatusSuccess)
	if ended {
		done.Body(p.trans(r, "auth.password_reset.reset.access_ended", nil))
	}
	done.send(r)

	return web.Redirect(p.loginURL(r))
}
