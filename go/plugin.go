// Package tags is the Tags plugin of Halogen panels: Spatie's tags, through
// github.com/spatie/laravel-tags-go, in a field that writes the tags of one
// type of a record, a column, an entry and a filter that read them, and a
// page of each type's tags.
//
// A model that carries tags keeps their field tagged db:"-", which the field
// takes, and Tags names one type of them:
//
//	type Meetup struct {
//		ID     int64         `json:"id"`
//		Title  string        `json:"title"`
//		Topics []tags.Choice `json:"topics" db:"-"`
//	}
//
//	topics := tags.OfType[models.Meetup]("topic").CreatesTagsFor(policies.CreateTopics)
//	form.New(topics.Input(&m.Topics).Label("Topics"))
//	table.New(topics.Column("topic_names")).Filters(topics.Filter[models.User]("topics"))
//	entries.New(topics.Entry("topic_names"))
//
// The panel lists the plugin, which brings Spatie's tables:
//
//	halogen.NewPanel("admin", policies.ViewPanel).Plugins(
//		tags.New[models.User]().Page(tags.NewPage("topic").PluralModelLabel("topics").NavigationLabel("Topics")).Owner[models.Meetup](),
//	)
//
// The plugin speaks English and Vietnamese, and the application's language
// files reword it or add a language.
package tags

import (
	"context"
	"embed"
	"io/fs"
	"slices"
	"strconv"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen"

	spatie "github.com/spatie/laravel-tags-go"
)

//go:embed lang/*.json
var langFiles embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var translations, _ = fs.Sub(langFiles, "lang")

//go:embed dist
var dist embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var bundle, _ = fs.Sub(dist, "dist")

// User is what the plugin asks of the application's user, which decides the
// Tags pages alone: a field's tags follow the field's own gates.
type User interface {
	auth.Authenticatable
	// CanManageTags reports whether the user opens the Tags pages, where
	// they rename, order and delete the tags.
	CanManageTags() bool
}

// Plugin brings Spatie's tables, the field's element and a page for each
// type that it names.
type Plugin[U User] struct {
	pages  []*Page
	shared []*string
	owners []laravel.Listener
}

// New returns the plugin, which a panel lists with Plugins.
func New[U User]() *Plugin[U] {
	return &Plugin[U]{}
}

// Page adds the page of a type's tags, such as tags.NewPage("topic"), which
// the users whom User.CanManageTags lets open.
func (p *Plugin[U]) Page(page *Page) *Plugin[U] {
	p.pages = append(p.pages, page)

	return p
}

// SharedType keeps one set of the tags of tagType, such as language, for
// every tenant, where each tenant has its own by default: a field, a filter
// and a page of the type then share its tags with every tenant.
func (p *Plugin[U]) SharedType(tagType string) *Plugin[U] {
	p.shared = append(p.shared, &tagType)

	return p
}

// SharedUntyped keeps one set of the tags without a type for every tenant,
// as SharedType does a type's.
func (p *Plugin[U]) SharedUntyped() *Plugin[U] {
	p.shared = append(p.shared, nil)

	return p
}

// Owner takes a deleted M's tags off it, in the delete's transaction, for
// each model whose tags a field writes. A delete of a query bypasses it, as
// it does every model event.
func (p *Plugin[U]) Owner[M any]() *Plugin[U] {
	p.owners = append(p.owners, laravel.ListenAtDispatch(func(ctx context.Context, deleted model.Deleted[M]) error {
		return spatie.DetachAll(ctx, &deleted.Model)
	}))

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "tags" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// Install registers the plugin's translations and Spatie's package, with its
// tables' migrations and the index of the tags' order, the types that every
// tenant shares and the owners' cleanup, once for the application, with the
// first panel's plugin.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	app.Translations(translations)
	if err := spatie.New().Register(app); err != nil {
		return err
	}
	app.Migrations(orderIndex)
	app.Services(&sharedTypes{types: slices.Clone(p.shared)})
	app.Listeners(p.owners...)

	return nil
}

// The order that the Tags pages list a type's tags in, which Spatie's table
// doesn't index.
var orderIndex = db.Migration{Name: "2026_12_18_000000_add_order_column_index_to_tags_table", Run: func(ctx context.Context) error {
	return schema.Alter(ctx, "tags", func(table *schema.Blueprint) {
		table.Index("order_column")
	})
}}

// Register adds the module that draws the field, and the pages.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "tags", bundle, "halogen-tags.js").
		Components(component).
		Stylesheets("halogen-tags.css").
		Schema(1))
	for _, page := range p.pages {
		panel.Resources(resourceOf[U](page, sharedIn(p.shared, page.tagType)))
	}
}

// The types of tags that every tenant shares.
type sharedTypes struct {
	types []*string
}

func isShared(ctx context.Context, tagType *string) bool {
	return sharedIn(laravel.ServicesOf[*sharedTypes](ctx).types, tagType)
}

func sharedIn(types []*string, tagType *string) bool {
	return slices.ContainsFunc(types, func(shared *string) bool {
		return shared == nil && tagType == nil || shared != nil && tagType != nil && *shared == *tagType
	})
}

// CheckUser is the user whom the plugin directory's check signs in.
type CheckUser struct{ ID int64 }

// AuthIdentifier returns the user's ID.
func (u CheckUser) AuthIdentifier() string { return strconv.FormatInt(u.ID, 10) }

// AuthPassword returns no password.
func (CheckUser) AuthPassword() string { return "" }

// AuthRememberToken returns no token.
func (CheckUser) AuthRememberToken() string { return "" }

// CanManageTags lets the check open the Tags pages.
func (CheckUser) CanManageTags() bool { return true }
