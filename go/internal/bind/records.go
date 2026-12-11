package bind

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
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
	// KeysOf returns the keys of the records in stored, a JSON list of them
	// as a loaded relationship writes it, as text, in the keys' order.
	KeysOf func(stored jsontext.Value) ([]string, error)
	// Parse converts keys, as text, to the key's type.
	Parse func(keys []string) ([]any, error)
}

// NewRecords returns the options of R's records shown by titleColumn, which
// must be one of R's columns, each passed through decorate, which may give
// it a description or an image of the record.
func NewRecords[R any](titleColumn string, decorate ...func(record *R, option *schema.SelectOption)) (Records, error) {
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
			for _, d := range decorate {
				d(&found[i], &options[i])
			}
		}
		return options
	}

	keyType := t.FieldByIndex(key.Index).Type

	return Records{
		KeysOf: func(stored jsontext.Value) ([]string, error) {
			var found []R
			if len(stored) > 0 {
				if err := json.Unmarshal(stored, &found); err != nil {
					return nil, err
				}
			}
			slices.SortFunc(found, func(a, b R) int {
				return compareKeys(reflect.ValueOf(a).FieldByIndex(key.Index), reflect.ValueOf(b).FieldByIndex(key.Index))
			})
			keys := make([]string, len(found))
			for i, option := range of(found) {
				keys[i] = option.Value
			}
			return keys, nil
		},
		Parse: func(keys []string) ([]any, error) {
			parsed := make([]any, len(keys))
			for i, text := range keys {
				value := reflect.New(keyType)
				if keyType.Kind() == reflect.String {
					value.Elem().SetString(text)
				} else if err := json.Unmarshal([]byte(text), value.Interface()); err != nil {
					return nil, fmt.Errorf("%q isn't a key of %s: %w", text, t, err)
				}
				parsed[i] = value.Elem().Interface()
			}
			return parsed, nil
		},
		Options: func(ctx context.Context, query OptionsQuery) ([]schema.SelectOption, error) {
			b := model.Query[R]()
			if base, ok := query.Base.(*model.Builder[R]); ok {
				b = base
			}
			b = Search(ctx, b, []string{titleColumn}, nil, query.Search)
			found, err := OrderBy(ctx, b, titleColumn, false).Limit(cmp.Or(query.Limit, optionsLimit)).Get(ctx)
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

// compareKeys orders two keys of one type as their column does: integers by
// value, and any other key by its text.
func compareKeys(a, b reflect.Value) int {
	switch a.Kind() {
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		return cmp.Compare(a.Int(), b.Int())
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64:
		return cmp.Compare(a.Uint(), b.Uint())
	default:
		return cmp.Compare(fmt.Sprint(a.Interface()), fmt.Sprint(b.Interface()))
	}
}
