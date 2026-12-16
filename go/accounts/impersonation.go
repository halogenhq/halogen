package accounts

import (
	"context"
	"errors"
	"net/url"
	"reflect"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// HasImpersonation decides who can act as another user, which
// halogen.Panel.Impersonation requires of the panel's users. A user who can
// impersonate is protected from impersonation unless their type also has
// CanBeImpersonated() bool.
type HasImpersonation interface{ CanImpersonate() bool }

// ImpersonationStarted records who switched accounts and whose panel they
// opened.
type ImpersonationStarted struct{ Panel, Actor, Impersonated, IP string }

// ImpersonationStopped records the return to the original account.
type ImpersonationStopped struct{ Panel, Actor, Impersonated string }

// ImpersonateAction opens the panel as a user of its user resource, behind
// a signed link that lasts a minute.
type ImpersonateAction[U auth.Authenticatable] struct{}

// NewImpersonateAction returns the built-in action on a record of the
// panel's user resource.
func NewImpersonateAction[U auth.Authenticatable]() *ImpersonateAction[U] {
	return &ImpersonateAction[U]{}
}

// BindAction binds the signed handoff to the panel's own user type.
func (*ImpersonateAction[U]) BindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	if target.User != reflect.TypeFor[U]() || target.Model != target.User {
		return bind.ActionItem{}, errors.New("halogen: ImpersonateAction belongs on the panel's user resource")
	}
	action := &bind.Action{Type: reflect.TypeFor[ImpersonateAction[U]](), Impersonates: true, Kind: bind.ActionRecord, Schema: schema.Action{Name: "impersonate", Label: "Impersonate", Icon: schema.IconVenetianMask}}
	action.Prepare = func(*web.Request) (any, error) { return nil, nil }
	action.Authorize = func(ctx context.Context, record any) error {
		scope := accountsession.From(ctx)
		if scope == nil || !auth.Check(ctx) {
			return auth.DenyAsNotFound()
		}
		return scope.Switch(ctx, record)
	}
	action.Handle = func(ctx context.Context, record, _ any) (*bind.Result, error) {
		scope := accountsession.From(ctx)
		if scope == nil {
			return nil, auth.DenyAsNotFound()
		}
		link, err := urls.TemporarySignedURL(ctx, scope.Path+"/impersonation/"+url.PathEscape((*record.(*U)).AuthIdentifier()), time.Minute, nil)
		if err != nil {
			return nil, err
		}
		return &bind.Result{Redirect: link, Leads: bind.LeadsExternal}, nil
	}

	return bind.ActionItem{Action: action}, nil
}
