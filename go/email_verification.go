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

	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/panelsession"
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
// link is Laravel Go's auth.VerificationEmail to the application's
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
	p.engine.account.emailVerification = true

	return p
}

func (p *panel) emailVerificationProblems() []error {
	if !p.account.emailVerification {
		return nil
	}
	user := p.users.Type().Name()
	var problems []error
	// A value receiver, since Laravel verifies a U.
	if !p.users.Type().Implements(reflect.TypeFor[auth.MustVerifyEmail]()) {
		problems = append(problems, fmt.Errorf("halogen: the %s panel verifies email addresses, but %s isn't an auth.MustVerifyEmail: give it HasVerifiedEmail and EmailForVerification methods with value receivers", p.id, user))
	}
	if _, ok := p.users.New().(mail.Recipient); !ok {
		problems = append(problems, fmt.Errorf("halogen: the %s panel verifies email addresses by email, but %s isn't a mail.Recipient: give it a MailAddress method", p.id, user))
	}

	return problems
}

func (p *panel) emailVerificationRoutes(signedIn *routing.Router) *routing.Router {
	if !p.account.emailVerification {
		return signedIn
	}
	signedIn.Get("/verify-email", p.showEmailVerificationPrompt).Name("verification.notice")
	signedIn.Post("/verify-email", p.resendVerificationLink).Name("verification.send")

	return signedIn.Middleware(web.MiddlewareFunc(p.requireVerifiedEmail))
}

func (p *panel) requireVerifiedEmail(r *web.Request, next web.Next) *web.Response {
	if user := p.users.Current(r); user == nil || isVerified(user) {
		// A profile's save that kept the address verified needs no link.
		if r.HasSession() && !panelsession.IsReadOnly(r) && r.Session().Has(sendLinkKey) {
			r.Session().Forget(sendLinkKey)
		}
		return next(r)
	}
	if r.ExpectsJSON() {
		return web.Fail(&web.Error{Status: http.StatusForbidden, Message: p.trans(r, "auth.email_verification.unverified", nil)})
	}

	return panelsession.Detour(r, p.intendedKey(), web.Redirect(p.emailVerificationURL(r)))
}

func (p *panel) showEmailVerificationPrompt(r *web.Request) *web.Response {
	user := p.users.Current(r)
	if isVerified(user) {
		return p.redirectIntended(r)
	}
	if send, _ := r.Session().Pull[bool](sendLinkKey); send {
		if err := p.sendVerificationLink(r, user); err != nil {
			return web.Fail(err)
		}
		return web.Redirect(p.emailVerificationURL(r))
	}
	verifiable, _ := user.(auth.MustVerifyEmail)

	return pages.RenderInBrowser(r, pages.AuthEmailVerificationPrompt{Email: verifiable.EmailForVerification()})
}

func (p *panel) resendVerificationLink(r *web.Request) *web.Response {
	user := p.users.Current(r)
	if isVerified(user) {
		return p.redirectIntended(r)
	}
	if _, err := rate.Attempt(r, "halogen.verification:"+p.path+"|"+user.AuthIdentifier(), verificationLimit); err != nil {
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

func (p *panel) sendVerificationLink(r *web.Request, user auth.Authenticatable) error {
	verifiable, _ := user.(auth.MustVerifyEmail)
	recipient, _ := user.(mail.Recipient)
	err := auth.SendVerificationLinkWith(r, &verifiable, func(ctx context.Context, _ *auth.MustVerifyEmail, link string) error {
		return mail.To(recipient).Locale(readerLocale(ctx, user)).Queue(ctx, auth.VerificationEmail{URL: link})
	})
	if err != nil {
		return err
	}
	NewNotification(p.trans(r, "auth.email_verification.sent", nil)).Status(schema.StatusSuccess).send(r)

	return nil
}

func (p *panel) askVerificationLink(r *web.Request) {
	if p.account.emailVerification && r.HasSession() {
		r.Session().Put(sendLinkKey, true)
	}
}

func (p *panel) redirectIntended(r *web.Request) *web.Response {
	target := urls.To(r, p.path)
	if intended, ok := r.Session().Pull[string](p.intendedKey()); ok && intended != "" {
		target = intended
	}

	return web.Redirect(target)
}

func (p *panel) emailVerificationURL(ctx context.Context) string {
	return p.ownURL(ctx, p.basePath()+"/verify-email")
}

func (p *panel) mayUsePanel(user auth.Authenticatable) bool {
	return !p.account.emailVerification || isVerified(user)
}

// A user type without an address to verify counts as verified.
func isVerified(user auth.Authenticatable) bool {
	verifiable, ok := user.(auth.MustVerifyEmail)

	return !ok || verifiable.HasVerifiedEmail()
}
