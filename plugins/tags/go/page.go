package tags

import (
	"context"
	"maps"
	"regexp"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/lang"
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
// keeps, where the users whom User.CanManageTags lets add a tag, rename one in
// each language, put the tags in order and delete one, which takes it off
// every record. Under a tenant it lists the tenant's own tags of the type, unless
// the plugin shares the type.
type Page struct {
	tagType          *string
	slug             string
	modelLabel       i18n.Label
	pluralModelLabel i18n.Label
	navigationLabel  i18n.Label
	placement        halogen.Placement
	sort             *int
}

// NewPage returns the page of the tags of tagType, such as topic, at
// {panel}/topic-tags and named "topic tags" unless its setters say
// otherwise.
func NewPage(tagType string) *Page {
	return &Page{
		tagType:          &tagType,
		slug:             str.Kebab(tagType) + "-tags",
		modelLabel:       i18n.LabelWith(":type tag", "type", tagType),
		pluralModelLabel: i18n.LabelWith(":type tags", "type", tagType),
		navigationLabel:  i18n.LabelWith(":type Tags", "type", str.Headline(tagType)),
	}
}

// NewUntypedPage returns the page of the tags without a type, at
// {panel}/tags.
func NewUntypedPage() *Page {
	return &Page{slug: "tags", modelLabel: i18n.LabelOf("tag"), pluralModelLabel: i18n.LabelOf("tags"), navigationLabel: i18n.LabelOf("Tags")}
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

// PluralModelLabel sets the name of several of the type's tags, such as
// topics, as in "10 topics".
func (p *Page) PluralModelLabel[T i18n.Words](label T) *Page {
	p.pluralModelLabel = i18n.LabelOf(label)

	return p
}

// NavigationLabel sets the label of the page's navigation item, such as
// Topics, in place of "Topic Tags".
func (p *Page) NavigationLabel[T i18n.Words](label T) *Page {
	p.navigationLabel = i18n.LabelOf(label)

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
		NavigationLabel(p.navigationLabel).
		NavigationIcon(schema.IconTags).
		Placement(&p.placement).
		WithoutTenantScope().
		Simple().
		WithoutEditPage().
		WithoutViewPage().
		// One Owner for every Tags page, which share their grants.
		Policy(halogen.Policy[spatie.Tag, U]{
			Owner:   "TagPolicy",
			ViewAny: func() auth.Ability[U] { return manages[U] },
			Create:  func() auth.Ability[U] { return manages[U] },
			Update:  func(*spatie.Tag) auth.Ability[U] { return nobody[U] },
			Delete:  func(*spatie.Tag) auth.Ability[U] { return manages[U] },
			Reorder: func() auth.Ability[U] { return manages[U] },
		}).
		QueryFunc(func(ctx context.Context, query *model.Builder[spatie.Tag], _ *U) (*model.Builder[spatie.Tag], error) {
			return query.WhereNotDistinctFrom("type", stored(ctx, tagType, shared)), nil
		}).
		RecordTitleFunc(func(ctx context.Context, tag *spatie.Tag) string { return nameOf(*tag, i18n.Locale(ctx)) }).
		FormWithExtra(func(_ *spatie.Tag, in *newTag) *form.Form {
			return form.New(form.NewTextInput(&in.TagName).Label("Name").Required().MaxLength(255))
		}).
		CreateRecordFunc(func(ctx context.Context, _ *spatie.Tag) (*spatie.Tag, error) {
			return addTag(ctx, form.Extra[newTag](ctx).TagName, stored(ctx, tagType, shared))
		}).
		Table(func(t *spatie.Tag) *table.Table {
			return table.New(
				table.NewComputedTextColumn("name", func(ctx context.Context, tag *spatie.Tag) string {
					return nameOf(*tag, i18n.Locale(ctx))
				}).Label("Name"),
				table.NewLoadedTextColumn("records", tagKey, carried).Label("Records"),
			).
				SearchFunc(func(ctx context.Context, query *model.Builder[spatie.Tag], _ *U, search string) (*model.Builder[spatie.Tag], error) {
					return query.WhereContains("name->"+i18n.Locale(ctx), search), nil
				}).
				Reorderable(&t.OrderColumn)
		}).
		RecordActions(action.NewRecordAction(RenameTag[U]{}), action.NewDeleteAction()).
		ToolbarActions(action.NewActionGroup(action.NewDeleteBulkAction()))
	if p.sort != nil {
		resource = resource.NavigationSort(*p.sort)
	}

	return resource
}

// A column of the tag has the name "name".
type newTag struct {
	TagName string `json:"tag_name"`
}

// Adds a tag in the reader's language, as a field does. RenameTag names it in
// the others.
func addTag(ctx context.Context, name string, tagType *string) (*spatie.Tag, error) {
	locale := i18n.Locale(ctx)
	taken, err := spatie.From(ctx).Matching([]string{name}, spatie.Selection{Type: tagType, Locale: locale}).Exists(ctx)
	if err != nil {
		return nil, err
	}
	if taken {
		var invalid validation.Errors
		invalid.Add("tag_name", lang.Get(ctx, "Another tag of this type is named :name in `:language`.", "name", name, "language", locale))

		return nil, &web.InputError{Fields: invalid}
	}
	tag, err := spatie.From(ctx).Create(ctx, map[string]string{locale: name}, tagType)
	if err != nil {
		return nil, err
	}

	return &tag, nil
}

func manages[U User](ctx context.Context, user *U) error {
	if user != nil && (*user).CanManageTags() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "You can't manage the tags."))
}

func nobody[U User](ctx context.Context, _ *U) error {
	return auth.Deny(lang.Get(ctx, "The page changes a tag's names alone."))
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
	return d.Label("Rename").Icon(schema.IconLanguages).
		Schema(func(p *RenameTagInput) []form.Component {
			return []form.Component{form.NewKeyValue(&p.Names).Label("Names").
				KeyLabel("Language").ValueLabel("Name").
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
		if !locales.MatchString(locale) {
			invalid.Add("names", lang.Get(ctx, "`:language` isn't a language tag, such as `en` or `pt-BR`.", "language", locale))
			continue
		}
		taken, err := spatie.From(ctx).Matching([]string{name}, spatie.Selection{Type: tag.Type, Locale: locale}).
			WhereNe("id", tag.ID).Exists(ctx)
		if err != nil {
			return nil, err
		}
		if taken {
			invalid.Add("names", lang.Get(ctx, "Another tag of this type is named :name in `:language`.", "name", name, "language", locale))
			continue
		}
		renamed[locale] = name
	}
	if len(invalid) > 0 {
		return nil, &web.InputError{Fields: invalid}
	}
	done := action.Success(lang.Get(ctx, "Tag renamed."))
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
