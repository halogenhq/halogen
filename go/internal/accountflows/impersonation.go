package accountflows

import (
	"context"
	"fmt"
	"net/http"
	"reflect"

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
func (a *Accounts[U]) ImpersonationBanner(r *web.Request) *schema.Impersonation {
	if !r.HasSession() {
		return nil
	}
	state, ok := r.Session().Value[accountsession.Impersonation](accountsession.ImpersonatorKey)
	if !ok || state.Target != auth.ID(r) {
		return nil
	}

	return &schema.Impersonation{StopURL: urls.To(r, state.Panel+"/impersonation")}
}

// CheckImpersonation refuses an ImpersonateAction that owner offers in a
// panel without Impersonation, by the action's type, whatever its name.
func (a *Accounts[U]) CheckImpersonation(owner string, action *bind.Action) []error {
	if !a.Impersonation && action.Type == reflect.TypeFor[accounts.ImpersonateAction[U]]() {
		return []error{fmt.Errorf("halogen: %s offers ImpersonateAction: enable Impersonation on the panel", owner)}
	}

	return nil
}

func (a *Accounts[U]) authorizeSwitch(ctx context.Context, target *U) error {
	actor := auth.User[U](ctx)
	scope := accountsession.From(ctx)
	if actor == nil || scope == nil || scope.Request.Session().Has(accountsession.ImpersonatorKey) || !any(actor).(accounts.HasImpersonation).CanImpersonate() {
		return auth.Deny(a.services.Trans(ctx, "auth.impersonation.denied", nil))
	}
	eligible := !any(target).(accounts.HasImpersonation).CanImpersonate()
	if policy, ok := any(target).(interface{ CanBeImpersonated() bool }); ok {
		eligible = policy.CanBeImpersonated()
	}
	if !eligible || (*actor).AuthIdentifier() == (*target).AuthIdentifier() {
		return auth.Deny(a.services.Trans(ctx, "auth.impersonation.protected", nil))
	}
	allowed, err := auth.Can(auth.WithUser(ctx, target), a.services.Access())
	if err != nil {
		return err
	}
	if !allowed {
		return auth.Deny(a.services.Trans(ctx, "auth.impersonation.no_access", nil))
	}

	return nil
}

// A constraint on the route would answer the panel's other unknown pages before its middleware, with no error page.
func (a *Accounts[U]) start(r *web.Request) *web.Response {
	if r.PathValue("impersonation") != "impersonation" {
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
	target, err := (auth.ModelUsers[U]{}).Find(r, r.PathValue("user"))
	if err != nil {
		return web.Fail(err)
	}
	if target == nil {
		return web.Abort(404)
	}
	if err := a.authorizeSwitch(r, target); err != nil {
		return web.Fail(err)
	}
	if err := loginQuietly(r, target); err != nil {
		return web.Fail(err)
	}
	state := accountsession.Impersonation{Panel: panel, Actor: actor, Target: (*target).AuthIdentifier()}
	r.Session().Put(accountsession.ImpersonatorKey, state)
	Pass(r, *target)
	inertia.ClearHistory(r)
	dispatch(r, accounts.ImpersonationStarted{Panel: panel, Actor: actor, Impersonated: state.Target, IP: r.IP()})

	return web.Redirect(urls.To(r, panel))
}

// Neither the impersonated user nor the one who comes back logged in, so a listener of Laravel's LoggedIn hears neither.
func loginQuietly[U auth.Authenticatable](r *web.Request, user *U) error {
	return auth.Login(r.WithContext(event.Muted(r.Context())), user, false)
}

func (a *Accounts[U]) stop(r *web.Request) *web.Response {
	panel := a.services.Path
	state, ok := r.Session().Value[accountsession.Impersonation](accountsession.ImpersonatorKey)
	if !ok || state.Panel != panel || state.Target != auth.ID(r) {
		return web.Abort(404)
	}
	actor, err := (auth.ModelUsers[U]{}).Find(r, state.Actor)
	if err != nil {
		return web.Fail(err)
	}
	if actor == nil {
		return web.Abort(404)
	}
	if err := loginQuietly(r, actor); err != nil {
		return web.Fail(err)
	}
	r.Session().Forget(accountsession.ImpersonatorKey)
	Pass(r, *actor)
	inertia.ClearHistory(r)
	dispatch(r, accounts.ImpersonationStopped{Panel: panel, Actor: state.Actor, Impersonated: state.Target})
	a.notify(r, a.services.Trans(r, "auth.impersonation.stopped", nil), schema.StatusSuccess, false)

	return web.Redirect(urls.To(r, panel))
}
