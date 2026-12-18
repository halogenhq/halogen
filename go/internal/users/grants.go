package users

import (
	"context"
	"reflect"
	"runtime"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/names"
)

// PanelKey keys, on a request's context, the panel that serves it, a
// Granter.
type PanelKey struct{}

// Granter is a panel, whose AuthorizeFunc hooks answer an ability by its
// name before the ability runs.
type Granter interface {
	Granted(ctx context.Context, user auth.Authenticatable, name string, takesRecord bool, ability func() error) error
}

// Granted asks ability of user after the grants of the panel on ctx, which
// answer for a user, never a guest, and an ability that has a name.
func Granted(ctx context.Context, user auth.Authenticatable, name string, takesRecord bool, ability func() error) error {
	if granter, ok := ctx.Value(PanelKey{}).(Granter); ok && user != nil && name != "" {
		return granter.Granted(ctx, user, name, takesRecord, ability)
	}

	return ability()
}

// Named is an ability as a panel lists it and asks it of the request's
// user, after its grants.
type Named struct {
	// Name is the ability's name, such as policies::view_fee, "" for an
	// anonymous function, which the panel neither lists nor grants.
	Name string
	// Function is the name of the function that decides it, with its
	// package's, such as policies.ViewFee, which halogen:mcp names.
	Function string
	// TakesRecord is whether it decides for a record, so that only a record
	// tells what it allows.
	TakesRecord bool
	// check asks it of the user on ctx, nil for one that takes a record.
	check Check
}

// NamedOf returns ability, a policy's function without a record, as the
// panel asks it, nil without one.
func NamedOf[U any](ability func() auth.Ability[U]) *Named {
	if ability == nil {
		return nil
	}

	return named(ability, func(ctx context.Context, user *U) error {
		if user == nil {
			return auth.Allow(false)
		}

		return ability()(ctx, user)
	})
}

// NamedAbility returns ability, such as a custom page's Authorize, which
// answers a guest too, as the panel asks it, nil without one.
func NamedAbility[U any](ability auth.Ability[U]) *Named {
	if ability == nil {
		return nil
	}

	return named(ability, ability)
}

func named[U any](function any, ability auth.Ability[U]) *Named {
	n := &Named{Name: AbilityName(function), Function: FunctionName(function)}
	n.check = func(ctx context.Context) error {
		user := auth.User[U](ctx)

		return Granted(ctx, Held(user), n.Name, false, func() error { return ability(ctx, user) })
	}

	return n
}

// NamedRecord returns the ability that name names, which takes a record.
func NamedRecord(name string) *Named {
	return &Named{Name: name, TakesRecord: true}
}

// NamedCheck returns the ability that check asks of the user on ctx, after
// the panel's grants, under name.
func NamedCheck(name string, check Check) *Named {
	return &Named{Name: name, check: check}
}

// Check asks the ability of the user on ctx, after the panel's grants.
func (n *Named) Check(ctx context.Context) error {
	return n.check(ctx)
}

// Allows reports whether the user on ctx may, which everyone may without an
// ability.
func (n *Named) Allows(ctx context.Context) (bool, error) {
	if n == nil {
		return true, nil
	}

	return n.check.Allows(ctx)
}

// AbilityName returns the name of the ability that function decides, such
// as policies::view_fee for policies.ViewFee, or "" for an anonymous one.
func AbilityName(function any) string {
	return names.Ability(runtime.FuncForPC(reflect.ValueOf(function).Pointer()).Name())
}

// OwnerName returns the type whose method function is, such as PostPolicy
// for a method value of a PostPolicy, or "" for a function of a package and
// an anonymous one.
func OwnerName(function any) string {
	return names.Owner(runtime.FuncForPC(reflect.ValueOf(function).Pointer()).Name())
}

// FunctionName returns the name of function as Go writes it, with its
// package's, such as policies.ViewFee or policies.PostPolicy.ViewFee,
// without type arguments.
func FunctionName(function any) string {
	return names.Function(runtime.FuncForPC(reflect.ValueOf(function).Pointer()).Name())
}
