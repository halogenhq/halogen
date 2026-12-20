package tags

import (
	"context"
	"maps"
	"regexp"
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
// record. Under a tenant it lists the tenant's own tags of the type, unless
// the plugin shares the type.
type Page struct {
	tagType          *string
	slug             string
	modelLabel       i18n.Label
	pluralModelLabel i18n.Label
	placement        halogen.Placement
	sort             *int
}

// NewPage returns the page of the tags of tagType, such as topic, at
// {panel}/topic-tags and named "topic tags" unless its setters say
// otherwise.
func NewPage(tagType string) *Page {
	words := map[string]string{"type": tagType}

	return &Page{
		tagType:          &tagType,
		slug:             str.Kebab(tagType) + "-tags",
		modelLabel:       Catalog.LabelWith(textTypeTag, words),
		pluralModelLabel: Catalog.LabelWith(textTypeTags, words),
	}
}

// NewUntypedPage returns the page of the tags without a type, at
// {panel}/tags.
func NewUntypedPage() *Page {
	return &Page{slug: "tags", modelLabel: Catalog.Label(textTag), pluralModelLabel: Catalog.Label(textTags)}
}

// Slug sets the page's URL segment in place of {type}-tags, one segment in
// kebab case, such as topics.
func (p *Page) Slug(slug string) *Page {
	p.slug = slug

	return p
}

// ModelLabel sets the name of one of the type's tags, such as topic.
func (p *Page) ModelLabel[T i18n.Words](label T) *Page {
	p.modelLabel = i18n.LabelOf(label)

	return p
}

// PluralModelLabel sets the name of the type's tags, such as Topics, which
// the page's title and its navigation item follow.
func (p *Page) PluralModelLabel[T i18n.Words](label T) *Page {
	p.pluralModelLabel = i18n.LabelOf(label)

	return p
}

// Cluster files the page in the application's cluster c, under its path and
// in its sub-navigation.
func (p *Page) Cluster(c *halogen.Cluster) *Page {
	p.placement.Cluster(c)

	return p
}

// NavigationGroup files the page's navigation item under the application's
// sidebar group outside a cluster.
func (p *Page) NavigationGroup[T i18n.Words](group T) *Page {
	p.placement.NavigationGroup(group)

	return p
}

// NavigationSort sets the place of the page's navigation item among its
// group's.
func (p *Page) NavigationSort(sort int) *Page {
	p.sort = &sort

	return p
}

// resourceOf returns the page's resource in a panel of Us, over the type
// that every tenant shares when shared.
func resourceOf[U User](p *Page, shared bool) *halogen.Resource[spatie.Tag, U] {
	tagType := p.tagType
	resource := halogen.For[U]().NewResource[spatie.Tag]().
		Slug(p.slug).
		ModelLabel(p.modelLabel).
		PluralModelLabel(p.pluralModelLabel).
		NavigationLabel(p.pluralModelLabel).
		NavigationIcon(schema.IconTags).
		Placement(&p.placement).
		WithoutTenantScope().
		WithoutCreatePage().
		WithoutEditPage().
		WithoutViewPage().
		// One Owner for every Tags page, which share their grants.
		Policy(halogen.Policy[spatie.Tag, U]{
			Owner:   "TagPolicy",
			ViewAny: func() auth.Ability[U] { return manages[U] },
			Create:  func() auth.Ability[U] { return nobody[U] },
			Update:  func(*spatie.Tag) auth.Ability[U] { return nobody[U] },
			Delete:  func(*spatie.Tag) auth.Ability[U] { return manages[U] },
			Reorder: func() auth.Ability[U] { return manages[U] },
		}).
		QueryFunc(func(ctx context.Context, query *model.Builder[spatie.Tag], _ *U) *model.Builder[spatie.Tag] {
			return query.WhereNotDistinctFrom("type", stored(ctx, tagType, shared))
		}).
		RecordTitleFunc(func(ctx context.Context, tag *spatie.Tag) string { return nameOf(*tag, i18n.Locale(ctx)) }).
		Table(func(t *spatie.Tag) *table.Table {
			return table.New(
				table.NewComputedTextColumn("name", func(ctx context.Context, tag *spatie.Tag) string {
					return nameOf(*tag, i18n.Locale(ctx))
				}).Label(Catalog.Label(textNameColumn)),
				table.NewLoadedTextColumn("records", tagKey, carried).Label(Catalog.Label(textRecordsColumn)),
			).
				SearchFunc(func(ctx context.Context, query *model.Builder[spatie.Tag], _ *U, search string) *model.Builder[spatie.Tag] {
					return query.WhereContains("name->"+i18n.Locale(ctx), search)
				}).
				WithoutPagination().
				DefaultSortBy(table.NewSort(&t.OrderColumn, table.SortDirectionAsc)).
				Reorderable(&t.OrderColumn)
		}).
		RecordActions(action.NewRecordAction(RenameTag[U]{}), action.NewDeleteAction()).
		ToolbarActions(action.NewActionGroup(action.NewDeleteBulkAction()))
	if p.sort != nil {
		resource = resource.NavigationSort(*p.sort)
	}

	return resource
}

func manages[U User](ctx context.Context, user *U) error {
	if user != nil && (*user).CanManageTags() {
		return nil
	}

	return auth.Deny(Catalog.Message(ctx, textCantManage))
}

func nobody[U User](ctx context.Context, _ *U) error {
	return auth.Deny(Catalog.Message(ctx, textCantWrite))
}

func tagKey(tag *spatie.Tag) int64 { return tag.ID }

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
	return d.Label(Catalog.Label(textRename)).Icon(schema.IconLanguages).
		Schema(func(p *RenameTagInput) []form.Component {
			return []form.Component{form.NewKeyValue(&p.Names).Label(Catalog.Label(textNames)).
				KeyLabel(Catalog.Label(textLanguage)).ValueLabel(Catalog.Label(textName)).
				KeyPlaceholder(Catalog.Label(textLanguagePlaceholder)).WithoutDeleting().WithoutEditingKeys()}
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
		ModalHeading(Catalog.Label(textRenameHeading)).
		ModalDescription(Catalog.Label(textRenameDescription)).
		ModalSubmitActionLabel(Catalog.Label(textRename))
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
		if !locales.MatchString(locale) {
			invalid.Add("names", Catalog.MessageWith(ctx, textNotALanguage, map[string]string{"language": locale}))
			continue
		}
		taken, err := spatie.From(ctx).Matching([]string{name}, spatie.Selection{Type: tag.Type, Locale: locale}).
			WhereNe("id", tag.ID).Exists(ctx)
		if err != nil {
			return nil, err
		}
		if taken {
			invalid.Add("names", Catalog.MessageWith(ctx, textNameTaken, map[string]string{"name": name, "language": locale}))
			continue
		}
		renamed[locale] = name
	}
	if len(invalid) > 0 {
		return nil, &web.InputError{Fields: invalid}
	}
	done := action.Success(Catalog.Message(ctx, textRenamed))
	if len(renamed) == 0 {
		return done, nil
	}
	if tag.Name.V == nil {
		tag.Name.V = map[string]string{}
	}
	maps.Copy(tag.Name.V, renamed)

	return done, spatie.From(ctx).Save(ctx, tag)
}

// A language tag as Spatie keeps one in a JSON path: letters, digits, dashes
// and underscores.
var locales = regexp.MustCompile(`^[A-Za-z0-9_-]+$`)
