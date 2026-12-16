package bind

import (
	"context"
	"reflect"
	"runtime"
	"slices"
	"strings"

	"go.laravel.com/auth"
)

// Ability is a policy's ability as a component of a form, an infolist or a
// table asks it.
type Ability struct {
	// Allows reports whether the user on ctx may.
	Allows func(ctx context.Context) (bool, error)
	// Functions are the policy's functions that decide it, such as
	// policies.ViewFee, which halogen:mcp names.
	Functions []string
}

// AbilityOf returns the ability that a policy's function without a record
// decides.
func AbilityOf[U any](ability func() auth.Ability[U]) *Ability {
	return &Ability{
		Allows:    func(ctx context.Context) (bool, error) { return auth.Can(ctx, ability()) },
		Functions: []string{FunctionName(ability)},
	}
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
	var functions []string
	for _, ability := range abilities {
		functions = append(functions, ability.Functions...)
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
		Functions: functions,
	}
}

// FunctionName returns the name of function with its package's, such as
// policies.ViewFee, without a generic function's type arguments.
func FunctionName(function any) string {
	name := runtime.FuncForPC(reflect.ValueOf(function).Pointer()).Name()
	name, _, _ = strings.Cut(name, "[")

	return name[strings.LastIndex(name, "/")+1:]
}
