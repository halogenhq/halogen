package halogen

import (
	"context"
	"errors"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/users"
)

// PolicyAbility is an ability that the panel checks, as its abilities
// inventory names it and its AuthorizeFunc hooks receive it.
type PolicyAbility struct {
	// Name is the ability's name, Owner::method, such as
	// PostPolicy::view_fee for an ability that ability.New declares so. A
	// resource's Policy names its abilities after its Owner, as
	// PostPolicy::update, and an action's own Authorize and a custom page's
	// are named after their type, as Publish::authorize.
	Name string
	// TakesRecord is whether the ability decides for a record, so that only
	// a record tells what it allows.
	TakesRecord bool
}

// AuthorizeFunc runs hook before each of the panel's checks, as Laravel's
// Gate::before does: a hook returns a pointer to true to allow the ability,
// to false to deny it, or nil to let the ability decide. The abilities stay
// the panel's authorization, and the hook only answers ahead of them, such
// as a roles plugin that grants what an admin gave a role:
//
//	panel.AuthorizeFunc(func(ctx context.Context, user *models.User, ability halogen.PolicyAbility) (*bool, error) {
//		grant, err := grants.Find(ctx, user.ID, ability.Name)
//		if err != nil || grant == nil {
//			return nil, err
//		}
//		return &grant.Allowed, nil
//	})
//
// The checks are those that Abilities lists: the panel's access and the
// abilities of its own setters, such as ActivityLogPage and a navigation
// item's VisibleFor, and its second factors' actions' Authorize; each
// resource's policy, its optional abilities among them, each record page's
// VisibleFor and SubmitFor, each action's own Authorize and each ability that
// an XFor setter takes, such as a field's VisibleFor; each schema page's
// access and SubmitFor, each custom page's and its handlers' Authorize and
// each dashboard's VisibleFor, with their actions' and fields'. A setter's
// plain function, which package ability doesn't declare, has no name that a
// role could hold, so it runs as it is written, without the hooks. A guest
// skips the hooks, as Laravel for Go denies a guest before an ability runs.
//
// A check whose allowing restricts the user runs without the hooks, declared
// or not, since a hook that denies what a role lacks would lift the
// restriction: the second factor's RequiredFor and a table's ReadOnlyFor.
//
// The hooks run in the order they were added, the host's and its plugins',
// and the first that answers decides. A request that only reads asks them
// once about each ability of a user that takes no record.
func (p *Panel[U]) AuthorizeFunc(hook func(ctx context.Context, user *U, ability PolicyAbility) (*bool, error)) *Panel[U] {
	p.engine.grants = append(p.engine.grants, func(ctx context.Context, user auth.Authenticatable, ability PolicyAbility) (*bool, error) {
		return hook(ctx, users.As[U](user), ability)
	})

	return p
}

// No hook answered, so the ability decides.
var errUndecided = errors.New("halogen: no AuthorizeFunc hook answers")

// The panel's hooks, as decidedOnce keys their answers.
type panelGrants struct{ *panel }

// Granted asks the panel's hooks about the ability name of user, a user,
// then ability itself unless one answers. A request that only reads asks
// them once about an ability that takes no record.
func (p *panel) Granted(ctx context.Context, user auth.Authenticatable, name string, takesRecord bool, ability func() error) error {
	if len(p.grants) == 0 {
		return ability()
	}
	hooked := func() error {
		for _, hook := range p.grants {
			allowed, err := hook(ctx, user, PolicyAbility{Name: name, TakesRecord: takesRecord})
			if err != nil {
				return err
			}
			if allowed != nil {
				return auth.Allow(*allowed)
			}
		}

		return errUndecided
	}
	answer := hooked
	if !takesRecord {
		answer = func() error { return decidedOnce(ctx, panelGrants{p}, user, name, hooked) }
	}
	if err := answer(); !errors.Is(err, errUndecided) {
		return err
	}

	return ability()
}
