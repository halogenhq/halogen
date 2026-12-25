package accountflows

import (
	"context"
	"net/url"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/mail"
	"go.laravel.com/rate"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/turn"
	"halogenhq.dev/halogen/schema"
)

func (a *Accounts) requestChange(r *web.Request, user accounts.HasEmailChangeVerification, email string) error {
	panel := a.services.Path
	id, old := user.AuthIdentifier(), user.EmailForVerification()
	if _, err := rate.Attempt(r, "halogen.email_change.request:"+panel+"|"+id, rate.PerMinute(2)); err != nil {
		return err
	}
	link := func(kind, to, from string, lifetime time.Duration) (string, error) {
		return urls.TemporarySignedURL(r, panel+"/email-change/"+kind, lifetime, url.Values{"user": {id}, "email": {to}, "from": {from}})
	}
	verify, err := link("verify", email, old, time.Hour)
	if err != nil {
		return err
	}
	revert, err := link("revert", old, email, 24*time.Hour)
	if err != nil {
		return err
	}
	locale := a.services.ReaderLocale(r, user)
	if err := mail.To(mail.Addr(email)).Locale(locale).Queue(r, accounts.EmailChangeVerification{URL: verify, Email: email}); err != nil {
		return err
	}
	if err := mail.To(user).Locale(locale).Queue(r, accounts.EmailChangeNotice{URL: revert, Email: email}); err != nil {
		return err
	}
	dispatch(r, accounts.EmailChangeRequested{Panel: panel, Actor: id, IP: r.IP()})
	a.notify(r, a.services.Trans(r, "auth.email_change.sent", map[string]string{"email": email}), schema.StatusInfo, false)

	return nil
}

func (a *Accounts) verifyChange(r *web.Request) *web.Response { return a.applyChange(r, false) }
func (a *Accounts) revertChange(r *web.Request) *web.Response { return a.applyChange(r, true) }

func (a *Accounts) applyChange(r *web.Request, revert bool) *web.Response {
	if !r.HasValidSignature() {
		return web.Abort(403)
	}
	panel := a.services.Path
	query := r.URL.Query()
	id, email, from := query.Get("user"), query.Get("email"), query.Get("from")
	if id == "" || email == "" || from == "" || !revert && id != auth.ID(r) {
		return web.Abort(403)
	}
	if err := limitLink(r, "halogen.email_change", panel, id); err != nil {
		return web.Fail(err)
	}
	target, key, blocked := panel, "verified", email
	if revert {
		target, key, blocked = a.services.Login, "reverted", from
	}
	expired := false
	err := turn.Run(r, names.CacheKey("halogen.email_change.lock", panel, id), 10*time.Second, 10*time.Second, func(ctx context.Context) error {
		found, err := a.users.Find(ctx, id)
		if err != nil {
			return err
		}
		if found == nil {
			return web.Errorf(404, "Not Found")
		}
		user := found.(accounts.HasEmailChangeVerification)
		old := user.EmailForVerification()
		if old != from && (!revert || old != email) {
			expired = true
			return nil
		}
		block := names.CacheKey("halogen.email_change.blocked", panel, id, strings.ToLower(blocked))
		if revert {
			if err := cache.Put(ctx, block, true, time.Hour); err != nil {
				return err
			}
		} else {
			denied, err := cache.Has(ctx, block)
			if err != nil || denied {
				expired = denied
				return err
			}
		}
		if old == email {
			return nil
		}
		return user.ChangeEmail(ctx, email)
	})
	if err != nil {
		return web.Fail(err)
	}
	if expired {
		a.notify(r, a.services.Trans(r, "auth.email_change.expired", nil), schema.StatusDanger, false)
	} else {
		if revert {
			dispatch(r, accounts.EmailChangeReverted{Panel: panel, Actor: id, IP: r.IP()})
		} else {
			dispatch(r, accounts.EmailChanged{Panel: panel, Actor: id, IP: r.IP()})
		}
		a.notify(r, a.services.Trans(r, "auth.email_change."+key, map[string]string{"email": email}), schema.StatusSuccess, revert)
	}

	return web.Redirect(urls.To(r, target))
}
