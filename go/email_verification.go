package halogen

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/mail"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// A save of the profile puts it, since the save may have changed the address.
const sendLinkKey = "halogen.verification.send_link"

// A minute, as Filament's EmailVerificationPrompt allows.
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

func (p *Panel[U]) emailVerificationRoutes(signedIn *routing.Router) *routing.Router {
	if !p.account.emailVerification {
		return signedIn
	}
	signedIn.Get("/verify-email", p.showEmailVerificationPrompt).Name("verification.notice")
	signedIn.Post("/verify-email", p.resendVerificationLink).Name("verification.send")

	return signedIn.Middleware(web.MiddlewareFunc(p.requireVerifiedEmail))
}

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

	return inertia.RenderPage(pages.AuthEmailVerificationPrompt{Email: verifiable.EmailForVerification()})
}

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

func (p *Panel[U]) askVerificationLink(r *web.Request) {
	if p.account.emailVerification && r.HasSession() {
		r.Session().Put(sendLinkKey, true)
	}
}

func (p *Panel[U]) redirectIntended(r *web.Request) *web.Response {
	target := urls.To(r, p.path)
	if intended, ok := r.Session().Pull[string](p.intendedKey()); ok && intended != "" {
		target = intended
	}

	return web.Redirect(target)
}

func (p *Panel[U]) emailVerificationURL(ctx context.Context) string {
	return p.ownURL(ctx, p.path+"/verify-email")
}

func (p *Panel[U]) mayUsePanel(user *U) bool {
	return !p.account.emailVerification || isVerified(user)
}

// A user type without an address to verify counts as verified.
func isVerified[U any](user *U) bool {
	verifiable, ok := any(*user).(auth.MustVerifyEmail)

	return !ok || verifiable.HasVerifiedEmail()
}
