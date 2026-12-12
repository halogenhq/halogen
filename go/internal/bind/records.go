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
// most, as the user narrows them by typing, unless a select sets its own.
const optionsLimit = 50

// Records finds a related model's records as the options of a select or a
// select filter: each record's key, shown by its title column.
type Records struct {
	// Options finds the records whose searched columns contain the query's
	// search, in the title's order.
	Options func(ctx context.Context, query OptionsQuery) ([]schema.SelectOption, error)
	// Labels finds the records of the keys values.
	Labels func(ctx context.Context, values []string) ([]schema.SelectOption, error)
	// KeysOf returns the keys of the records in stored, a JSON list of them
	// as a loaded relationship writes it, as text, in the keys' order.
	KeysOf func(stored jsontext.Value) ([]string, error)
	// Parse converts keys, as text, to the key's type.
	Parse func(keys []string) ([]any, error)
	// Holds, for options that a function narrows, reports whether each of
	// keys, which are distinct, is a record of base, the related model's
	// query that the options keep to, or of all its records for nil, that
	// the function keeps for the user on ctx.
	Holds func(ctx context.Context, base any, keys []any) (bool, error)
}

// Choices are how a select or a filter offers R's records: by Title, one of
// R's columns, which the search looks in unless Search names others, each
// labelled by Label, or else by its title, and passed through Decorate,
// which may give it a description or an image of the record, Limit of them
// at most, or 50, of those that Narrow keeps, if set.
type Choices[R any] struct {
	Title    string
	Search   []string
	Label    func(record *R) string
	Decorate []func(record *R, option *schema.SelectOption)
	Limit    int
	Narrow   func(ctx context.Context, query *model.Builder[R]) *model.Builder[R]
}

// NewRecords returns the options of R's records that choices describe.
func NewRecords[R any](choices Choices[R]) (Records, error) {
	t := reflect.TypeFor[R]()
	key, err := model.KeyField(t)
	if err != nil {
		return Records{}, err
	}
	var keyColumn string
	var title []int
	columns := map[string]bool{}
	for _, field := range db.Fields(t) {
		if slices.Equal(field.Index, key.Index) {
			keyColumn = field.Column
		}
		if field.Column == choices.Title {
			title = field.Index
		}
		columns[field.Column] = true
	}
	if title == nil {
		return Records{}, fmt.Errorf("%s has no %s column to show its records by", t, choices.Title)
	}
	searched := Searched{Columns: []string{choices.Title}}
	if len(choices.Search) > 0 {
		searched.Columns = choices.Search
	}
	_, text := Columns(t)
	for _, column := range searched.Columns {
		if !columns[column] {
			return Records{}, fmt.Errorf("%s has no %s column to search its records by", t, column)
		}
		if !slices.Contains(text, column) {
			searched.Exact = append(searched.Exact, column)
		}
	}
	if choices.Limit < 0 {
		return Records{}, fmt.Errorf("a select loads %d options at a time: it loads one at least", choices.Limit)
	}
	limit := cmp.Or(choices.Limit, optionsLimit)
	of := func(found []R) []schema.SelectOption {
		options := make([]schema.SelectOption, len(found))
		for i := range found {
			record := reflect.ValueOf(&found[i]).Elem()
			options[i] = schema.SelectOption{
				Value: fmt.Sprint(record.FieldByIndex(key.Index).Interface()),
				Label: fmt.Sprint(record.FieldByIndex(title).Interface()),
			}
			if choices.Label != nil {
				options[i].Label = choices.Label(&found[i])
			}
			for _, d := range choices.Decorate {
				d(&found[i], &options[i])
			}
		}
		return options
	}
	// base returns the related model's query that the options keep to.
	base := func(ctx context.Context, from any) *model.Builder[R] {
		b := model.Query[R]()
		if scoped, ok := from.(*model.Builder[R]); ok {
			b = scoped
		}
		if choices.Narrow != nil {
			b = choices.Narrow(ctx, b)
		}
		return b
	}

	keyType := t.FieldByIndex(key.Index).Type

	records := Records{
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
			b, _, err := Search(ctx, base(ctx, query.Base), searched, query.Search)
			if err != nil {
				return nil, err
			}
			found, err := OrderBy(ctx, b, choices.Title, false).Limit(cmp.Or(query.Limit, limit)).Get(ctx)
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
	}
	if choices.Narrow != nil {
		records.Holds = func(ctx context.Context, from any, keys []any) (bool, error) {
			count, err := base(ctx, from).WhereIn(keyColumn, keys).Count(ctx)
			return count == len(keys), err
		}
	}

	return records, nil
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
