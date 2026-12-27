package featureflags

import (
	"context"
	"encoding"
	"fmt"
	"reflect"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"

	"go.laravel.com/db"
	"go.laravel.com/feature"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
)

// The most records that a search finds at once.
const mostFound = 50

// scope is a model that FeatureScope names, over the users U.
type scope[U User] interface {
	model() string
	hasColumn() bool
	// reads keeps resource if it is the model's, which says whom the user may
	// find.
	reads(resource halogen.PanelResource[U])
	hasResource() bool
	label(ctx context.Context) string
	// takes is the type that a flag for the model's records takes.
	takes() reflect.Type
	search(ctx context.Context, text string) ([]holder, error)
	byKey(ctx context.Context, keys []string) ([]holder, error)
	byStored(ctx context.Context, stored []string) ([]holder, error)
	switchAll(ctx context.Context, flag feature.Definition, to State) error
}

// holder is a record that a flag is on or off for, which the user may view.
type holder struct {
	key string
	// takes is the type that a flag for the record takes.
	takes reflect.Type
	// stored is how Laravel stores the record, such as "User|42".
	stored   string
	link     halogen.RecordLink
	switchTo func(ctx context.Context, flag feature.Definition, to State) error
}

// scopeOf is the scope of the model M, whose pointer S is what its flags take.
type scopeOf[M any, S interface {
	*M
	feature.Scope
}, U User] struct {
	column   string
	resource *halogen.Resource[M, U]
}

func (*scopeOf[M, S, U]) model() string { return reflect.TypeFor[M]().Name() }

func (s *scopeOf[M, S, U]) hasColumn() bool { return s.column != "" }

func (s *scopeOf[M, S, U]) reads(resource halogen.PanelResource[U]) {
	if found, ok := resource.(*halogen.Resource[M, U]); ok && s.resource == nil {
		s.resource = found
	}
}

func (s *scopeOf[M, S, U]) hasResource() bool { return s.resource != nil }

func (s *scopeOf[M, S, U]) label(ctx context.Context) string {
	label := s.resource.Labels().In(ctx).ModelLabel
	first, size := utf8.DecodeRuneInString(label)

	return string(unicode.ToUpper(first)) + label[size:]
}

func (*scopeOf[M, S, U]) takes() reflect.Type { return reflect.TypeFor[S]() }

func (s *scopeOf[M, S, U]) search(ctx context.Context, text string) ([]holder, error) {
	query, err := s.resource.ScopedQuery(ctx)
	if err != nil {
		return nil, err
	}
	records, err := query.WhereContainsIf(text != "", s.column, text).OrderBy(s.column).Limit(mostFound).Get(ctx)
	if err != nil {
		return nil, err
	}

	return s.viewable(ctx, records)
}

func (s *scopeOf[M, S, U]) byKey(ctx context.Context, keys []string) ([]holder, error) {
	var typed []any
	for _, text := range keys {
		if key, ok := keyOf[M](text); ok {
			typed = append(typed, key)
		}
	}
	if len(typed) == 0 {
		return nil, nil
	}
	query, err := s.resource.ScopedQuery(ctx)
	if err != nil {
		return nil, err
	}
	records, err := query.FindMany(ctx, typed)
	if err != nil {
		return nil, err
	}

	return s.viewable(ctx, records)
}

// A model may store something else than its key, so a record that the key finds
// is the holder only if it stores the same text.
func (s *scopeOf[M, S, U]) byStored(ctx context.Context, stored []string) ([]holder, error) {
	kind, _, ok := strings.Cut(S(new(M)).FeatureScope(), "|")
	if !ok {
		return nil, nil
	}
	asked := map[string]bool{}
	var keys []string
	for _, text := range stored {
		if key, ok := strings.CutPrefix(text, kind+"|"); ok {
			asked[text] = true
			keys = append(keys, key)
		}
	}
	found, err := s.byKey(ctx, keys)
	if err != nil {
		return nil, err
	}
	var holders []holder
	for _, holder := range found {
		if asked[holder.stored] {
			holders = append(holders, holder)
		}
	}

	return holders, nil
}

func (s *scopeOf[M, S, U]) switchAll(ctx context.Context, definition feature.Definition, to State) error {
	flag, ok := definition.(*feature.Flag[S, bool])
	if !ok {
		return errOther(definition)
	}
	switch to {
	case StateOn:
		return feature.ForEveryone().Activate(ctx, flag)
	case StateOff:
		return feature.ForEveryone().Deactivate(ctx, flag)
	}

	return feature.ForEveryone().Forget(ctx, flag)
}

func (s *scopeOf[M, S, U]) viewable(ctx context.Context, records []M) ([]holder, error) {
	if len(records) == 0 {
		return nil, nil
	}
	keys := make([]string, len(records))
	for i, key := range model.Keys(records) {
		keys[i] = fmt.Sprint(key)
	}
	links, err := halogen.RecordLinks(ctx, model.MorphName[M](), keys)
	if err != nil {
		return nil, err
	}
	var holders []holder
	for i := range records {
		link, ok := links[keys[i]]
		if !ok {
			continue
		}
		record := S(&records[i])
		holders = append(holders, holder{
			key: keys[i], takes: s.takes(), stored: record.FeatureScope(), link: link,
			switchTo: func(ctx context.Context, flag feature.Definition, to State) error {
				return storeFor(ctx, record, flag, to)
			},
		})
	}

	return holders, nil
}

// storeFor stores to for the record or the whole application, or forgets what
// is stored.
func storeFor[S feature.Scope](ctx context.Context, record S, definition feature.Definition, to State) error {
	flag, ok := definition.(*feature.Flag[S, bool])
	if !ok {
		return errOther(definition)
	}
	switch to {
	case StateOn:
		return feature.For(record).Activate(ctx, flag)
	case StateOff:
		return feature.For(record).Deactivate(ctx, flag)
	}

	return feature.For(record).Forget(ctx, flag)
}

func errOther(flag feature.Definition) error {
	return fmt.Errorf("featureflags: the flag %s takes another scope or isn't on or off", flag.Name())
}

// takenBy returns the type of what flag is for, and whether it is on or off.
// A definition gives neither, so both come from its Before, which takes the one
// and returns the other.
func takenBy(flag feature.Definition) (reflect.Type, bool) {
	before, _ := reflect.TypeOf(flag).MethodByName("Before")
	hook := before.Type.In(1)

	return hook.In(1), hook.Out(0) == reflect.TypeFor[bool]()
}

// scopeAt returns the position of the scope whose records flag is for, or -1.
func (p *Plugin[U]) scopeAt(flag feature.Definition) int {
	taken, _ := takenBy(flag)
	for i, scope := range p.scopes {
		if scope.takes() == taken {
			return i
		}
	}

	return -1
}

// named returns the records behind what Laravel stores that the user may view.
func (p *Plugin[U]) named(ctx context.Context, stored []string) (map[string]holder, error) {
	named := map[string]holder{}
	for _, scope := range p.scopes {
		holders, err := scope.byStored(ctx, stored)
		if err != nil {
			return nil, err
		}
		for _, holder := range holders {
			named[holder.stored] = holder
		}
	}

	return named, nil
}

// picked returns the record that the picker's option names and the position of
// its scope, or false.
func (p *Plugin[U]) picked(ctx context.Context, option string) (holder, int, bool, error) {
	position, key, _ := strings.Cut(option, "|")
	at, err := strconv.Atoi(position)
	if err != nil || at < 0 || at >= len(p.scopes) {
		return holder{}, 0, false, nil
	}
	found, err := p.scopes[at].byKey(ctx, []string{key})
	if err != nil || len(found) == 0 {
		return holder{}, 0, false, err
	}

	return found[0], at, true, nil
}

// columnOf returns the column of the field that column points to, or "".
func columnOf[M, V any](column func(m *M) *V) string {
	record := new(M)
	field := column(record)
	for _, mapped := range db.Fields(reflect.TypeFor[M]()) {
		if at, ok := mapped.Value(reflect.ValueOf(record).Elem()).Addr().Interface().(*V); ok && at == field {
			return mapped.Column
		}
	}

	return ""
}

// keyOf reads text as a key of the model M. A database such as PostgreSQL
// compares a number with nothing else.
func keyOf[M any](text string) (any, bool) {
	field, err := model.KeyField(reflect.TypeFor[M]())
	if err != nil {
		return nil, false
	}
	key := reflect.New(field.Type)
	if parsed, ok := key.Interface().(encoding.TextUnmarshaler); ok {
		err := parsed.UnmarshalText([]byte(text))

		return key.Elem().Interface(), err == nil
	}
	switch value := key.Elem(); value.Kind() {
	case reflect.String:
		value.SetString(text)
	case reflect.Int, reflect.Int32, reflect.Int64:
		number, err := strconv.ParseInt(text, 10, field.Type.Bits())
		if err != nil {
			return nil, false
		}
		value.SetInt(number)
	case reflect.Uint, reflect.Uint32, reflect.Uint64:
		number, err := strconv.ParseUint(text, 10, field.Type.Bits())
		if err != nil {
			return nil, false
		}
		value.SetUint(number)
	default:
		return nil, false
	}

	return key.Elem().Interface(), true
}
