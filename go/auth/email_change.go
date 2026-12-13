package auth

import (
	"context"
	"errors"
	"net/url"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/mail"
	"go.laravel.com/rate"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// HasEmailChangeVerification saves an address as verified when its link passes.
type HasEmailChangeVerification interface {
	auth.MustVerifyEmail
	mail.Recipient
	ChangeEmail(context.Context, string) error
}

// EmailChangeVerification enables signed verification and revert links for the profile.
func (a *Accounts[U, P]) EmailChangeVerification() P { a.changeEmail = true; return a.panel }

// EmailChangeRequested records the pair of messages sent to the user.
type EmailChangeRequested struct{ Panel, Actor string }

// EmailChanged records acceptance of a replacement address.
type EmailChanged struct{ Panel, Actor, IP string }

// EmailChangeReverted records a cancelled or reversed change.
type EmailChangeReverted struct{ Panel, Actor, IP string }

// EmailChangeLink asks the proposed recipient to verify the replacement address.
type EmailChangeLink struct{ URL, Email string }

// Build returns the verification message.
func (link EmailChangeLink) Build() mail.Message {
	return mail.Message{Subject: "Verify your new email address", Text: "Verify " + link.Email + " within 60 minutes by opening this link:\n" + link.URL}
}

// EmailChangeNotice lets the original recipient cancel or undo a change.
type EmailChangeNotice struct{ URL, Email string }

// Build returns the security notice.
func (notice EmailChangeNotice) Build() mail.Message {
	return mail.Message{Subject: "Your email address is changing", Text: "A change to " + notice.Email + " was requested. Keep your original address by opening this link within 24 hours:\n" + notice.URL}
}

// RequestEmailChange keeps the current address until the user follows the proposed address's link.
func RequestEmailChange(ctx context.Context, user HasEmailChangeVerification, email string) error {
	current, _ := ctx.Value(requestKey{}).(*accountRequest)
	if current == nil || current.change == nil {
		return errors.New("halogen: RequestEmailChange needs the panel's EmailChangeVerification")
	}
	if user.AuthIdentifier() != auth.ID(ctx) {
		return auth.Deny("Only the signed-in user can change their address.")
	}
	return current.change(current.request.WithContext(ctx), user, email)
}

func (a *Accounts[U, P]) requestChange(r *web.Request, user HasEmailChangeVerification, email string) error {
	id, old := user.AuthIdentifier(), user.EmailForVerification()
	if _, err := rate.Attempt(r, "halogen.email_change.request:"+a.Path+"|"+id, rate.PerMinute(2)); err != nil {
		return err
	}
	link := func(kind, to, from string, lifetime time.Duration) (string, error) {
		return urls.TemporarySignedURL(r, a.Path+"/email-change/"+kind, lifetime, url.Values{"user": {id}, "email": {to}, "from": {from}})
	}
	verify, err := link("verify", email, old, time.Hour)
	if err != nil {
		return err
	}
	revert, err := link("revert", old, email, 24*time.Hour)
	if err != nil {
		return err
	}
	if err := mail.To(mail.Addr(email)).Queue(r, EmailChangeLink{verify, email}); err != nil {
		return err
	}
	if err := mail.To(user).Queue(r, EmailChangeNotice{revert, email}); err != nil {
		return err
	}
	dispatch(r, EmailChangeRequested{a.Path, id})
	a.notify(r, a.Trans(r, "auth.email_change.sent", map[string]string{"email": email}), schema.StatusInfo, false)
	return nil
}

func (a *Accounts[U, P]) verifyChange(r *web.Request) *web.Response { return a.applyChange(r, false) }
func (a *Accounts[U, P]) revertChange(r *web.Request) *web.Response { return a.applyChange(r, true) }

func (a *Accounts[U, P]) applyChange(r *web.Request, revert bool) *web.Response {
	if !r.HasValidSignature() {
		return web.Abort(403)
	}
	query := r.URL.Query()
	id, email, from := query.Get("user"), query.Get("email"), query.Get("from")
	if id == "" || email == "" || from == "" || !revert && id != auth.ID(r) {
		return web.Abort(403)
	}
	if err := limitLink(r, "halogen.email_change", a.Path, id); err != nil {
		return web.Fail(err)
	}
	target, key, blocked := a.Path, "verified", email
	if revert {
		target, key, blocked = a.Login, "reverted", from
	}
	expired := false
	err := cache.Lock("halogen.email_change.lock:"+a.Path+"|"+id, 10*time.Second).BlockRun(r, 10*time.Second, func(ctx context.Context) error {
		found, err := (auth.ModelUsers[U]{}).Find(ctx, id)
		if err != nil {
			return err
		}
		if found == nil {
			return web.Errorf(404, "Not Found")
		}
		user := any(found).(HasEmailChangeVerification)
		old := user.EmailForVerification()
		if old != from && (!revert || old != email) {
			expired = true
			return nil
		}
		block := "halogen.email_change.blocked:" + a.Path + "|" + id + "|" + strings.ToLower(blocked)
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
		a.notify(r, a.Trans(r, "auth.email_change.expired", nil), schema.StatusDanger, false)
	} else {
		if revert {
			dispatch(r, EmailChangeReverted{a.Path, id, r.IP()})
		} else {
			dispatch(r, EmailChanged{a.Path, id, r.IP()})
		}
		a.notify(r, a.Trans(r, "auth.email_change."+key, map[string]string{"email": email}), schema.StatusSuccess, revert)
	}
	return web.Redirect(urls.To(r, target))
}

func limitLink(r *web.Request, scope, panel, id string) error {
	for _, key := range []string{scope + ".ip:" + panel + "|" + r.IP(), scope + ":" + panel + "|" + id} {
		if _, err := rate.Attempt(r, key, rate.PerMinute(6)); err != nil {
			return err
		}
	}
	return nil
}
