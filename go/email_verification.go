package halogen

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/mail"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

const pageEmailVerificationPrompt = "Halogen/Auth/EmailVerificationPrompt"

// sendLinkKey is the session key that asks the prompt to send a link as it
// shows, which a save of the profile puts, since the save may have changed
// the address.
const sendLinkKey = "halogen.verification.send_link"

// verificationLimit is how many links one user may ask for a minute, as
// Filament's EmailVerificationPrompt allows.
var verificationLimit = rate.PerMinute(2)

// EmailVerification keeps a user who hasn't verified their email address
// on the panel's prompt, {panel}/verify-email, which emails a new link on
// request, twice a minute at most, and after a save of the profile, which
// may have changed the address. A request that expects JSON gets a 403.
//
// The user type implements auth.MustVerifyEmail and mail.Recipient, and the
// link is Laravel for Go's auth.VerificationEmail to the application's
// route named verification.verify, whose handler calls auth.VerifyEmail and
// then sends the user to the prompt, which brings a verified user back to
// the panel page they asked for:
//
//	route.Get("/email/verify/{id}/{hash}", func(r *web.Request) *web.Response {
//		if _, err := auth.VerifyEmail[models.User](r); err != nil {
//			return web.Fail(err)
//		}
//		return web.Redirect(urls.To(r, "/admin/verify-email"))
//	}).Name("verification.verify")
func (p *Panel[U]) EmailVerification() *Panel[U] {
	p.account.emailVerification = true

	return p
}

// emailVerificationProblems returns what keeps the email verification from
// working: a user type that can't verify its address or receive mail.
func (p *Panel[U]) emailVerificationProblems() []error {
	if !p.account.emailVerification {
		return nil
	}
	user := reflect.TypeFor[U]().Name()
	var problems []error
	if _, ok := any(*new(U)).(auth.MustVerifyEmail); !ok {
		problems = append(problems, fmt.Errorf("halogen: the %s panel verifies email addresses, but %s isn't an auth.MustVerifyEmail: give it HasVerifiedEmail and EmailForVerification methods with value receivers", p.id, user))
	}
	if _, ok := any(new(U)).(mail.Recipient); !ok {
		problems = append(problems, fmt.Errorf("halogen: the %s panel verifies email addresses by email, but %s isn't a mail.Recipient: give it a MailAddress method", p.id, user))
	}

	return problems
}

// emailVerificationRoutes registers the prompt and its resend under
// signedIn, the routes of a logged-in user whom the panel lets in, and
// returns the router of the routes that a verified user opens.
func (p *Panel[U]) emailVerificationRoutes(signedIn *routing.Router) *routing.Router {
	if !p.account.emailVerification {
		return signedIn
	}
	signedIn.Get("/verify-email", p.showEmailVerificationPrompt).Name("verification.notice")
	signedIn.Post("/verify-email", p.resendVerificationLink).Name("verification.send")

	return signedIn.Middleware(web.MiddlewareFunc(p.requireVerifiedEmail))
}

// requireVerifiedEmail keeps a user who hasn't verified their email address
// on the panel's prompt. A GET that isn't a prefetch is kept as the page to
// return to once the address is verified, and a request that expects JSON
// gets a 403.
func (p *Panel[U]) requireVerifiedEmail(r *web.Request, next web.Next) *web.Response {
	if user := auth.User[U](r); user == nil || isVerified(user) {
		// A profile's save that kept the address verified needs no link.
		if r.HasSession() && r.Session().Has(sendLinkKey) {
			r.Session().Forget(sendLinkKey)
		}
		return next(r)
	}
	if r.ExpectsJSON() {
		return web.Fail(&web.Error{Status: http.StatusForbidden, Message: p.trans(r, "auth.email_verification.unverified", nil)})
	}
	if r.Method == http.MethodGet && !r.IsPrefetch() && r.HasSession() {
		r.Session().Put(p.intendedKey(), r.FullURL())
	}

	return web.Redirect(p.emailVerificationURL(r))
}

// showEmailVerificationPrompt answers the prompt to verify the user's email
// address, GET {panel}/verify-email. A verified user goes on to the page
// they asked for. After a save of the profile, it sends a link first.
func (p *Panel[U]) showEmailVerificationPrompt(r *web.Request) *web.Response {
	user := auth.User[U](r)
	if isVerified(user) {
		return p.redirectIntended(r)
	}
	if send, _ := r.Session().Pull[bool](sendLinkKey); send {
		if err := p.sendVerificationLink(r, user); err != nil {
			return web.Fail(err)
		}
		return web.Redirect(p.emailVerificationURL(r))
	}
	verifiable, _ := any(*user).(auth.MustVerifyEmail)

	return render(pageEmailVerificationPrompt, schema.AuthEmailVerificationPromptProps{Email: verifiable.EmailForVerification()}, nil)
}

// resendVerificationLink emails the user a new link, POST
// {panel}/verify-email, twice a minute at most. A verified user goes on to
// the page they asked for.
func (p *Panel[U]) resendVerificationLink(r *web.Request) *web.Response {
	user := auth.User[U](r)
	if isVerified(user) {
		return p.redirectIntended(r)
	}
	if _, err := rate.Attempt(r, "halogen.verification:"+p.path+"|"+(*user).AuthIdentifier(), verificationLimit); err != nil {
		if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
			p.throttledToast(r, tooMany)
		}
		return web.Fail(err)
	}
	if err := p.sendVerificationLink(r, user); err != nil {
		return web.Fail(err)
	}

	return web.Back()
}

// sendVerificationLink queues Laravel for Go's verification email to user,
// and tells them it went.
func (p *Panel[U]) sendVerificationLink(r *web.Request, user *U) error {
	verifiable, _ := any(*user).(auth.MustVerifyEmail)
	recipient, _ := any(user).(mail.Recipient)
	err := auth.SendVerificationLinkWith(r, &verifiable, func(ctx context.Context, _ *auth.MustVerifyEmail, link string) error {
		return mail.To(recipient).Queue(ctx, auth.VerificationEmail{URL: link})
	})
	if err != nil {
		return err
	}
	NewNotification(p.trans(r, "auth.email_verification.sent", nil)).Status(schema.StatusSuccess).send(r)

	return nil
}

// askVerificationLink asks the prompt to send a link as it shows, after a
// save of the profile, in a panel that verifies email addresses.
func (p *Panel[U]) askVerificationLink(r *web.Request) {
	if p.account.emailVerification && r.HasSession() {
		r.Session().Put(sendLinkKey, true)
	}
}

// redirectIntended sends the user to the page they asked for before the
// panel stopped them, or else to the panel.
func (p *Panel[U]) redirectIntended(r *web.Request) *web.Response {
	target := urls.To(r, p.path)
	if intended, ok := r.Session().Pull[string](p.intendedKey()); ok && intended != "" {
		target = intended
	}

	return web.Redirect(target)
}

// emailVerificationURL returns the prompt's URL.
func (p *Panel[U]) emailVerificationURL(ctx context.Context) string {
	return p.ownURL(ctx, p.path+"/verify-email")
}

// mayUsePanel returns whether the panel's checks past its access ability
// let user in: with EmailVerification, a verified address.
func (p *Panel[U]) mayUsePanel(user *U) bool {
	return !p.account.emailVerification || isVerified(user)
}

// isVerified returns whether user verified their email address, or has
// none to verify.
func isVerified[U any](user *U) bool {
	verifiable, ok := any(*user).(auth.MustVerifyEmail)

	return !ok || verifiable.HasVerifiedEmail()
}
