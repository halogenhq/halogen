// Package rows is the seam between the engine, which is compiled once, and
// a host's model M: the queries over its records, a model.Builder[M] each,
// and the writes of its records, which cross it as an any that holds a *M.
package rows

import (
	"context"
	"database/sql/driver"
	"reflect"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/pagination"
	"go.laravel.com/search"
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
	// Model returns the type of the rows.
	Model() reflect.Type

	Where(column, operator string, value any) Rows
	OrWhere(column, operator string, value any) Rows
	WhereIn(column string, values any) Rows
	WhereNotIn(column string, values any) Rows
	WhereNull(column string) Rows
	WhereNotNull(column string) Rows
	WhereBetween(column string, low, high any) Rows
	WhereColumn(first, operator, second string) Rows
	WhereRaw(sql string, args ...any) Rows
	OrWhereRaw(sql string, args ...any) Rows
	WhereFullText(text db.FullText) Rows
	WhereExists(sub *db.Query) Rows
	WhereNotExists(sub *db.Query) Rows
	// WhereSub compares the one value that sub reads with value.
	WhereSub(sub *db.Query, operator string, value any) Rows
	WhereRelation(relation, column, operator string, value any) Rows
	Has(relation string) Rows
	HasCount(relation, operator string, count int) Rows
	DoesntHave(relation string) Rows
	WhereGroup(group func(q Rows) Rows) Rows
	OrWhereGroup(group func(q Rows) Rows) Rows
	Scope(scope func(q Rows) Rows) Rows

	With(relations ...string) Rows
	WithCount(relation string) Rows
	WithExists(relation string) Rows
	WithSum(relation, column string) Rows
	WithAvg(relation, column string) Rows
	WithMax(relation, column string) Rows
	WithMin(relation, column string) Rows

	OrderByDirection(column string, direction db.Direction) Rows
	OrderByRaw(sql string, args ...any) Rows
	OrderBySub(sub *db.Query) Rows
	OrderBySubDesc(sub *db.Query) Rows
	OrderByCount(relation string) Rows
	OrderByCountDesc(relation string) Rows
	InOrderOf(column string, values ...any) Rows
	Reorder() Rows
	Limit(count int) Rows
	Offset(count int) Rows
	LockForUpdate() Rows

	// Select returns the query of the columns alone.
	Select(columns ...string) *db.Query
	Get(ctx context.Context) ([]any, error)
	First(ctx context.Context) (any, error)
	// FromRouteBy returns the record whose column holds key, as a route's
	// parameter reads it.
	FromRouteBy(ctx context.Context, key, column string) (any, error)
	Paginate(ctx context.Context, page pagination.Page) (*pagination.Paginator[any], error)
	CursorPaginate(ctx context.Context, page pagination.Page) (*pagination.CursorPaginator[any], error)
	// SearchKeys returns the keys of the records that the model's search
	// engine finds, limit of them at most, whatever the query.
	SearchKeys(ctx context.Context, text string, limit int) ([]any, error)
	// Pluck returns the column's value of each row.
	Pluck(ctx context.Context, column string) ([]any, error)
	// Reading returns the records with column alone read.
	Reading(ctx context.Context, column string) ([]any, error)
	Count(ctx context.Context) (int, error)
	Exists(ctx context.Context) (bool, error)
	Update(ctx context.Context, values db.Values) (int64, error)
}

// Of returns query as the engine holds it.
func Of[M any](query *model.Builder[M]) Rows {
	return of[M]{query}
}

// Builder returns the query that q holds over the model M, as a host's
// function narrows it.
func Builder[M any](q Rows) *model.Builder[M] {
	return q.(of[M]).query
}

// Narrowed returns narrow, a host's function, over the queries that the
// engine holds.
func Narrowed[M any](narrow func(query *model.Builder[M]) *model.Builder[M]) func(q Rows) Rows {
	return func(q Rows) Rows { return Of(narrow(Builder[M](q))) }
}

// NarrowedOr is [Narrowed] for a function that may fail, whose error fails
// the query that it returns, wherever the engine reads it.
func NarrowedOr[M any](narrow func(query *model.Builder[M]) (*model.Builder[M], error)) func(q Rows) Rows {
	return Narrowed(func(query *model.Builder[M]) *model.Builder[M] {
		narrowed, err := narrow(query)
		if err != nil {
			return query.WhereRaw("1 = ?", failure{err})
		}

		return narrowed
	})
}

// A failure is a query's argument that no database reads: the query returns its error, a subquery's too.
type failure struct{ err error }

func (f failure) Value() (driver.Value, error) { return nil, f.err }

// GoString keeps the error's fields out of a driver's message.
func (f failure) GoString() string { return "the narrowed query's error" }

func held[M any](narrow func(q Rows) Rows) func(query *model.Builder[M]) *model.Builder[M] {
	return func(query *model.Builder[M]) *model.Builder[M] { return Builder[M](narrow(Of(query))) }
}

type of[M any] struct{ query *model.Builder[M] }

func (q of[M]) Model() reflect.Type {
	return reflect.TypeFor[M]()
}

func (q of[M]) Where(column, operator string, value any) Rows {
	return Of(q.query.Where(column, operator, value))
}

func (q of[M]) OrWhere(column, operator string, value any) Rows {
	return Of(q.query.OrWhere(column, operator, value))
}

func (q of[M]) WhereIn(column string, values any) Rows {
	return Of(q.query.WhereIn(column, values))
}

func (q of[M]) WhereNotIn(column string, values any) Rows {
	return Of(q.query.WhereNotIn(column, values))
}

func (q of[M]) WhereNull(column string) Rows {
	return Of(q.query.WhereNull(column))
}

func (q of[M]) WhereNotNull(column string) Rows {
	return Of(q.query.WhereNotNull(column))
}

func (q of[M]) WhereBetween(column string, low, high any) Rows {
	return Of(q.query.WhereBetween(column, low, high))
}

func (q of[M]) WhereColumn(first, operator, second string) Rows {
	return Of(q.query.WhereColumn(first, operator, second))
}

func (q of[M]) WhereRaw(sql string, args ...any) Rows {
	return Of(q.query.WhereRaw(sql, args...))
}

func (q of[M]) OrWhereRaw(sql string, args ...any) Rows {
	return Of(q.query.OrWhereRaw(sql, args...))
}

func (q of[M]) WhereFullText(text db.FullText) Rows {
	return Of(q.query.WhereFullText(text))
}

func (q of[M]) WhereExists(sub *db.Query) Rows {
	return Of(q.query.WhereExists(sub))
}

func (q of[M]) WhereNotExists(sub *db.Query) Rows {
	return Of(q.query.WhereNotExists(sub))
}

func (q of[M]) WhereSub(sub *db.Query, operator string, value any) Rows {
	return Of(q.query.WhereSub(sub, operator, value))
}

func (q of[M]) WhereRelation(relation, column, operator string, value any) Rows {
	return Of(q.query.WhereRelation(relation, column, operator, value))
}

func (q of[M]) Has(relation string) Rows {
	return Of(q.query.Has(relation))
}

func (q of[M]) HasCount(relation, operator string, count int) Rows {
	return Of(q.query.HasCount(relation, operator, count))
}

func (q of[M]) DoesntHave(relation string) Rows {
	return Of(q.query.DoesntHave(relation))
}

func (q of[M]) WhereGroup(group func(q Rows) Rows) Rows {
	return Of(q.query.WhereGroup(held[M](group)))
}

func (q of[M]) OrWhereGroup(group func(q Rows) Rows) Rows {
	return Of(q.query.OrWhereGroup(held[M](group)))
}

func (q of[M]) Scope(scope func(q Rows) Rows) Rows {
	return Of(q.query.Scope(held[M](scope)))
}

func (q of[M]) With(relations ...string) Rows {
	return Of(q.query.With(relations...))
}

func (q of[M]) WithCount(relation string) Rows {
	return Of(q.query.WithCount(relation))
}

func (q of[M]) WithExists(relation string) Rows {
	return Of(q.query.WithExists(relation))
}

func (q of[M]) WithSum(relation, column string) Rows {
	return Of(q.query.WithSum(relation, column))
}

func (q of[M]) WithAvg(relation, column string) Rows {
	return Of(q.query.WithAvg(relation, column))
}

func (q of[M]) WithMax(relation, column string) Rows {
	return Of(q.query.WithMax(relation, column))
}

func (q of[M]) WithMin(relation, column string) Rows {
	return Of(q.query.WithMin(relation, column))
}

func (q of[M]) OrderByDirection(column string, direction db.Direction) Rows {
	return Of(q.query.OrderByDirection(column, direction))
}

func (q of[M]) OrderByRaw(sql string, args ...any) Rows {
	return Of(q.query.OrderByRaw(sql, args...))
}

func (q of[M]) OrderBySub(sub *db.Query) Rows {
	return Of(q.query.OrderBySub(sub))
}

func (q of[M]) OrderBySubDesc(sub *db.Query) Rows {
	return Of(q.query.OrderBySubDesc(sub))
}

func (q of[M]) OrderByCount(relation string) Rows {
	return Of(q.query.OrderByCount(relation))
}

func (q of[M]) OrderByCountDesc(relation string) Rows {
	return Of(q.query.OrderByCountDesc(relation))
}

func (q of[M]) InOrderOf(column string, values ...any) Rows {
	return Of(q.query.InOrderOf(column, values...))
}

func (q of[M]) Reorder() Rows {
	return Of(q.query.Reorder())
}

func (q of[M]) Limit(count int) Rows {
	return Of(q.query.Limit(count))
}

func (q of[M]) Offset(count int) Rows {
	return Of(q.query.Offset(count))
}

func (q of[M]) LockForUpdate() Rows {
	return Of(q.query.LockForUpdate())
}

func (q of[M]) Select(columns ...string) *db.Query {
	return q.query.Select(columns...)
}

func (q of[M]) Get(ctx context.Context) ([]any, error) {
	found, err := q.query.Get(ctx)

	return HeldAll(found), err
}

func (q of[M]) First(ctx context.Context) (any, error) {
	record, err := q.query.First(ctx)
	if err != nil {
		return nil, err
	}

	return &record, nil
}

func (q of[M]) FromRouteBy(ctx context.Context, key, column string) (any, error) {
	record, err := q.query.FromRouteBy(routeValue{ctx, key}, "record", column)
	if err != nil {
		return nil, err
	}

	return &record, nil
}

func (q of[M]) Paginate(ctx context.Context, page pagination.Page) (*pagination.Paginator[any], error) {
	found, err := q.query.Paginate(ctx, page)
	if err != nil {
		return nil, err
	}

	return found.Map(inOrder(found.Items())), nil
}

func (q of[M]) CursorPaginate(ctx context.Context, page pagination.Page) (*pagination.CursorPaginator[any], error) {
	found, err := q.query.CursorPaginate(ctx, page)
	if err != nil {
		return nil, err
	}

	return found.Map(inOrder(found.Items())), nil
}

// A paginator maps its items by value: the record of each is the item itself.
func inOrder[M any](items []M) func(M) any {
	at := -1

	return func(M) any {
		at++

		return &items[at]
	}
}

func (of[M]) SearchKeys(ctx context.Context, text string, limit int) ([]any, error) {
	return search.Query[M](text).Limit(limit).Keys(ctx)
}

func (q of[M]) Pluck(ctx context.Context, column string) ([]any, error) {
	return q.query.Pluck[any](ctx, column)
}

func (q of[M]) Reading(ctx context.Context, column string) ([]any, error) {
	found, err := q.query.Select(column).Get[M](ctx)
	if err != nil {
		return nil, err
	}

	return HeldAll(found), nil
}

func (q of[M]) Count(ctx context.Context) (int, error) {
	return q.query.Count(ctx)
}

func (q of[M]) Exists(ctx context.Context) (bool, error) {
	return q.query.Exists(ctx)
}

func (q of[M]) Update(ctx context.Context, values db.Values) (int64, error) {
	return q.query.Update(ctx, values)
}

type routeValue struct {
	context.Context
	key string
}

// PathValue returns the route key, whichever parameter asks for it.
func (v routeValue) PathValue(string) string {
	return v.key
}
