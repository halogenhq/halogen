package auth

import (
	"context"
	"errors"
	"fmt"
	"net/url"
	"reflect"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// HasImpersonation decides who can act as another user. Such users are protected by default.
type HasImpersonation interface{ CanImpersonate() bool }

// Impersonation enables the signed start link and the banner's stop action.
func (a *Accounts[U, P]) Impersonation() P { a.impersonation = true; return a.panel }

// ImpersonationStarted records who switched accounts and whose panel they opened.
type ImpersonationStarted struct{ Panel, Actor, Impersonated, IP string }

// ImpersonationStopped records the return to the original account.
type ImpersonationStopped struct{ Panel, Actor, Impersonated string }

// ImpersonationBanner gives the current target the link back to the original account.
func (a *Accounts[U, P]) ImpersonationBanner(r *web.Request) *schema.Impersonation {
	if !r.HasSession() {
		return nil
	}
	state, ok := r.Session().Value[accountsession.Impersonation](accountsession.ImpersonatorKey)
	if !ok || state.Target != auth.ID(r) {
		return nil
	}
	return &schema.Impersonation{StopURL: urls.To(r, state.Panel+"/impersonation")}
}

// ImpersonateAction opens the panel as a user of its staff resource.
type ImpersonateAction[U auth.Authenticatable] struct{}

// NewImpersonateAction returns the built-in action on a user record.
func NewImpersonateAction[U auth.Authenticatable]() *ImpersonateAction[U] {
	return &ImpersonateAction[U]{}
}

// CheckImpersonation reports a misplaced action by its type, independent of the wire name.
func (a *Accounts[U, P]) CheckImpersonation(owner string, action *bind.Action) []error {
	if !a.impersonation && action.Type == reflect.TypeFor[ImpersonateAction[U]]() {
		return []error{fmt.Errorf("halogen: %s offers ImpersonateAction: enable Impersonation on the panel", owner)}
	}
	return nil
}

// BindAction binds the signed handoff to the panel's own user type.
func (*ImpersonateAction[U]) BindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	if target.User != reflect.TypeFor[U]() || target.Model != target.User {
		return bind.ActionItem{}, errors.New("halogen: ImpersonateAction belongs on the panel's user resource")
	}
	action := &bind.Action{Type: reflect.TypeFor[ImpersonateAction[U]](), Kind: bind.ActionRecord, Schema: schema.Action{Name: "impersonate", Label: "Impersonate", Icon: "venetian-mask"}}
	action.Prepare = func(*web.Request) (any, error) { return nil, nil }
	action.Authorize = func(ctx context.Context, record any) error {
		if !auth.Check(ctx) {
			return auth.DenyAsNotFound()
		}
		current := ctx.Value(requestKey{}).(*accountRequest)
		return current.accounts.(*AccountRoutes[U]).authorizeSwitch(ctx, record.(*U))
	}
	action.Handle = func(ctx context.Context, record, _ any) (*bind.Result, error) {
		current := ctx.Value(requestKey{}).(*accountRequest)
		path := current.accounts.(*AccountRoutes[U]).Path
		link, err := urls.TemporarySignedURL(ctx, path+"/impersonation/"+url.PathEscape((*record.(*U)).AuthIdentifier()), time.Minute, nil)
		if err != nil {
			return nil, err
		}
		return &bind.Result{Redirect: link, Leads: bind.LeadsExternal}, nil
	}
	return bind.ActionItem{Action: action}, nil
}

func (a *AccountRoutes[U]) authorizeSwitch(ctx context.Context, target *U) error {
	actor := auth.User[U](ctx)
	if actor == nil || Request(ctx).Session().Has(accountsession.ImpersonatorKey) || !any(actor).(HasImpersonation).CanImpersonate() {
		return auth.Deny(a.Trans(ctx, "auth.impersonation.denied", nil))
	}
	eligible := !any(target).(HasImpersonation).CanImpersonate()
	if policy, ok := any(target).(interface{ CanBeImpersonated() bool }); ok {
		eligible = policy.CanBeImpersonated()
	}
	if !eligible || (*actor).AuthIdentifier() == (*target).AuthIdentifier() {
		return auth.Deny(a.Trans(ctx, "auth.impersonation.protected", nil))
	}
	allowed, err := auth.Can(auth.WithUser(ctx, target), a.Access)
	if err != nil {
		return err
	}
	if !allowed {
		return auth.Deny(a.Trans(ctx, "auth.impersonation.no_access", nil))
	}
	return nil
}

func (a *Accounts[U, P]) start(r *web.Request) *web.Response {
	if !r.HasValidSignature() {
		return web.Abort(403)
	}
	actor := auth.ID(r)
	if err := limitLink(r, "halogen.impersonation", a.Path, actor); err != nil {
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
	if err := auth.Login(r, target, false); err != nil {
		return web.Fail(err)
	}
	state := accountsession.Impersonation{Panel: a.Path, Actor: actor, Target: (*target).AuthIdentifier()}
	r.Session().Put(accountsession.ImpersonatorKey, state)
	Pass(r, *target)
	inertia.ClearHistory(r)
	dispatch(r, ImpersonationStarted{a.Path, actor, state.Target, r.IP()})
	return web.Redirect(urls.To(r, a.Path))
}

func (a *Accounts[U, P]) stop(r *web.Request) *web.Response {
	state, ok := r.Session().Value[accountsession.Impersonation](accountsession.ImpersonatorKey)
	if !ok || state.Panel != a.Path || state.Target != auth.ID(r) {
		return web.Abort(404)
	}
	actor, err := (auth.ModelUsers[U]{}).Find(r, state.Actor)
	if err != nil {
		return web.Fail(err)
	}
	if actor == nil {
		return web.Abort(404)
	}
	if err := auth.Login(r, actor, false); err != nil {
		return web.Fail(err)
	}
	r.Session().Forget(accountsession.ImpersonatorKey)
	Pass(r, *actor)
	inertia.ClearHistory(r)
	dispatch(r, ImpersonationStopped{a.Path, state.Actor, state.Target})
	a.notify(r, a.Trans(r, "auth.impersonation.stopped", nil), schema.StatusSuccess, false)
	return web.Redirect(urls.To(r, a.Path))
}
