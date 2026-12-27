package tags

import (
	"cmp"
	"context"
	"fmt"
	"os"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/tenancy"

	spatie "github.com/spatie/laravel-tags-go"
)

// The most tags that a search finds at once.
const mostFound = 50

// Tags names the tags of one type of the model M, which a field writes and a
// column, an entry and a filter read: Spatie's tags of that type, assigned
// in its taggables table. Under a tenant, the type is the tenant's own,
// topic:Publication:3, unless the plugin shares it with SharedType.
type Tags[M any] struct {
	tagType *string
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

// Input returns the field that writes these tags, over field, a pointer to
// the model's field tagged db:"-" that holds their names. It takes only the
// tags that exist, unless its NewTagsFor lets the user create others.
func (t *Tags[M]) Input(field *[]string) *form.TagsInput {
	return form.NewRelatedTagsInput[M](field, t).WithoutNewTags()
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

// Filter returns a filter of the records that carry any of the chosen tags
// of this type, as Spatie's Filter with Any keeps them, under name, in a
// panel whose users are Us: topics.Filter[models.User]("topics"). It offers
// this type's tags, found as the user types and named in the reader's
// locale, and a tag of another type in the URL filters by nothing.
func (t *Tags[M]) Filter[U any](name string) *table.QuerySelectFilter {
	return filterOf[M, U](t, name, false)
}

// FilterMatchingAll returns a filter of the records that carry every one of
// the chosen tags of this type, as Spatie's Filter with All keeps them, under
// name, in a panel whose users are Us, as Filter offers them.
func (t *Tags[M]) FilterMatchingAll[U any](name string) *table.QuerySelectFilter {
	return filterOf[M, U](t, name, true)
}

func filterOf[M, U any](t *Tags[M], name string, all bool) *table.QuerySelectFilter {
	return table.NewQuerySelectFilter(name).
		Multiple().
		SearchResultsFunc(t.found).
		OptionLabelsFunc(t.labelled).
		QueryFunc(func(_ context.Context, query *model.Builder[M], _ *U, values []string) (*model.Builder[M], error) {
			ids := idsOf(values)
			pivots, morph, key := pivotsOf(), model.MorphName[M](), keyColumn[M]()
			if !all {
				return query.WhereIn(key, pivots.Owners(morph, ids)), nil
			}
			for _, id := range ids {
				query = query.WhereIn(key, pivots.Owners(morph, []int64{id}))
			}
			return query, nil
		})
}

// The assignments' table and its owner columns, which Spatie's port reads
// from TAGS_TABLE and TAGS_MORPH_NAME, as the application copies them from
// its .env.
func pivotsOf() spatie.SQLPivots {
	return spatie.SQLPivots{
		Table:     cmp.Or(os.Getenv("TAGS_TABLE"), "taggables"),
		MorphName: cmp.Or(os.Getenv("TAGS_MORPH_NAME"), "taggable"),
	}
}

// Problems refuses a model whose key isn't an integer, which Spatie's
// taggables can't hold, at the panel's boot.
func (t *Tags[M]) Problems() []string {
	field, err := model.KeyField(reflect.TypeFor[M]())
	if err != nil {
		return []string{err.Error()}
	}
	if field.Type.Kind() >= reflect.Int && field.Type.Kind() <= reflect.Uint64 {
		return nil
	}

	return []string{fmt.Sprintf("%s's key is a %s, which Spatie's taggables can't hold: tag a model with an integer key", reflect.TypeFor[M]().Name(), field.Type)}
}

// The column of M's key, which its db tag names or its field's name gives.
func keyColumn[M any]() string {
	field, err := model.KeyField(reflect.TypeFor[M]())
	if err != nil {
		return "id"
	}
	if name, _, _ := strings.Cut(field.Tag.Get("db"), ","); name != "" && name != "-" {
		return name
	}

	return str.Snake(field.Name)
}

func keyOf[M any](record *M) int64 {
	key, _ := strconv.ParseInt(fmt.Sprint(model.Keys([]M{*record})[0]), 10, 64)
	return key
}

func idsOf(keys []string) []int64 {
	ids := make([]int64, 0, len(keys))
	for _, key := range keys {
		if id, err := strconv.ParseInt(key, 10, 64); err == nil {
			ids = append(ids, id)
		}
	}

	return ids
}

// storedType returns the type that the tags are stored under for ctx's
// request.
func (t *Tags[M]) storedType(ctx context.Context) *string {
	return stored(ctx, t.tagType, isShared(ctx, t.tagType))
}

func (t *Tags[M]) selection(ctx context.Context, locale string) spatie.Selection {
	return spatie.Selection{Type: t.storedType(ctx), Locale: locale}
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

// A tag that a record carries, with its name in the reader's locale.
type assignedTag struct {
	id   int64
	name string
}

// The tags of this type that each of keys carries, in Spatie's order.
func (t *Tags[M]) assigned(ctx context.Context, keys []int64, locale string) (map[int64][]assignedTag, error) {
	pivots := pivotsOf()
	type pair struct {
		Owner int64 `db:"owner"`
		Tag   int64 `db:"tag_id"`
	}
	pairs, err := db.Table(pivots.Table).Select(pivots.MorphName+"_id as owner", "tag_id").
		WhereEq(pivots.MorphName+"_type", model.MorphName[M]()).WhereIn(pivots.MorphName+"_id", keys).Get[pair](ctx)
	if err != nil {
		return nil, err
	}
	ids := make([]int64, 0, len(pairs))
	for _, p := range pairs {
		ids = append(ids, p.Tag)
	}
	tags, err := spatie.From(ctx).Query(t.selection(ctx, locale)).WhereIn("id", ids).Get(ctx)
	if err != nil {
		return nil, err
	}
	assigned := map[int64][]assignedTag{}
	for _, tag := range tags {
		for _, p := range pairs {
			if p.Tag == tag.ID {
				assigned[p.Owner] = append(assigned[p.Owner], assignedTag{tag.ID, nameOf(tag, locale)})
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
		names[key] = namesOf(chosen)
	}

	return names, nil
}

// Load returns the names of the tags of this type that each of records
// carries.
func (t *Tags[M]) Load(ctx context.Context, records []*M) ([][]string, error) {
	keys := make([]int64, len(records))
	for i, record := range records {
		keys[i] = keyOf(record)
	}
	names, err := t.names(ctx, keys)
	if err != nil {
		return nil, err
	}
	loaded := make([][]string, len(records))
	for i, key := range keys {
		loaded[i] = names[key]
	}

	return loaded, nil
}

// Search returns the names of this type's first tags whose names in the
// reader's locale hold search, with % and _ taken as letters.
func (t *Tags[M]) Search(ctx context.Context, search string) ([]schema.SelectOption, error) {
	options, err := t.found(ctx, search)
	for i := range options {
		options[i].Value = options[i].Label
	}

	return options, err
}

// Labels returns the names of this type's tags whose name or slug in the
// reader's locale is one of names.
func (t *Tags[M]) Labels(ctx context.Context, names []string) ([]schema.SelectOption, error) {
	matching, err := t.matching(ctx, names)
	if err != nil {
		return nil, err
	}
	options := make([]schema.SelectOption, 0, len(matching))
	for _, name := range matching {
		options = append(options, schema.SelectOption{Value: name, Label: name})
	}

	return options, nil
}

// The names of this type's tags whose name or slug is one of names, by what names calls them.
func (t *Tags[M]) matching(ctx context.Context, names []string) (map[string]string, error) {
	if len(names) == 0 {
		return nil, nil
	}
	locale := i18n.Locale(ctx)
	tags, err := spatie.From(ctx).Matching(names, t.selection(ctx, locale)).Get(ctx)
	if err != nil {
		return nil, err
	}
	matching := make(map[string]string, len(names))
	for _, name := range names {
		for _, tag := range tags {
			if tag.Name.V[locale] == name || tag.Slug.V[locale] == name {
				matching[name] = nameOf(tag, locale)
				break
			}
		}
	}

	return matching, nil
}

// The options of a filter, by the tags' IDs.
func (t *Tags[M]) found(ctx context.Context, search string) ([]schema.SelectOption, error) {
	locale := i18n.Locale(ctx)
	tags, err := spatie.From(ctx).Query(t.selection(ctx, locale)).WhereContains("name->"+locale, search).Limit(mostFound).Get(ctx)
	if err != nil {
		return nil, err
	}

	return optionsOf(tags, locale), nil
}

func (t *Tags[M]) labelled(ctx context.Context, ids []string) ([]schema.SelectOption, error) {
	locale := i18n.Locale(ctx)
	tags, err := spatie.From(ctx).Query(t.selection(ctx, locale)).WhereIn("id", idsOf(ids)).Get(ctx)
	if err != nil {
		return nil, err
	}

	return optionsOf(tags, locale), nil
}

func optionsOf(tags []spatie.Tag, locale string) []schema.SelectOption {
	options := make([]schema.SelectOption, len(tags))
	for i, tag := range tags {
		options[i] = schema.SelectOption{Value: strconv.FormatInt(tag.ID, 10), Label: nameOf(tag, locale)}
	}

	return options
}

// Save writes the tags of this type that names call on record, and returns the
// change of their names. A name that the record holds stays its own tag, even
// one that has no name in the saving user's locale. Any other is the type's
// tag of that name or slug, or a new one.
func (t *Tags[M]) Save(ctx context.Context, record *M, names []string, _ *form.Save) (*form.Change, error) {
	locale := i18n.Locale(ctx)
	key := keyOf(record)
	before, err := t.assigned(ctx, []int64{key}, locale)
	if err != nil {
		return nil, err
	}
	refs := make([]spatie.Ref, 0, len(names))
	for _, name := range names {
		if name = strings.TrimSpace(name); name == "" {
			continue
		}
		ref := spatie.Ref{Name: name}
		if at := slices.IndexFunc(before[key], func(held assignedTag) bool { return held.name == name }); at >= 0 {
			ref = spatie.Ref{ID: before[key][at].id}
		}
		refs = append(refs, ref)
	}
	tagged, err := spatie.For(ctx, record)
	if err != nil {
		return nil, err
	}
	if err := tagged.SyncWithType(ctx, refs, t.selection(ctx, locale)); err != nil {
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

// Version compares names whatever their order, which is the type's own and which
// the Tags page changes.
func (t *Tags[M]) Version(names []string) any {
	return slices.Sorted(slices.Values(names))
}

// Replicate gives replica the source's tags of this type, which exist
// already, so it creates none.
func (t *Tags[M]) Replicate(ctx context.Context, source, replica *M, _ *form.Save) error {
	locale := i18n.Locale(ctx)
	key := keyOf(source)
	assigned, err := t.assigned(ctx, []int64{key}, locale)
	if err != nil {
		return err
	}
	refs := make([]spatie.Ref, len(assigned[key]))
	for i, tag := range assigned[key] {
		refs[i] = spatie.Ref{ID: tag.id}
	}
	tagged, err := spatie.For(ctx, replica)
	if err != nil {
		return err
	}

	return tagged.SyncWithType(ctx, refs, t.selection(ctx, locale))
}

// Import returns the tags that cell names, separated by commas, as
// "Rust, WebAssembly": each the name of the type's tag of that name or slug in
// the importing user's locale, or a new one.
func (t *Tags[M]) Import(ctx context.Context, cell string) ([]string, error) {
	names := []string{}
	for name := range strings.SplitSeq(cell, ",") {
		if name = strings.TrimSpace(name); name != "" && !slices.Contains(names, name) {
			names = append(names, name)
		}
	}
	matching, err := t.matching(ctx, names)
	if err != nil {
		return nil, err
	}
	for i, name := range names {
		names[i] = cmp.Or(matching[name], name)
	}

	return names, nil
}

func namesOf(tags []assignedTag) []string {
	names := make([]string, len(tags))
	for i, tag := range tags {
		names[i] = tag.name
	}
	return names
}

// stored returns the type that the tags of tagType are stored under for
// ctx's request: under a tenant, topic:Publication:3, or the tenant alone for
// the untyped tags, unless every tenant shares them, since Spatie's tags have
// no tenant column.
func stored(ctx context.Context, tagType *string, shared bool) *string {
	tenant, ok := tenancy.ID(ctx)
	if !ok || shared {
		return tagType
	}
	if tagType == nil {
		return &tenant
	}

	return new(*tagType + ":" + tenant)
}
