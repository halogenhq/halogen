// Package rows is the seam between the engine, which is compiled once, and
// the queries over a host's model M: a model.Builder[M] whose records cross
// it as an any that holds a *M.
package rows

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
)

// As returns the *M that record holds, nil for none.
func As[M any](record any) *M {
	if record == nil {
		return nil
	}

	return record.(*M)
}

// Held returns record as the engine holds it: a nil *M is none.
func Held[M any](record *M) any {
	if record == nil {
		return nil
	}

	return record
}

// HeldAll returns a pointer to each of found as the engine holds it.
func HeldAll[M any](found []M) []any {
	held := make([]any, len(found))
	for i := range found {
		held[i] = &found[i]
	}

	return held
}

// Rows is a query over a model's rows, with the global scopes and the eager
// loads of its model.Builder. Like the builder's, each method returns a
// query of its own.
type Rows interface {
	Where(column, operator string, value any) Rows
	OrWhere(column, operator string, value any) Rows
	WhereEq(column string, value any) Rows
	WhereNull(column string) Rows
	WhereNotNull(column string) Rows
	WhereGroup(group func(q Rows) Rows) Rows
	LockForUpdate() Rows
	First(ctx context.Context) (any, error)
	Update(ctx context.Context, values db.Values) (int64, error)
}

// Of returns query as the engine holds it.
func Of[M any](query *model.Builder[M]) Rows {
	return of[M]{query}
}

type of[M any] struct{ query *model.Builder[M] }

func (q of[M]) Where(column, operator string, value any) Rows {
	return Of(q.query.Where(column, operator, value))
}

func (q of[M]) OrWhere(column, operator string, value any) Rows {
	return Of(q.query.OrWhere(column, operator, value))
}

func (q of[M]) WhereEq(column string, value any) Rows {
	return Of(q.query.WhereEq(column, value))
}

func (q of[M]) WhereNull(column string) Rows {
	return Of(q.query.WhereNull(column))
}

func (q of[M]) WhereNotNull(column string) Rows {
	return Of(q.query.WhereNotNull(column))
}

func (q of[M]) WhereGroup(group func(q Rows) Rows) Rows {
	return Of(q.query.WhereGroup(func(query *model.Builder[M]) *model.Builder[M] { return group(Of(query)).(of[M]).query }))
}

func (q of[M]) LockForUpdate() Rows {
	return Of(q.query.LockForUpdate())
}

func (q of[M]) First(ctx context.Context) (any, error) {
	record, err := q.query.First(ctx)
	if err != nil {
		return nil, err
	}

	return &record, nil
}

func (q of[M]) Update(ctx context.Context, values db.Values) (int64, error) {
	return q.query.Update(ctx, values)
}
