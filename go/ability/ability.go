// Package ability declares a policy's ability with its name, Owner::method,
// such as PostPolicy::view_fee, which a panel lists among its abilities and
// its AuthorizeFunc hooks answer first, as a roles plugin grants it:
//
//	var ViewFee = ability.New("PostPolicy", "view_fee", func(_ context.Context, user *models.User) error {
//		return auth.Allow(user.IsAdmin())
//	})
//
// An ability is the policy's function that it declares, so every setter that
// takes one takes it, as form.NewTextInput(&p.Fee).VisibleFor(policies.ViewFee),
// and code calls it as it calls a policy's function:
// auth.Authorize(ctx, policies.ViewFee()). A plain policy function stays
// accepted wherever an ability is, and has no name: it runs as written, the
// panel lists it nowhere, and no hook answers it.
package ability

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/names"
)

// Ability is a policy's function without a record, for the users of type U,
// that declares its name. Make one with New, never by converting another
// function, which the panel would run without a user to learn its name.
type Ability[U any] func() auth.Ability[U]

// Record is a policy's function over a record of type R, for the users of
// type U, that declares its name. Make one with NewRecord, never by
// converting another function.
type Record[U, R any] func(record *R) auth.Ability[U]

// Declaration is what an ability declares: its owner and its method, and the
// name that they give it or the reason that they give none.
type Declaration struct {
	Owner, Method string
	// Name is Owner::method, empty when Problem says why they name nothing.
	Name    string
	Problem error
}

type declarationKey struct{}

// New returns the ability that check decides, named owner::method, such as
// PostPolicy::view_fee. The owner is an ASCII letter, then ASCII letters,
// digits and underscores, and the method is in snake case: the panel fails
// to boot over one that isn't, and over two abilities of one name. Declare
// each once, as a package's variable or a plugin's field, and pass it
// wherever it decides.
func New[U any](owner, method string, check func(ctx context.Context, user *U) error) Ability[U] {
	declared := declare(owner, method)

	return func() auth.Ability[U] {
		return func(ctx context.Context, user *U) error {
			if asked, ok := ctx.Value(declarationKey{}).(**Declaration); ok {
				*asked = declared
				return nil
			}

			return check(ctx, user)
		}
	}
}

// NewRecord returns the ability over a record that check decides, named
// owner::method, such as PostPolicy::update, by the rule of New.
func NewRecord[U, R any](owner, method string, check func(ctx context.Context, user *U, record *R) error) Record[U, R] {
	declared := declare(owner, method)

	return func(record *R) auth.Ability[U] {
		return func(ctx context.Context, user *U) error {
			if asked, ok := ctx.Value(declarationKey{}).(**Declaration); ok {
				*asked = declared
				return nil
			}

			return check(ctx, user, record)
		}
	}
}

// Declaration returns what the ability declares. Each New gives a
// declaration of its own, which every use of its ability shares.
func (a Ability[U]) Declaration() *Declaration {
	return asked(a())
}

// Declaration returns what the ability declares. Each NewRecord gives a
// declaration of its own, which every use of its ability shares.
func (r Record[U, R]) Declaration() *Declaration {
	return asked(r(nil))
}

// The ability answers the question on ctx in place of its check, which never runs.
func asked[U any](check auth.Ability[U]) *Declaration {
	var declared *Declaration
	_ = check(context.WithValue(context.Background(), declarationKey{}, &declared), nil)

	return declared
}

func declare(owner, method string) *Declaration {
	name, err := names.Ability(owner, method)

	return &Declaration{Owner: owner, Method: method, Name: name, Problem: err}
}
