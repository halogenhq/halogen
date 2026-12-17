package tags

import (
	"context"
	"fmt"
	"maps"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/str"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	spatie "github.com/spatie/laravel-tags-go"
)

// Page is the page of one type's tags, which Plugin.Page adds to the panel:
// the tags with how many records carry them, in the order that Spatie
// keeps, where the users whom User.CanManageTags lets rename a tag in each
// language, put the tags in order and delete one, which takes it off every
// record.
//
// Go's resources narrow their records with no request, so under a tenant the
// page lists a type that the plugin shares alone, as SharedType says.
type Page struct {
	tagType          *string
	slug             string
	modelLabel       string
	pluralModelLabel string
	group            string
	sort             *int
}

// NewPage returns the page of the tags of tagType, such as topic, at
// {panel}/topic-tags unless Slug says otherwise.
func NewPage(tagType string) *Page {
	return &Page{tagType: &tagType, slug: str.Kebab(tagType) + "-tags", modelLabel: tagType + " tag", pluralModelLabel: tagType + " tags"}
}

// NewUntypedPage returns the page of the tags without a type, at
// {panel}/tags.
func NewUntypedPage() *Page {
	return &Page{slug: "tags", modelLabel: "tag", pluralModelLabel: "tags"}
}

// Slug sets the page's URL segment in place of {type}-tags, one segment in
// kebab case, such as topics.
func (p *Page) Slug(slug string) *Page {
	p.slug = slug

	return p
}

// ModelLabel sets the name of one of the type's tags, such as topic.
func (p *Page) ModelLabel(label string) *Page {
	p.modelLabel = label

	return p
}

// PluralModelLabel sets the name of the type's tags, such as Topics, which
// the page's title and its navigation item follow.
func (p *Page) PluralModelLabel(label string) *Page {
	p.pluralModelLabel = label

	return p
}

// NavigationGroup files the page's navigation item under the application's
// sidebar group.
func (p *Page) NavigationGroup(group string) *Page {
	p.group = group

	return p
}

// NavigationSort sets the place of the page's navigation item among its
// group's.
func (p *Page) NavigationSort(sort int) *Page {
	p.sort = &sort

	return p
}

// resourceOf returns the page's resource in a panel of Us.
func resourceOf[U User](p *Page) *halogen.Resource[spatie.Tag, U] {
	tagType := p.tagType
	resource := halogen.For[U]().NewResource[spatie.Tag]().
		Slug(p.slug).
		ModelLabel(p.modelLabel).
		PluralModelLabel(p.pluralModelLabel).
		NavigationIcon(schema.IconTags).
		WithoutTenantScope().
		WithoutCreatePage().
		WithoutEditPage().
		WithoutViewPage().
		Policy(halogen.Policy[spatie.Tag, U]{
			ViewAny: func() auth.Ability[U] { return manages[U] },
			Create:  func() auth.Ability[U] { return nobody[U] },
			Update:  func(*spatie.Tag) auth.Ability[U] { return nobody[U] },
			Delete:  func(*spatie.Tag) auth.Ability[U] { return manages[U] },
			Reorder: func() auth.Ability[U] { return manages[U] },
		}).
		QueryFunc(func(query *model.Builder[spatie.Tag], _ *U) *model.Builder[spatie.Tag] {
			return query.WhereNotDistinctFrom("type", tagType)
		}).
		// A title reads no request, so a tag goes by its name in its first language.
		RecordTitleFunc(func(tag *spatie.Tag) string { return nameOf(*tag, "") }).
		Table(func(t *spatie.Tag) *table.Table {
			return table.New(
				table.NewLoadedTextColumn("name", tagKey, tagNames).Label("Name"),
				table.NewLoadedTextColumn("records", tagKey, carried).Label("Records"),
			).
				WithoutPagination().
				DefaultSortBy(table.NewSort(&t.OrderColumn, table.SortDirectionAsc)).
				Reorderable(&t.OrderColumn)
		}).
		RecordActions(action.NewRecordAction(RenameTag[U]{}), action.NewDeleteAction()).
		ToolbarActions(action.NewActionGroup(action.NewDeleteBulkAction()))
	if p.group != "" {
		resource = resource.NavigationGroup(p.group)
	}
	if p.sort != nil {
		resource = resource.NavigationSort(*p.sort)
	}

	return resource
}

func manages[U User](_ context.Context, user *U) error {
	if user != nil && (*user).CanManageTags() {
		return nil
	}

	return auth.Deny("The tags are managed by those who keep them.")
}

func nobody[U User](context.Context, *U) error {
	return auth.Deny("A field creates the tags, and the page renames them.")
}

func tagKey(tag *spatie.Tag) int64 { return tag.ID }

// The names of the tags whose keys are ids, in the reader's locale.
func tagNames(ctx context.Context, ids []int64) (map[int64]string, error) {
	tags, err := spatie.From(ctx).Query(spatie.Selection{AnyType: true}).WhereIn("id", ids).Get(ctx)
	if err != nil {
		return nil, err
	}
	locale := i18n.Locale(ctx)
	names := make(map[int64]string, len(tags))
	for _, tag := range tags {
		names[tag.ID] = nameOf(tag, locale)
	}

	return names, nil
}

// How many records carry each of the tags whose keys are ids.
func carried(ctx context.Context, ids []int64) (map[int64]int64, error) {
	type count struct {
		Tag     int64 `db:"tag_id"`
		Records int64 `db:"records"`
	}
	counts, err := db.Table(pivotsOf().Table).Select("tag_id", "count(tag_id) as records").
		WhereIn("tag_id", ids).GroupBy("tag_id").Get[count](ctx)
	if err != nil {
		return nil, err
	}
	carried := make(map[int64]int64, len(counts))
	for _, c := range counts {
		carried[c.Tag] = c.Records
	}

	return carried, nil
}

// RenameTag renames a tag in each language that its modal names, and names
// it in another: the reader's own starts the list. A blank name keeps the
// tag's name in that language, and a name that another tag of the type has
// in that language is refused.
type RenameTag[U User] struct{}

// RenameTagInput holds a tag's names by language, as {"en": "Rust"}.
type RenameTagInput struct {
	Names db.JSON[map[string]string] `json:"names"`
}

// Definition opens the modal on the tag's names, with a row for the reader's
// language.
func (RenameTag[U]) Definition(d *action.Definition[spatie.Tag, RenameTagInput]) *action.Definition[spatie.Tag, RenameTagInput] {
	return d.Label("Rename").Icon(schema.IconLanguages).
		Schema(func(p *RenameTagInput) []form.Component {
			return []form.Component{form.NewKeyValue(&p.Names).Label("Names").KeyLabel("Language").ValueLabel("Name").
				KeyPlaceholder("vi").WithoutDeleting().WithoutEditingKeys()}
		}).
		FillFunc(func(ctx context.Context, tag *spatie.Tag) (RenameTagInput, error) {
			names := maps.Clone(tag.Name.V)
			if names == nil {
				names = map[string]string{}
			}
			if locale := i18n.Locale(ctx); names[locale] == "" {
				names[locale] = ""
			}
			return RenameTagInput{Names: db.JSON[map[string]string]{V: names}}, nil
		}).
		ModalHeading("Rename the tag").
		ModalDescription("Name it in each language that its readers use. A blank name keeps the one it has.").
		ModalSubmitActionLabel("Rename")
}

// Authorize lets the users whom User.CanManageTags lets.
func (RenameTag[U]) Authorize(ctx context.Context, user *U, _ *spatie.Tag) error {
	return manages(ctx, user)
}

// Handle writes the names that changed, and Spatie's slugs with them.
func (RenameTag[U]) Handle(ctx context.Context, tag *spatie.Tag, _ *U, input RenameTagInput) (*action.Result, error) {
	var invalid validation.Errors
	renamed := map[string]string{}
	for locale, name := range input.Names.V {
		name = strings.TrimSpace(name)
		if name == "" || tag.Name.V[locale] == name {
			continue
		}
		if !isLocale(locale) {
			invalid.Add("names", fmt.Sprintf("`%s` isn't a language tag, such as `en` or `pt-BR`.", locale))
			continue
		}
		taken, err := spatie.From(ctx).Matching([]string{name}, spatie.Selection{Type: tag.Type, Locale: locale}).
			WhereNe("id", tag.ID).Exists(ctx)
		if err != nil {
			return nil, err
		}
		if taken {
			invalid.Add("names", fmt.Sprintf("Another tag of this type is named %s in `%s`.", name, locale))
			continue
		}
		renamed[locale] = name
	}
	if len(invalid) > 0 {
		return nil, &web.InputError{Fields: invalid}
	}
	if len(renamed) == 0 {
		return action.Success("Tag renamed."), nil
	}
	if tag.Name.V == nil {
		tag.Name.V = map[string]string{}
	}
	maps.Copy(tag.Name.V, renamed)

	return action.Success("Tag renamed."), spatie.From(ctx).Save(ctx, tag)
}

// A language tag as Spatie keeps one in a JSON path: letters, digits, dashes
// and underscores.
func isLocale(locale string) bool {
	return locale != "" && strings.IndexFunc(locale, func(r rune) bool {
		return !(r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z' || r >= '0' && r <= '9' || r == '-' || r == '_')
	}) == -1
}
