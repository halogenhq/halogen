package accounts

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"net/url"
	"reflect"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/urls"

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
type ImpersonateAction struct{ actionBinding }

// Its own name keeps the binding's type out of the documentation.
type actionBinding = bind.ActionBinding

// NewImpersonateAction returns the built-in action on a record of the
// panel's user resource.
func NewImpersonateAction() *ImpersonateAction {
	a := &ImpersonateAction{}
	a.actionBinding = a.bindAction

	return a
}

func (*ImpersonateAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	if target.Model != target.User {
		return bind.ActionItem{}, errors.New("halogen: ImpersonateAction belongs on the panel's user resource")
	}
	action := &bind.Action{Type: reflect.TypeFor[ImpersonateAction](), Impersonates: true, Kind: bind.ActionRecord, Schema: schema.Action{Name: "impersonate", Label: "Impersonate", Icon: schema.IconVenetianMask}}
	action.Prepare = func(context.Context, map[string]jsontext.Value) (any, error) { return nil, nil }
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
		link, err := urls.TemporarySignedURL(ctx, scope.Path+"/impersonation/"+url.PathEscape(record.(auth.Authenticatable).AuthIdentifier()), time.Minute, nil)
		if err != nil {
			return nil, err
		}
		return &bind.Result{Redirect: link, Leads: bind.LeadsExternal}, nil
	}

	return bind.ActionItem{Action: action}, nil
}
