package halogen

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/users"
)

// PolicyAbility is one ability of a policy, as the panel checks it and its
// abilities inventory names it.
type PolicyAbility struct {
	// Name is the ability's name in the inventory: a resource's policy and
	// the ability, such as PostPolicy::update for a Post's resource, a
	// schema page's AccessAbility, or a custom page's Component, such as
	// ReportsPage::authorize.
	Name string
	// TakesRecord is whether the ability decides for a record, so that only
	// a record tells what it allows.
	TakesRecord bool
}

// AuthorizeFunc runs hook before each of the panel's policy checks, as
// Laravel's Gate::before does: a hook returns a pointer to true to allow the
// ability, to false to deny it, or nil to let the policy decide. The
// policies stay the panel's authorization, and the hook only answers ahead
// of them, such as a roles plugin that grants what an admin gave a role:
//
//	panel.AuthorizeFunc(func(ctx context.Context, user *models.User, ability halogen.PolicyAbility) (*bool, error) {
//		grant, err := grants.Find(ctx, user.ID, ability.Name)
//		if err != nil || grant == nil {
//			return nil, err
//		}
//		return &grant.Allowed, nil
//	})
//
// The checks are those that Abilities lists: each resource's policy
// abilities, as its pages, writes, reorders, exports, imports and built-in
// actions call them, each schema page's access, and each custom page's
// Authorize. A guest skips the hooks, as Laravel for Go denies a guest
// before an ability runs. An action's own Authorize and a setter's ability,
// such as a field's VisibleFor, run as they are written.
//
// The hooks run in the order they were added, the host's and its plugins',
// and the first that answers decides.
func (p *Panel[U]) AuthorizeFunc(hook func(ctx context.Context, user *U, ability PolicyAbility) (*bool, error)) *Panel[U] {
	p.engine.grants = append(p.engine.grants, func(ctx context.Context, user auth.Authenticatable, ability PolicyAbility) (*bool, error) {
		return hook(ctx, users.As[U](user), ability)
	})

	return p
}

// The hooks answer for a user, never for a guest, whom the ability itself answers.
func (p *panel) granted(ctx context.Context, user auth.Authenticatable, ability PolicyAbility, check func() error) error {
	if user != nil {
		for _, hook := range p.grants {
			allowed, err := hook(ctx, user, ability)
			if err != nil {
				return err
			}
			if allowed != nil {
				return auth.Allow(*allowed)
			}
		}
	}

	return check()
}

func granted[U any](ctx context.Context, ability PolicyAbility, check auth.Ability[U]) auth.Ability[U] {
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok || len(panel.grants) == 0 {
		return check
	}

	return func(ctx context.Context, user *U) error {
		return panel.granted(ctx, users.Held(user), ability, func() error { return check(ctx, user) })
	}
}

func grantedWith[U any](ctx context.Context, name PolicyAbility, ability func() auth.Ability[U]) func() auth.Ability[U] {
	if ability == nil {
		return nil
	}

	return func() auth.Ability[U] { return granted(ctx, name, ability()) }
}
