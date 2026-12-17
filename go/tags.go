package tags

import (
	"context"
	"fmt"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	spatie "github.com/spatie/laravel-tags-go"
)

// The field's component, a custom element of the plugin's module.
const component = "SpatieTagsInput"

// Choice is a tag that a field holds: one that exists by its ID, with its
// name in the reader's locale, or one to create by its Name alone, in the
// locale of the user who saves.
type Choice struct {
	ID   int64  `json:"id,omitzero"`
	Name string `json:"name"`
}

// Tags names the tags of one type of the model M, which a field writes and a
// column and an entry read: Spatie's tags of that type, assigned in its
// taggables table.
type Tags[M any] struct {
	tagType *string
	creates func(ctx context.Context) (bool, error)
}

// OfType returns the tags of tagType, such as topic, the only ones that a
// field of them attaches.
func OfType[M any](tagType string) *Tags[M] {
	return &Tags[M]{tagType: &tagType}
}

// Untyped returns the tags without a type.
func Untyped[M any]() *Tags[M] {
	return &Tags[M]{}
}

// CreatesTagsFor lets the users whom ability allows create a tag by typing a
// name that the type has none of. Everyone else chooses among the tags that
// exist.
func (t *Tags[M]) CreatesTagsFor[U any](ability func() auth.Ability[U]) *Tags[M] {
	t.creates = func(ctx context.Context) (bool, error) {
		user := auth.User[U](ctx)
		if user == nil {
			return false, nil
		}
		return auth.Allows(ctx, user, ability())
	}

	return t
}

// Input returns the field that writes these tags, over field, a pointer to
// the model's field tagged db:"-" that holds them.
func (t *Tags[M]) Input(field *[]Choice) *form.CustomField {
	return form.NewRelatedCustomField[M](field, component, t)
}

// Column returns a column of the names of these tags that each record
// carries, as badges in the reader's locale, read for a page's records at
// once, under name, which also gives its label.
func (t *Tags[M]) Column(name string) *table.TextColumn {
	return table.NewLoadedTextColumn(name, keyOf[M], t.names).Badge()
}

// Entry returns an entry of the names of these tags that the record carries,
// as badges in the reader's locale, under name.
func (t *Tags[M]) Entry(name string) *entries.TextEntry {
	return entries.NewLoadedTextEntry(name, keyOf[M], t.names).Badge()
}

func keyOf[M any](record *M) int64 {
	key, _ := strconv.ParseInt(fmt.Sprint(model.Keys([]M{*record})[0]), 10, 64)
	return key
}

func (t *Tags[M]) selection(locale string) spatie.Selection {
	return spatie.Selection{Type: t.tagType, Locale: locale}
}

// The tag's name in locale, or in the first locale that has one.
func nameOf(tag spatie.Tag, locale string) string {
	if name, ok := tag.Name.V[locale]; ok {
		return name
	}
	locales := make([]string, 0, len(tag.Name.V))
	for other := range tag.Name.V {
		locales = append(locales, other)
	}
	slices.Sort(locales)
	if len(locales) == 0 {
		return ""
	}
	return tag.Name.V[locales[0]]
}

// The tags of this type that each of keys carries, in Spatie's order.
func (t *Tags[M]) assigned(ctx context.Context, keys []int64, locale string) (map[int64][]Choice, error) {
	manager := spatie.From(ctx)
	pivots := spatie.SQLPivots{Table: "taggables", MorphName: "taggable"}
	type pair struct {
		Owner int64 `db:"taggable_id"`
		Tag   int64 `db:"tag_id"`
	}
	pairs, err := db.Table(pivots.Table).Select("taggable_id", "tag_id").
		WhereEq("taggable_type", model.MorphName[M]()).WhereIn("taggable_id", keys).Get[pair](ctx)
	if err != nil {
		return nil, err
	}
	ids := make([]int64, 0, len(pairs))
	for _, p := range pairs {
		ids = append(ids, p.Tag)
	}
	found, err := manager.Query(t.selection(locale)).WhereIn("id", ids).Get(ctx)
	if err != nil {
		return nil, err
	}
	assigned := map[int64][]Choice{}
	for _, tag := range found {
		for _, p := range pairs {
			if p.Tag == tag.ID {
				assigned[p.Owner] = append(assigned[p.Owner], Choice{ID: tag.ID, Name: nameOf(tag, locale)})
			}
		}
	}

	return assigned, nil
}

func (t *Tags[M]) names(ctx context.Context, keys []int64) (map[int64][]string, error) {
	assigned, err := t.assigned(ctx, keys, i18n.Locale(ctx))
	if err != nil {
		return nil, err
	}
	names := make(map[int64][]string, len(assigned))
	for key, chosen := range assigned {
		for _, tag := range chosen {
			names[key] = append(names[key], tag.Name)
		}
	}

	return names, nil
}

// Load returns the tags of this type that each of records carries.
func (t *Tags[M]) Load(ctx context.Context, records []*M) ([][]Choice, error) {
	keys := make([]int64, len(records))
	for i, record := range records {
		keys[i] = keyOf(record)
	}
	assigned, err := t.assigned(ctx, keys, i18n.Locale(ctx))
	if err != nil {
		return nil, err
	}
	loaded := make([][]Choice, len(records))
	for i, key := range keys {
		loaded[i] = assigned[key]
	}

	return loaded, nil
}

// Search returns the tags of this type whose names in the reader's locale
// hold search, with % and _ taken as letters, a page at a time.
func (t *Tags[M]) Search(ctx context.Context, search string) ([]schema.SelectOption, error) {
	locale := i18n.Locale(ctx)
	found, err := spatie.From(ctx).Query(t.selection(locale)).WhereContains("name->"+locale, search).Limit(50).Get(ctx)
	if err != nil {
		return nil, err
	}
	options := make([]schema.SelectOption, len(found))
	for i, tag := range found {
		options[i] = form.Option(strconv.FormatInt(tag.ID, 10), nameOf(tag, locale))
	}

	return options, nil
}

// Labels returns the tags of this type of keys, in the reader's locale.
func (t *Tags[M]) Labels(ctx context.Context, keys []string) ([]schema.SelectOption, error) {
	ids := make([]int64, 0, len(keys))
	for _, key := range keys {
		if id, err := strconv.ParseInt(key, 10, 64); err == nil {
			ids = append(ids, id)
		}
	}
	locale := i18n.Locale(ctx)
	found, err := spatie.From(ctx).Query(t.selection(locale)).WhereIn("id", ids).Get(ctx)
	if err != nil {
		return nil, err
	}
	options := make([]schema.SelectOption, len(found))
	for i, tag := range found {
		options[i] = form.Option(strconv.FormatInt(tag.ID, 10), nameOf(tag, locale))
	}

	return options, nil
}

// Save writes the tags of this type that value holds on record, creating a
// new one for a user whom the field lets, and returns the change of their
// names.
func (t *Tags[M]) Save(ctx context.Context, record *M, value []Choice, save *form.Save) (*form.Change, error) {
	locale := i18n.Locale(ctx)
	if err := t.check(ctx, value, save.Field, locale); err != nil {
		return nil, err
	}
	key := keyOf(record)
	before, err := t.assigned(ctx, []int64{key}, locale)
	if err != nil {
		return nil, err
	}
	refs := make([]spatie.Ref, len(value))
	for i, tag := range value {
		if tag.ID != 0 {
			refs[i] = spatie.Ref{ID: tag.ID}
		} else {
			refs[i] = spatie.Ref{Name: strings.TrimSpace(tag.Name)}
		}
	}
	tagged, err := spatie.For(ctx, record)
	if err != nil {
		return nil, err
	}
	if err := tagged.SyncWithType(ctx, refs, t.selection(locale)); err != nil {
		return nil, err
	}
	after, err := t.assigned(ctx, []int64{key}, locale)
	if err != nil {
		return nil, err
	}
	old, current := namesOf(before[key]), namesOf(after[key])
	if slices.Equal(old, current) {
		return nil, nil
	}

	return &form.Change{Old: old, New: current}, nil
}

func namesOf(tags []Choice) []string {
	names := make([]string, len(tags))
	for i, tag := range tags {
		names[i] = tag.Name
	}
	return names
}

// check refuses a tag of another type, and a new one from a user whom the
// field doesn't let create tags, as the field's errors by the tag's place.
func (t *Tags[M]) check(ctx context.Context, value []Choice, field, locale string) error {
	creates := false
	if t.creates != nil && slices.ContainsFunc(value, func(tag Choice) bool { return tag.ID == 0 }) {
		var err error
		if creates, err = t.creates(ctx); err != nil {
			return err
		}
	}
	var ids []int64
	for _, tag := range value {
		if tag.ID != 0 {
			ids = append(ids, tag.ID)
		}
	}
	known, err := spatie.From(ctx).Query(t.selection(locale)).WhereIn("id", ids).Pluck[int64](ctx, "id")
	if err != nil {
		return err
	}
	var invalid validation.Errors
	for at, tag := range value {
		key := field + "." + strconv.Itoa(at)
		switch {
		case tag.ID != 0 && !slices.Contains(known, tag.ID):
			invalid.Add(key, "The tag isn't one of this field's.")
		case tag.ID == 0 && strings.TrimSpace(tag.Name) == "":
			invalid.Add(key, "A new tag needs a name.")
		case tag.ID == 0 && !creates:
			invalid.Add(key, "Choose one of the tags that exist.")
		}
	}
	if len(invalid) == 0 {
		return nil
	}

	return &web.InputError{Fields: invalid}
}
