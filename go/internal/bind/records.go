package bind

import (
	"cmp"
	"context"
	"encoding"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/pagination"

	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// The user narrows them by typing.
const optionsLimit = 50

// Records finds a related model's records as the options of a select or a
// select filter: each record's key, shown by its title column.
type Records struct {
	// Options finds the records whose searched columns contain the query's
	// search, in the title's order.
	Options func(ctx context.Context, query OptionsQuery) ([]schema.SelectOption, error)
	// Page finds the page of those options that page numbers, as many to a
	// page as Options finds, with the total.
	Page func(ctx context.Context, query OptionsQuery, page pagination.Page) (*pagination.Paginator[schema.SelectOption], error)
	// Labels finds the records of base that the keys values name and the
	// options keep, in the order of values. Base is the related model's query
	// that the options keep to, as Holds takes it.
	Labels func(ctx context.Context, base rows.Rows, values []string) ([]schema.SelectOption, error)
	// KeysOf returns the keys of the records in stored, a JSON list of them
	// as a loaded relationship writes it, as text, in the keys' order.
	KeysOf func(stored jsontext.Value) ([]string, error)
	// Parse converts keys, as text, to the key's type.
	Parse func(keys []string) ([]any, error)
	// Holds, for options that a function narrows, reports whether each of
	// keys, which are distinct, is a record of base, the related model's
	// query that the options keep to, or of all its records for nil, that
	// the function keeps for the user on ctx.
	Holds func(ctx context.Context, base rows.Rows, keys []any) (bool, error)
	// Offered returns the records of the query's Base that the options
	// offer, in Base's order, for a table that lists them.
	Offered func(ctx context.Context, query OptionsQuery) rows.Rows
	// Of returns the options of records, in their order.
	Of func(ctx context.Context, records []any) []schema.SelectOption
}

// Choices are how a select or a filter offers Model's records: by Title, one
// of its columns, which the search looks in unless Search names others, each
// labelled by Label, or else by its title, and passed through Decorate,
// which may give it a description or an image of the record, Limit of them
// at most, or 50, of those that Narrow keeps, if set.
type Choices struct {
	Model    rows.Model
	Title    string
	Search   []string
	Label    func(ctx context.Context, record any) string
	Decorate []func(ctx context.Context, record any, option *schema.SelectOption)
	Limit    int
	Narrow   func(ctx context.Context, query rows.Rows) rows.Rows
	// IgnoreRecord leaves out the record that the query's Record names.
	IgnoreRecord bool
}

// NewRecords returns the options that choices describe.
func NewRecords(choices Choices) (Records, error) {
	t := choices.Model.Type()
	key, err := model.KeyField(t)
	if err != nil {
		return Records{}, err
	}
	var keyColumn, routeColumn string
	var title []int
	routed, routeKey := key.Index, ""
	if named, ok := choices.Model.New().(interface{ RouteKeyName() string }); ok {
		routeKey = named.RouteKeyName()
	}
	columns := map[string]bool{}
	for _, field := range db.Fields(t) {
		if slices.Equal(field.Index, key.Index) {
			keyColumn = field.Column
			routeColumn = cmp.Or(routeColumn, field.Column)
		}
		if field.Column == choices.Title {
			title = field.Index
		}
		if field.Column == routeKey {
			routed, routeColumn = field.Index, field.Column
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
	_, text, _ := Columns(t)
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
	of := func(ctx context.Context, found []any) []schema.SelectOption {
		translations, translated := TranslationsOf(ctx)
		translated = translated && translations.IsTranslatable(choices.Model.New(), choices.Title)
		options := make([]schema.SelectOption, len(found))
		for i, held := range found {
			record := reflect.ValueOf(held).Elem()
			options[i].Value = fmt.Sprint(record.FieldByIndex(key.Index).Interface())
			switch {
			case choices.Label != nil:
				options[i].Label = choices.Label(ctx, held)
			case translated:
				options[i].Label = translatedTitle(ctx, translations, held, choices.Title)
			default:
				options[i].Label = fmt.Sprint(record.FieldByIndex(title).Interface())
			}
			for _, d := range choices.Decorate {
				d(ctx, held, &options[i])
			}
		}
		return options
	}
	// base returns the related model's query that the options keep to.
	base := func(ctx context.Context, from rows.Rows) rows.Rows {
		if from == nil {
			from = choices.Model.Query()
		}
		if choices.Narrow != nil {
			return choices.Narrow(ctx, from)
		}
		return from
	}
	// sorted orders the records that q finds by title, then by key: two that
	// share a title keep their places from one page to the next.
	sorted := func(ctx context.Context, q rows.Rows) rows.Rows {
		return OrderByTitle(ctx, q, choices.Model.New(), choices.Title).OrderByDirection(keyColumn, db.Asc)
	}
	// others returns the records of q without the one that query names, for
	// options that leave it out.
	others := func(q rows.Rows, query OptionsQuery) rows.Rows {
		if choices.IgnoreRecord && query.Record != "" {
			if key, err := ParseKey(query.Record, t.FieldByIndex(routed).Type); err == nil {
				return q.Where(routeColumn, "!=", key)
			}
		}
		return q
	}

	matching := func(ctx context.Context, query OptionsQuery) (rows.Rows, error) {
		q, _, err := Search(ctx, base(ctx, query.Base), searched.through(query.Trigrams).translated(ctx, choices.Model.New()), query.Search)
		if err != nil {
			return nil, err
		}
		return others(q, query), nil
	}

	records := Records{
		KeysOf: func(stored jsontext.Value) ([]string, error) {
			if len(stored) == 0 {
				return []string{}, nil
			}
			found, err := choices.Model.Decode(stored)
			if err != nil {
				return nil, err
			}
			slices.SortFunc(found, func(a, b any) int {
				return compareKeys(reflect.ValueOf(a).Elem().FieldByIndex(key.Index), reflect.ValueOf(b).Elem().FieldByIndex(key.Index))
			})
			keys := make([]string, len(found))
			// The keys alone, whose labels nothing reads.
			for i, option := range of(context.Background(), found) {
				keys[i] = option.Value
			}
			return keys, nil
		},
		Parse: func(keys []string) ([]any, error) {
			parsed := make([]any, len(keys))
			for i, text := range keys {
				key, err := ParseKey(text, t.FieldByIndex(key.Index).Type)
				if err != nil {
					return nil, fmt.Errorf("%q isn't a key of %s: %w", text, t, err)
				}
				parsed[i] = key
			}
			return parsed, nil
		},
		Options: func(ctx context.Context, query OptionsQuery) ([]schema.SelectOption, error) {
			q, err := matching(ctx, query)
			if err != nil {
				return nil, err
			}
			found, err := sorted(ctx, q).Limit(cmp.Or(query.Limit, limit)).Get(ctx)
			return of(ctx, found), err
		},
		Page: func(ctx context.Context, query OptionsQuery, page pagination.Page) (*pagination.Paginator[schema.SelectOption], error) {
			q, err := matching(ctx, query)
			if err != nil {
				return nil, err
			}
			page.Size = cmp.Or(query.Limit, limit)
			found, err := sorted(ctx, q).Paginate(ctx, page)
			if err != nil {
				return nil, err
			}
			return pagination.New(of(ctx, found.Items()), found.Total(), page), nil
		},
		Labels: func(ctx context.Context, from rows.Rows, values []string) ([]schema.SelectOption, error) {
			keys := ParsedKeys(values, t.FieldByIndex(key.Index).Type)
			if len(keys) == 0 {
				return nil, nil
			}
			found, err := base(ctx, from).WhereIn(keyColumn, keys).Get(ctx)
			if err != nil {
				return nil, err
			}
			options := of(ctx, found)
			slices.SortStableFunc(options, func(a, b schema.SelectOption) int {
				return cmp.Compare(slices.Index(values, a.Value), slices.Index(values, b.Value))
			})
			return options, nil
		},
		Offered: func(ctx context.Context, query OptionsQuery) rows.Rows {
			offered := query.Base
			if choices.Narrow != nil {
				// An order that the function adds would come before the table's.
				offered = offered.WhereIn(keyColumn, choices.Narrow(ctx, query.Base).Select(keyColumn))
			}
			return others(offered, query)
		},
		Of: of,
	}
	if choices.Narrow != nil {
		records.Holds = func(ctx context.Context, from rows.Rows, keys []any) (bool, error) {
			count, err := base(ctx, from).WhereIn(keyColumn, keys).Count(ctx)
			return count == len(keys), err
		}
	}

	return records, nil
}

// ParseKey returns text, a key as a request or a route sends it, as a key of
// the type of: as it is for a string, through UnmarshalText for a type that
// reads text, such as a UUID, and as JSON otherwise, such as a number.
func ParseKey(text string, of reflect.Type) (any, error) {
	value := reflect.New(of)
	decoder, decodes := value.Interface().(encoding.TextUnmarshaler)
	switch {
	case of.Kind() == reflect.String:
		value.Elem().SetString(text)
	case decodes:
		if err := decoder.UnmarshalText([]byte(text)); err != nil {
			return nil, err
		}
	// JSON's null leaves any type as it is.
	case strings.TrimSpace(text) == "null":
		return nil, fmt.Errorf("%q is no %s", text, of)
	default:
		if err := json.Unmarshal([]byte(text), value.Interface()); err != nil {
			return nil, err
		}
	}

	return value.Elem().Interface(), nil
}

// ParsedKeys returns texts as keys of the type of, without those that are none,
// which a database may refuse to compare with one.
func ParsedKeys(texts []string, of reflect.Type) []any {
	var keys []any
	for _, text := range texts {
		if key, err := ParseKey(text, of); err == nil {
			keys = append(keys, key)
		}
	}

	return keys
}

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
