package bind

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/rows"
)

// NarrowedFor returns narrow, a host's function over the records of R for
// the user on ctx, with what it adds to the query grouped, and nil without one.
func NarrowedFor[R, U any](narrow func(ctx context.Context, query *model.Builder[R], user *U) *model.Builder[R]) func(ctx context.Context, query rows.Rows) rows.Rows {
	if narrow == nil {
		return nil
	}

	return func(ctx context.Context, query rows.Rows) rows.Rows {
		user := auth.User[U](ctx)

		return query.Scope(rows.Narrowed(func(q *model.Builder[R]) *model.Builder[R] { return narrow(ctx, q, user) }))
	}
}

// ChoicesNarrowedFor is NarrowedFor for the records that a select offers. A
// guest, who reads a public page's choices and makes none, has no user to
// narrow them for.
func ChoicesNarrowedFor[R, U any](narrow func(ctx context.Context, query *model.Builder[R], user *U) *model.Builder[R]) func(ctx context.Context, query rows.Rows) rows.Rows {
	if narrow == nil {
		return nil
	}
	narrowed := NarrowedFor(narrow)

	return func(ctx context.Context, query rows.Rows) rows.Rows {
		if auth.User[U](ctx) == nil {
			return query
		}

		return narrowed(ctx, query)
	}
}
