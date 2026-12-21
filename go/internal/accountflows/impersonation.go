package accountflows

import (
	"context"
	"fmt"
	"net/http"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/event"
	"go.laravel.com/inertia"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// ImpersonationBanner returns the link back to the original account for the
// user whom an impersonation acts as, or nil.
func (a *Accounts) ImpersonationBanner(r *web.Request) *schema.Impersonation {
	if !r.HasSession() {
		return nil
	}
	state, ok := r.Session().Value[accountsession.Impersonation](accountsession.ImpersonatorKey)
	if !ok || state.Target != auth.ID(r) {
		return nil
	}

	return &schema.Impersonation{StopURL: urls.To(r, strings.TrimSuffix(state.Panel, "/")+"/impersonation")}
}

// CheckImpersonation refuses an ImpersonateAction that owner offers in a
// panel without Impersonation, by the action's type, whatever its name.
func (a *Accounts) CheckImpersonation(owner string, action *bind.Action) []error {
	if !a.Impersonation && action.Impersonates {
		return []error{fmt.Errorf("halogen: %s offers ImpersonateAction: enable Impersonation on the panel", owner)}
	}

	return nil
}

func (a *Accounts) authorizeSwitch(ctx context.Context, target auth.Authenticatable) error {
	actor := a.users.Current(ctx)
	scope := accountsession.From(ctx)
	if actor == nil || scope == nil || scope.Request.Session().Has(accountsession.ImpersonatorKey) || !actor.(accounts.HasImpersonation).CanImpersonate() {
		return auth.Deny(a.services.Trans(ctx, "auth.impersonation.denied", nil))
	}
	eligible := !target.(accounts.HasImpersonation).CanImpersonate()
	if policy, ok := target.(interface{ CanBeImpersonated() bool }); ok {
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
	if err := a.loginQuietly(r, target); err != nil {
		return web.Fail(err)
	}
	state := accountsession.Impersonation{Panel: panel, Actor: actor, Target: target.AuthIdentifier()}
	r.Session().Put(accountsession.ImpersonatorKey, state)
	Pass(r, target)
	inertia.ClearHistory(r)
	dispatch(r, accounts.ImpersonationStarted{Panel: panel, Actor: actor, Impersonated: state.Target, IP: r.IP()})

	return web.Redirect(urls.To(r, panel))
}

// Neither the impersonated user nor the one who comes back logged in, so a listener of Laravel's LoggedIn hears neither.
func (a *Accounts) loginQuietly(r *web.Request, user auth.Authenticatable) error {
	return a.users.Login(r.WithContext(event.Muted(r.Context())), user, false)
}

func (a *Accounts) stop(r *web.Request) *web.Response {
	panel := a.services.Path
	state, ok := r.Session().Value[accountsession.Impersonation](accountsession.ImpersonatorKey)
	if !ok || state.Panel != panel || state.Target != auth.ID(r) {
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
	Pass(r, actor)
	inertia.ClearHistory(r)
	dispatch(r, accounts.ImpersonationStopped{Panel: panel, Actor: state.Actor, Impersonated: state.Target})
	a.notify(r, a.services.Trans(r, "auth.impersonation.stopped", nil), schema.StatusSuccess, false)

	return web.Redirect(urls.To(r, panel))
}
