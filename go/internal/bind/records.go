package bind

import (
	"context"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
)

// optionsLimit is how many options the options endpoints answer with at
// most, as the user narrows them by typing.
const optionsLimit = 50

// Records finds a related model's records as the options of a select or a
// select filter: each record's key, shown by its title column.
type Records struct {
	// Options finds the records whose title contains the query's search, in
	// the title's order.
	Options func(ctx context.Context, query OptionsQuery) ([]schema.SelectOption, error)
	// Labels finds the records of the keys values.
	Labels func(ctx context.Context, values []string) ([]schema.SelectOption, error)
}

// NewRecords returns the options of R's records shown by titleColumn, which
// must be one of R's columns.
func NewRecords[R any](titleColumn string) (Records, error) {
	t := reflect.TypeFor[R]()
	key, err := model.KeyField(t)
	if err != nil {
		return Records{}, err
	}
	var keyColumn string
	var title []int
	for _, field := range db.Fields(t) {
		if slices.Equal(field.Index, key.Index) {
			keyColumn = field.Column
		}
		if field.Column == titleColumn {
			title = field.Index
		}
	}
	if title == nil {
		return Records{}, fmt.Errorf("%s has no %s column to show its records by", t, titleColumn)
	}
	of := func(found []R) []schema.SelectOption {
		options := make([]schema.SelectOption, len(found))
		for i := range found {
			record := reflect.ValueOf(&found[i]).Elem()
			options[i] = schema.SelectOption{
				Value: fmt.Sprint(record.FieldByIndex(key.Index).Interface()),
				Label: fmt.Sprint(record.FieldByIndex(title).Interface()),
			}
		}
		return options
	}

	return Records{
		Options: func(ctx context.Context, query OptionsQuery) ([]schema.SelectOption, error) {
			b := model.Query[R]()
			if base, ok := query.Base.(*model.Builder[R]); ok {
				b = base
			}
			b = Search(ctx, b, []string{titleColumn}, query.Search)
			found, err := OrderBy(ctx, b, titleColumn, false).Limit(optionsLimit).Get(ctx)
			if err != nil {
				return nil, err
			}
			return of(found), nil
		},
		Labels: func(ctx context.Context, values []string) ([]schema.SelectOption, error) {
			if len(values) == 0 {
				return nil, nil
			}
			found, err := model.Query[R]().WhereIn(keyColumn, values).Get(ctx)
			if err != nil {
				return nil, err
			}
			return of(found), nil
		},
	}, nil
}
