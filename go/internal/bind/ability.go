package bind

import (
	"context"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/users"
)

// Ability is a policy's ability as a component of a form, an infolist or a
// table asks it.
type Ability struct {
	// Allows reports whether the user on ctx may.
	Allows func(ctx context.Context) (bool, error)
	// Checks are the policy's functions that decide it, which the panel
	// lists, its grants answer and halogen:mcp names.
	Checks []*users.Named
	// asked is the function that a setter was given.
	asked *users.Named
}

// AbilityOf returns the ability that a policy's function without a record
// decides.
func AbilityOf[U any, A ~func() auth.Ability[U]](ability A) *Ability {
	check := users.NamedOf(ability)

	return &Ability{Allows: check.Allows, Checks: []*users.Named{check}, asked: check}
}

// RestrictionOf returns the ability whose allowing restricts the user, such
// as a read-only table's, which its policy's function decides alone, with no
// check that the panel lists or its grants answer.
func RestrictionOf[U any, A ~func() auth.Ability[U]](ability A) *Ability {
	check := users.RestrictionOf(ability)

	return &Ability{Allows: check.Allows, asked: check}
}

// Problem refuses an ability that what, such as a field's VisibleFor, was
// given as a nil function, and returns nil for any other and for none.
func (a *Ability) Problem(what string) error {
	if a == nil {
		return nil
	}

	return a.asked.Problem(what)
}

// A nil ability allows everyone.
func (a *Ability) isAllowed(ctx context.Context) (bool, error) {
	if a == nil {
		return true, nil
	}

	return a.Allows(ctx)
}

// AllOf returns the ability that a user has who has every one of abilities,
// whose nil ones allow everyone, or nil when each is.
func AllOf(abilities ...*Ability) *Ability {
	abilities = slices.DeleteFunc(slices.Clone(abilities), func(ability *Ability) bool { return ability == nil })
	switch len(abilities) {
	case 0:
		return nil
	case 1:
		return abilities[0]
	}
	var checks []*users.Named
	for _, ability := range abilities {
		checks = append(checks, ability.Checks...)
	}

	return &Ability{
		Allows: func(ctx context.Context) (bool, error) {
			for _, ability := range abilities {
				if allowed, err := ability.Allows(ctx); err != nil || !allowed {
					return false, err
				}
			}
			return true, nil
		},
		Checks: checks,
	}
}
