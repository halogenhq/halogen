package bind

import (
	"context"
	"fmt"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/rows"
)

// Callback is the type of a builder's function over the list's query: the
// model whose query it narrows, and the user it reads, nil for a scope,
// which reads none.
type Callback struct {
	Model, User reflect.Type
}

// setter names the builder's method that took the function.
func (c Callback) setter() string {
	if c.User == nil {
		return "Scope"
	}

	return "QueryFunc"
}

// Check returns the problem of a callback of owner, such as "the mine
// filter", over another model or user than the resource's.
func (c Callback) Check(owner string, model, user reflect.Type) error {
	if c.User == nil && c.Model != model {
		return fmt.Errorf("%s's Scope narrows a *model.Builder[%s], but the resource lists %s: write it over *model.Builder[%[3]s]", owner, c.Model.Name(), model.Name())
	}
	if c.User != nil && (c.Model != model || c.User != user) {
		return fmt.Errorf("%s's function narrows a *model.Builder[%s] for the user type *%s, but the resource lists %s for *%s: write it over *model.Builder[%[4]s] and *%[5]s",
			owner, c.Model.Name(), c.User.Name(), model.Name(), user.Name())
	}

	return nil
}

// Narrowing is a host's function over the query of Callback's model. Apply
// groups what it adds, so that its OrWhere widens nothing but its own
// conditions, and an error of its own fails the query. It is nil for a
// setter that was given no function, which [Narrowed.Problem] refuses.
type Narrowing struct {
	Callback Callback
	Apply    func(ctx context.Context, query rows.Rows) rows.Rows
}

// ScopeOf returns the narrowing of scope.
func ScopeOf[M any](scope func(query *model.Builder[M]) *model.Builder[M]) *Narrowing {
	narrowing := &Narrowing{Callback: Callback{Model: reflect.TypeFor[M]()}}
	if scope != nil {
		narrowing.Apply = func(_ context.Context, query rows.Rows) rows.Rows { return query.Scope(rows.Narrowed(scope)) }
	}

	return narrowing
}

// QueryOf returns the narrowing of narrow, which takes the user on ctx. It
// keeps no record for a guest.
func QueryOf[M, U any](narrow func(ctx context.Context, query *model.Builder[M], user *U) (*model.Builder[M], error)) *Narrowing {
	narrowing := QueryOfAnyone(narrow)
	if apply := narrowing.Apply; apply != nil {
		narrowing.Apply = func(ctx context.Context, query rows.Rows) rows.Rows {
			if auth.User[U](ctx) == nil {
				return query.WhereRaw("1 = 0")
			}

			return apply(ctx, query)
		}
	}

	return narrowing
}

// QueryOfAnyone is [QueryOf] for a function that also runs for a guest,
// with a nil user, as a resource's does.
func QueryOfAnyone[M, U any](narrow func(ctx context.Context, query *model.Builder[M], user *U) (*model.Builder[M], error)) *Narrowing {
	narrowing := &Narrowing{Callback: Callback{Model: reflect.TypeFor[M](), User: reflect.TypeFor[U]()}}
	if narrow != nil {
		narrowing.Apply = func(ctx context.Context, query rows.Rows) rows.Rows {
			user := auth.User[U](ctx)

			return query.Scope(rows.NarrowedOr(func(q *model.Builder[M]) (*model.Builder[M], error) { return narrow(ctx, q, user) }))
		}
	}

	return narrowing
}

// ValuedNarrowing is a [Narrowing] whose function also takes a value, such
// as a filter's.
type ValuedNarrowing[V any] struct {
	Callback Callback
	Apply    func(ctx context.Context, query rows.Rows, value V) rows.Rows
}

// ValuedQueryOf is [QueryOf] for a function that also takes a value.
func ValuedQueryOf[M, U, V any](narrow func(ctx context.Context, query *model.Builder[M], user *U, value V) (*model.Builder[M], error)) *ValuedNarrowing[V] {
	if narrow == nil {
		return nil
	}

	return &ValuedNarrowing[V]{
		Callback: Callback{Model: reflect.TypeFor[M](), User: reflect.TypeFor[U]()},
		Apply: func(ctx context.Context, query rows.Rows, value V) rows.Rows {
			user := auth.User[U](ctx)
			if user == nil {
				return query.WhereRaw("1 = 0")
			}

			return query.Scope(rows.NarrowedOr(func(q *model.Builder[M]) (*model.Builder[M], error) { return narrow(ctx, q, user, value) }))
		},
	}
}

// Callbacks returns the narrowing's callback, for [Filter.Callbacks].
func (q *ValuedNarrowing[V]) Callbacks() []Callback {
	if q == nil {
		return nil
	}

	return []Callback{q.Callback}
}

// Narrowed is what a declaration keeps of a query: the records of its Scope,
// and of those the records of its QueryFunc. Either may be nil.
type Narrowed struct {
	Scope, Query *Narrowing
}

// IsSet reports whether the declaration narrows the query.
func (n Narrowed) IsSet() bool {
	return n.Scope != nil || n.Query != nil
}

// Apply narrows query for the request on ctx.
func (n Narrowed) Apply(ctx context.Context, query rows.Rows) rows.Rows {
	for _, narrowing := range []*Narrowing{n.Scope, n.Query} {
		if narrowing != nil {
			query = narrowing.Apply(ctx, query)
		}
	}

	return query
}

// Callbacks returns the callbacks that the declaration has.
func (n Narrowed) Callbacks() []Callback {
	var callbacks []Callback
	for _, narrowing := range []*Narrowing{n.Scope, n.Query} {
		if narrowing != nil {
			callbacks = append(callbacks, narrowing.Callback)
		}
	}

	return callbacks
}

// Problem refuses the nil function that a setter of owner, such as "the
// select's", was given.
func (n Narrowed) Problem(owner string) error {
	for _, narrowing := range []*Narrowing{n.Scope, n.Query} {
		if narrowing != nil && narrowing.Apply == nil {
			return fmt.Errorf("%s %s has a nil function: give it one that narrows the query, or remove it", owner, narrowing.Callback.setter())
		}
	}

	return nil
}

// CheckRelated returns the problem of a function of owner, such as "the
// select's", that is nil or narrows a query of another model than related,
// whose records are those of records, such as "the relationship's".
func (n Narrowed) CheckRelated(owner, records string, related reflect.Type) error {
	if err := n.Problem(owner); err != nil {
		return err
	}
	for _, callback := range n.Callbacks() {
		if callback.Model == related {
			continue
		}

		return fmt.Errorf("%s %s narrows a query of %s, but %s records are %s", owner, callback.setter(), callback.Model, records, related)
	}

	return nil
}

// User returns the user type that the QueryFunc takes, nil without one.
func (n Narrowed) User() reflect.Type {
	if n.Query == nil {
		return nil
	}

	return n.Query.Callback.User
}
