package rows

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"
)

// Model is a host's model M, whose records the engine reads and writes.
type Model interface {
	Type() reflect.Type
	// New returns a record without values.
	New() any
	// Copy returns a copy of record.
	Copy(record any) any
	// Set gives record the values of another.
	Set(record, values any)
	// Decode reads a JSON list of records.
	Decode(list jsontext.Value) ([]any, error)
	Query() Rows

	Create(ctx context.Context, record any) error
	Update(ctx context.Context, record any, values db.Values) error
	Delete(ctx context.Context, record any) error

	// Load loads relations into records in one query each, in place of what
	// they hold of them. LoadMissing loads those that records lack.
	Load(ctx context.Context, records []any, relations ...string) error
	LoadMissing(ctx context.Context, records []any, relations ...string) error
	AttachTo(ctx context.Context, record any, relation string, key any) error
	AttachMissingTo(ctx context.Context, record any, relation string, key any) error
	// AttachWith links key with values in the join row's columns.
	AttachWith(ctx context.Context, record any, relation string, key any, values db.Values) error
	// UpdateJoinRow writes values into the join row that links key.
	UpdateJoinRow(ctx context.Context, record any, relation string, key any, values db.Values) error
	// Sync reports whether it changed the links.
	Sync(ctx context.Context, record any, relation string, keys []any) (bool, error)
	// SyncWith links record to the keys of links alone, each with the values
	// of its join row's columns, and reports whether it changed the links.
	SyncWith(ctx context.Context, record any, relation string, links map[any]db.Values) (bool, error)
	DetachFrom(ctx context.Context, record any, relation string, key any) error

	// Scoped narrows q by the model's method named scope, if any.
	Scoped(q Rows, scope string) Rows
	// Unique returns the rule that no row but ignored's, nil for none, holds
	// the value in column.
	Unique(column string, ignored any) UniqueRule
}

// UniqueRule is a model.UniqueRule over a model's rows.
type UniqueRule interface {
	validation.Rule
	Where(column string, value any) UniqueRule
	WhereGroup(narrow func(q Rows) Rows) UniqueRule
}

// ModelOf returns the seam over M.
func ModelOf[M any]() Model {
	return modelOf[M]{}
}

type modelOf[M any] struct{}

func (modelOf[M]) Type() reflect.Type {
	return reflect.TypeFor[M]()
}

func (modelOf[M]) New() any {
	return new(M)
}

func (modelOf[M]) Copy(record any) any {
	return new(*As[M](record))
}

func (modelOf[M]) Set(record, values any) {
	*As[M](record) = *As[M](values)
}

func (modelOf[M]) Decode(list jsontext.Value) ([]any, error) {
	var records []M
	err := json.Unmarshal(list, &records)

	return HeldAll(records), err
}

func (modelOf[M]) Query() Rows {
	return Of(model.Query[M]())
}

func (modelOf[M]) Create(ctx context.Context, record any) error {
	return model.Create(ctx, As[M](record))
}

func (modelOf[M]) Update(ctx context.Context, record any, values db.Values) error {
	return model.Update(ctx, As[M](record), values)
}

func (modelOf[M]) Delete(ctx context.Context, record any) error {
	return model.Delete(ctx, As[M](record))
}

func (modelOf[M]) Load(ctx context.Context, records []any, relations ...string) error {
	return loadInto(ctx, records, relations, model.LoadMany[M])
}

func (modelOf[M]) LoadMissing(ctx context.Context, records []any, relations ...string) error {
	return loadInto(ctx, records, relations, model.LoadManyMissing[M])
}

func loadInto[M any](ctx context.Context, records []any, relations []string, load func(ctx context.Context, models []M, relations ...string) error) error {
	models := make([]M, len(records))
	for i, record := range records {
		models[i] = *As[M](record)
	}
	if err := load(ctx, models, relations...); err != nil {
		return err
	}
	for i, record := range records {
		*As[M](record) = models[i]
	}

	return nil
}

func (modelOf[M]) AttachTo(ctx context.Context, record any, relation string, key any) error {
	return model.AttachTo(ctx, As[M](record), relation, key)
}

func (modelOf[M]) AttachMissingTo(ctx context.Context, record any, relation string, key any) error {
	_, err := model.AttachMissingTo(ctx, As[M](record), relation, key)

	return err
}

func (modelOf[M]) AttachWith(ctx context.Context, record any, relation string, key any, values db.Values) error {
	return model.AttachWith(ctx, As[M](record), map[any]db.Values{key: values}, relation)
}

func (modelOf[M]) UpdateJoinRow(ctx context.Context, record any, relation string, key any, values db.Values) error {
	return model.UpdateJoinRow(ctx, As[M](record), key, values, relation)
}

func (modelOf[M]) Sync(ctx context.Context, record any, relation string, keys []any) (bool, error) {
	synced, err := model.Sync(ctx, As[M](record), relation, keys)

	return len(synced.Attached) > 0 || len(synced.Detached) > 0, err
}

func (modelOf[M]) SyncWith(ctx context.Context, record any, relation string, links map[any]db.Values) (bool, error) {
	synced, err := model.SyncWith(ctx, As[M](record), relation, links)

	return len(synced.Attached) > 0 || len(synced.Detached) > 0, err
}

func (modelOf[M]) DetachFrom(ctx context.Context, record any, relation string, key any) error {
	_, err := model.DetachFrom(ctx, As[M](record), relation, key)

	return err
}

func (modelOf[M]) Scoped(q Rows, scope string) Rows {
	if scope == "" {
		return q
	}
	narrow := reflect.ValueOf(new(M)).MethodByName(scope).Interface().(func(*model.Builder[M]) *model.Builder[M])

	return q.Scope(Narrowed(narrow))
}

func (modelOf[M]) Unique(column string, ignored any) UniqueRule {
	return uniqueRule[M]{model.Unique[M](column).Ignore(As[M](ignored))}
}

type uniqueRule[M any] struct {
	model.UniqueRule[M]
}

func (u uniqueRule[M]) Where(column string, value any) UniqueRule {
	return uniqueRule[M]{u.UniqueRule.Where(column, value)}
}

func (u uniqueRule[M]) WhereGroup(narrow func(q Rows) Rows) UniqueRule {
	return uniqueRule[M]{u.UniqueRule.WhereGroup(held[M](narrow))}
}
