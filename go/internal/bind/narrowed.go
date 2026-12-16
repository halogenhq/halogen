package bind

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/rows"
)

// NarrowedFor returns narrow, a host's function over the records of R for
// the user on ctx, with what it adds to the query grouped, and nil without one.
func NarrowedFor[R, U any](narrow func(query *model.Builder[R], user *U) *model.Builder[R]) func(ctx context.Context, query rows.Rows) rows.Rows {
	if narrow == nil {
		return nil
	}

	return func(ctx context.Context, query rows.Rows) rows.Rows {
		user := auth.User[U](ctx)

		return query.Scope(rows.Narrowed(func(q *model.Builder[R]) *model.Builder[R] { return narrow(q, user) }))
	}
}
