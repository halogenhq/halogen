package users

import (
	"context"
	"fmt"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/ability"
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
	// Name is the ability's name, such as PostPolicy::view_fee, "" for a plain
	// function, which the panel neither lists nor grants.
	Name string
	// TakesRecord is whether it decides for a record, so that only a record
	// tells what it allows.
	TakesRecord bool
	// Declared is what package ability's declaration says, nil for a name
	// that the panel gives, such as a resource's policy's.
	Declared *ability.Declaration
	// check asks it of the user on ctx, nil for one that takes a record.
	check Check
	// missing is whether a setter was given a nil function, which Problem
	// refuses as the panel boots.
	missing bool
}

type declares interface {
	Declaration() *ability.Declaration
}

// DeclarationOf returns what check declares, nil for a plain function.
func DeclarationOf(check any) *ability.Declaration {
	if declared, ok := check.(declares); ok {
		return declared.Declaration()
	}

	return nil
}

// NamedOf returns check, a policy's function without a record, as the panel
// asks it: under the name that an ability.Ability declares, and with none
// for a plain function. A nil check allows nobody, and is a Problem.
func NamedOf[U any, C ~func() auth.Ability[U]](check C) *Named {
	if check == nil {
		return &Named{check: func(context.Context) error { return auth.Allow(false) }, missing: true}
	}
	n := &Named{Declared: DeclarationOf(check)}
	if n.Declared != nil {
		n.Name = n.Declared.Name
	}
	n.check = func(ctx context.Context) error {
		user := auth.User[U](ctx)
		if user == nil {
			return auth.Allow(false)
		}

		return Granted(ctx, Held(user), n.Name, false, func() error { return check()(ctx, user) })
	}

	return n
}

// RestrictionOf returns check, a policy's function without a record whose
// allowing restricts the user, such as a second factor's requirement, as the
// panel asks it: under no name, even when package ability declares one, so
// that no grant answers it and the panel lists it nowhere, since a grant
// that denies what a role lacks would lift the restriction. A nil check
// restricts everyone, and is a Problem.
func RestrictionOf[U any, C ~func() auth.Ability[U]](check C) *Named {
	if check == nil {
		return &Named{check: func(context.Context) error { return nil }, missing: true}
	}

	return NamedCheck("", func(ctx context.Context) error {
		user := auth.User[U](ctx)
		if user == nil {
			return auth.Allow(false)
		}

		return check()(ctx, user)
	})
}

// NamedAs returns ability, such as a custom page's Authorize, which answers
// a guest too, as the panel asks it under name.
func NamedAs[U any](name string, ability auth.Ability[U]) *Named {
	n := &Named{Name: name}
	n.check = func(ctx context.Context) error {
		user := auth.User[U](ctx)

		return Granted(ctx, Held(user), n.Name, false, func() error { return ability(ctx, user) })
	}

	return n
}

// NamedRecord returns the ability over a record that declared declares, or
// that the panel names name, as the panel lists it.
func NamedRecord(name string, declared *ability.Declaration) *Named {
	return &Named{Name: name, TakesRecord: true, Declared: declared}
}

// RecordOf returns check, a policy's function over a record, as the panel
// asks it of the user on ctx, after its grants and under the name that an
// ability.Record declares, and as the panel lists it. A guest has none, and a
// nil check allows nobody, and is a Problem.
func RecordOf[M, U any, C ~func(record *M) auth.Ability[U]](check C) (func(ctx context.Context, record *M) error, *Named) {
	if check == nil {
		return func(context.Context, *M) error { return auth.Allow(false) }, &Named{TakesRecord: true, missing: true}
	}
	named := NamedRecord("", DeclarationOf(check))
	if named.Declared != nil {
		named.Name = named.Declared.Name
	}

	return func(ctx context.Context, record *M) error {
		user := auth.User[U](ctx)
		if user == nil {
			return auth.Allow(false)
		}

		return Granted(ctx, Held(user), named.Name, true, func() error { return check(record)(ctx, user) })
	}, named
}

// NamedCheck returns the ability that check asks of the user on ctx, after
// the panel's grants, under name.
func NamedCheck(name string, check Check) *Named {
	return &Named{Name: name, check: check}
}

// Problem refuses an ability that what, such as a field's VisibleFor, was
// given as a nil function, and returns nil for any other and for none.
func (n *Named) Problem(what string) error {
	if n == nil || !n.missing {
		return nil
	}

	return fmt.Errorf("%s has a nil ability: give it a policy's function, or remove it", what)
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
