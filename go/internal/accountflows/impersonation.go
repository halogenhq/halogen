package accountflows

import (
	"context"
	"fmt"
	"net/http"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/event"
	"go.laravel.com/inertia"
	"go.laravel.com/log"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// OriginKey is the log context's key of a request's halogen.Origin.
const OriginKey = "halogen.origin"

// ImpersonationBanner returns the link back to the original account for the
// user whom an impersonation acts as, or nil.
func (a *Accounts) ImpersonationBanner(r *web.Request) *schema.Impersonation {
	state, ok := impersonation(r)
	if !ok {
		return nil
	}

	return &schema.Impersonation{StopURL: urls.To(r, strings.TrimSuffix(state.Panel, "/")+"/impersonation")}
}

type withoutImpersonation struct{}

// WithoutImpersonation returns ctx for a panel whose users the host's own
// guard logs in, which has no impersonation.
func WithoutImpersonation(ctx context.Context) context.Context {
	return context.WithValue(ctx, withoutImpersonation{}, true)
}

// impersonation returns the one that the session's user is in.
func impersonation(r *web.Request) (accountsession.Impersonation, bool) {
	if !IsImpersonated(r) {
		return accountsession.Impersonation{}, false
	}
	state, ok := r.Session().Value[accountsession.Impersonation](accountsession.ImpersonatorKey)

	return state, ok && state.Target == auth.ID(r)
}

// AtTheKeyboard returns the ID of the one who acts as another, or of the
// user themselves.
func AtTheKeyboard(r *web.Request) string {
	if state, ok := impersonation(r); ok {
		return state.Actor
	}

	return auth.ID(r)
}

// IsImpersonated reports whether the session holds an impersonation.
func IsImpersonated(r *web.Request) bool {
	return r.HasSession() && r.Context().Value(withoutImpersonation{}) == nil && r.Session().Has(accountsession.ImpersonatorKey)
}

// CheckImpersonator ends the session of an impersonation whose original user
// changed their password, may no longer impersonate or may no longer enter
// the panel that they started it from. It runs right after the guard, so the
// request goes on as a guest's.
func (a *Accounts) CheckImpersonator(r *web.Request) error {
	state, ok := impersonation(r)
	if !ok {
		return nil
	}
	stands, err := a.standsFor(r, state)
	if err != nil || stands {
		return err
	}

	return a.endSession(r, state)
}

func (a *Accounts) standsFor(r *web.Request, state accountsession.Impersonation) (bool, error) {
	actor := accountsession.ImpersonatorOf(r)
	if actor == nil {
		var err error
		if actor, err = a.users.Find(r, state.Actor); err != nil || actor == nil {
			return false, err
		}
	}
	if can, ok := actor.(accounts.HasImpersonation); !ok || !can.CanImpersonate() {
		return false, nil
	}
	if same, err := state.IsStillBy(r, actor); err != nil || !same {
		return false, err
	}

	return a.services.Impersonates(a.users.With(r, actor), state.Panel)
}

// The user's other devices stay logged in: it's the impersonator whom this one belongs to.
func (a *Accounts) endSession(r *web.Request, state accountsession.Impersonation) error {
	if err := auth.LogoutCurrentDevice(r.WithContext(event.Muted(r.Context()))); err != nil {
		return err
	}
	inertia.ClearHistory(r)
	dispatch(r, accounts.ImpersonationStopped{Panel: state.Panel, Actor: state.Actor, Impersonated: state.Target, IP: r.IP()})

	return nil
}

// CheckImpersonation refuses an ImpersonateAction that owner offers in a
// panel without Impersonation, by the action's type, whatever its name.
func (a *Accounts) CheckImpersonation(owner string, action *bind.Action) []error {
	if !a.Impersonation && action.Impersonates {
		return []error{fmt.Errorf("halogen: %s offers ImpersonateAction: enable Impersonation on the panel", owner)}
	}

	return nil
}

type impersonable interface{ CanBeImpersonated() bool }

func (a *Accounts) authorizeSwitch(ctx context.Context, target auth.Authenticatable) error {
	actor := a.users.Current(ctx)
	scope := accountsession.From(ctx)
	if actor == nil || scope == nil || scope.Request.Session().Has(accountsession.ImpersonatorKey) || !actor.(accounts.HasImpersonation).CanImpersonate() {
		return auth.Deny(a.services.Trans(ctx, "auth.impersonation.denied", nil))
	}
	eligible := !target.(accounts.HasImpersonation).CanImpersonate()
	if policy, ok := target.(impersonable); ok {
		eligible = policy.CanBeImpersonated()
	}
	if !eligible || actor.AuthIdentifier() == target.AuthIdentifier() {
		return auth.Deny(a.services.Trans(ctx, "auth.impersonation.protected", nil))
	}
	allowed, err := a.services.Access.Allows(a.users.With(ctx, target))
	if err != nil {
		return err
	}
	if !allowed {
		return auth.Deny(a.services.Trans(ctx, "auth.impersonation.no_access", nil))
	}

	return nil
}

// CaughtPage returns the first of the two segments of a page that the
// impersonation link's route, /{impersonation}/{user}, answers with a 404
// since no other route takes it, or "" for any other request.
func CaughtPage(r *web.Request) string {
	if segment := r.PathValue("impersonation"); segment != "impersonation" {
		return segment
	}

	return ""
}

// A constraint on the route would answer the panel's other unknown pages before its middleware, with no error page.
func (a *Accounts) start(r *web.Request) *web.Response {
	if CaughtPage(r) != "" {
		return web.Abort(http.StatusNotFound)
	}
	if !r.HasValidSignature() {
		return web.Abort(http.StatusForbidden)
	}
	panel := a.services.Path
	actor := auth.ID(r)
	if err := limitLink(r, "halogen.impersonation", panel, actor); err != nil {
		return web.Fail(err)
	}
	// The action signed the link for the user who ran it.
	if r.URL.Query().Get("by") != actor {
		return web.Abort(http.StatusForbidden)
	}
	target, err := a.users.Find(r, r.PathValue("user"))
	if err != nil {
		return web.Fail(err)
	}
	if target == nil {
		return web.Abort(404)
	}
	if err := a.authorizeSwitch(r, target); err != nil {
		return web.Fail(err)
	}
	impersonator := a.users.Current(r)
	state := accountsession.Impersonation{Panel: panel, Actor: actor, Target: target.AuthIdentifier(), Passed: HasPassed(r, panel, impersonator)}
	if state.Fingerprint, err = accountsession.Fingerprint(r, impersonator); err != nil {
		return web.Fail(err)
	}
	if err := a.loginQuietly(r, target); err != nil {
		return web.Fail(err)
	}
	r.Session().Put(accountsession.ImpersonatorKey, state)
	accountsession.PutTold(r.Session(), impersonator, actor)
	a.carry(r, state.Passed, target)
	inertia.ClearHistory(r)
	dispatch(r, accounts.ImpersonationStarted{Panel: panel, Actor: actor, Impersonated: state.Target, IP: r.IP()})

	return web.Redirect(urls.To(r, panel))
}

// carry keeps the second factor that the impersonator passed, and no other.
func (a *Accounts) carry(r *web.Request, passed bool, user auth.Authenticatable) {
	ForgetPassed(r, user)
	if passed {
		Pass(r, user)
	}
}

// Neither the impersonated user nor the one who comes back logged in, so a listener of Laravel's LoggedIn hears neither.
func (a *Accounts) loginQuietly(r *web.Request, user auth.Authenticatable) error {
	return a.users.Login(r.WithContext(event.Muted(r.Context())), user, false)
}

func (a *Accounts) stop(r *web.Request) *web.Response {
	panel := a.services.Path
	state, ok := impersonation(r)
	if !ok || state.Panel != panel {
		return web.Abort(404)
	}
	actor, err := a.users.Find(r, state.Actor)
	if err != nil {
		return web.Fail(err)
	}
	if actor == nil {
		return web.Abort(404)
	}
	if err := a.loginQuietly(r, actor); err != nil {
		return web.Fail(err)
	}
	r.Session().Forget(accountsession.ImpersonatorKey)
	a.carry(r, state.Passed, actor)
	inertia.ClearHistory(r)
	// The request began as the other user's.
	r = r.WithContext(log.WithoutHidden(r.Context(), OriginKey))
	dispatch(r, accounts.ImpersonationStopped{Panel: panel, Actor: state.Actor, Impersonated: state.Target, IP: r.IP()})
	a.notify(r, a.services.Trans(r, "auth.impersonation.stopped", nil), schema.StatusSuccess, false)

	return web.Redirect(urls.To(r, panel))
}
