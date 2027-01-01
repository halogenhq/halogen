// Package medialibrary is Spatie's media library in a Halogen panel: a field
// that uploads, orders, renames, describes, crops and deletes the media of one
// collection of a record, their images in a record's list and on its View
// page, and a Media page over every collection.
//
// The field keeps its value in Spatie's media table, through Halogen's
// related value, over a field of the model that no column holds:
//
//	type Meetup struct {
//		ID     int64                    `json:"id"`
//		Title  string                   `json:"title"`
//		Photos []medialibrary.MediaItem `json:"photos" db:"-"`
//	}
//
//	photos := medialibrary.NewMediaCollection[models.Meetup](collections.Photos()).
//		Preview("thumb").Reorderable().ImageEditor()
//	form.New(form.NewTextInput(&m.Title), medialibrary.NewMediaUpload(&m.Photos, photos))
//
// The application's user says who sees the Media page and who changes the
// media there, through [MediaUser]. In a record's form, the record's own
// policy decides, as for any field.
package medialibrary

import (
	"context"
	"embed"
	"errors"
	"fmt"
	"io/fs"
	"path"
	"strings"

	spatie "github.com/spatie/laravel-medialibrary-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
)

//go:embed lang/*.json
var langFiles embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var translations, _ = fs.Sub(langFiles, "lang")

//go:embed all:dist
var dist embed.FS

// bundle is the plugin's asset module and the files it imports, which the
// panel serves at /vendor/media-library-panel/, as the Rust crate serves
// them, beside Spatie's own media-library. fs.Sub fails only on a path that
// isn't valid, which this one is.
var bundle, _ = fs.Sub(dist, "dist")

// Plugin is Spatie's media library in the panels whose users are U: the
// field's element and the Media page. Its setters hold
// what an application decides in code for one panel.
type Plugin[U MediaUser] struct {
	cluster          *halogen.Cluster
	group            *i18n.Label
	label            *i18n.Label
	preview          string
	withoutMediaPage bool
	acrossTenants    bool
	properties       []*MediaProperty
	locales          []halogen.ContentLocale
	panel            *halogen.Panel[U]
}

// New returns the plugin, which a panel lists with Plugins.
func New[U MediaUser]() *Plugin[U] {
	return &Plugin[U]{}
}

// Cluster files the Media page in the application's cluster, under its path
// and in its sub-navigation, in place of a sidebar group.
func (p *Plugin[U]) Cluster(cluster *halogen.Cluster) *Plugin[U] {
	p.cluster = cluster

	return p
}

// NavigationGroup files the Media page under the application's sidebar group
// labeled group.
func (p *Plugin[U]) NavigationGroup[T i18n.Words](group T) *Plugin[U] {
	p.group = new(i18n.LabelOf(group))

	return p
}

// NavigationLabel names the Media page's navigation item, "Media" by
// default.
func (p *Plugin[U]) NavigationLabel[T i18n.Words](label T) *Plugin[U] {
	p.label = new(i18n.LabelOf(label))

	return p
}

// Preview previews each media of the Media page with its conversion once it
// exists, in place of the original.
func (p *Plugin[U]) Preview(conversion string) *Plugin[U] {
	p.preview = conversion

	return p
}

// WithoutMediaPage keeps the field, the image column and the entry alone, as
// for a panel whose users see only their own records' media. A field with
// ExistingMedia then offers no files, which are the page's.
func (p *Plugin[U]) WithoutMediaPage() *Plugin[U] {
	p.withoutMediaPage = true

	return p
}

// AcrossTenants lets the Media page of a panel with tenants list every
// tenant's media, and a field with ExistingMedia offer them, for a panel
// whose users who see the page may see them all, such as the application's
// own staff. Without it, such a panel fails to boot.
func (p *Plugin[U]) AcrossTenants() *Plugin[U] {
	p.acrossTenants = true

	return p
}

// Properties are the texts that the Media page's window edits and its search
// finds. An alternative text among them adds a filter of the images without
// one. Give it the properties of your fields:
//
//	medialibrary.New[models.User]().Properties(medialibrary.NewAlternativeText(), medialibrary.NewCredit())
func (p *Plugin[U]) Properties(properties ...*MediaProperty) *Plugin[U] {
	p.properties = properties

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "media-library" }

// Schema returns the version of the schema that the bundle in dist was
// built for, which its asset module lists too.
func (*Plugin[U]) Schema() int { return 1 }

// Install brings the application the plugin's translations, Spatie's package,
// unless it lists its own to configure it, and the route that serves a private
// file whose disk signs no URL, once for the application, whichever of its
// panels list the plugin.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	app.Translations(translations)
	app.Packages(spatie.New())
	app.Bare(func(route *routing.Router, _ *config.Config) {
		route.Get(filePath, serve).
			Where("media", routing.Number).
			Middleware(middleware.ValidateSignature{}).
			Name(fileRoute)
	})

	return nil
}

// Register adds the elements' module and the Media page to panel, where the
// application files the page.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	p.panel = panel
	module := halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "media-library-panel", bundle, "media-library.js").
		Components(mediaUploadComponent, mediaTextsComponent).
		Stylesheets("media-library.css").
		Schema(1)
	panel.AssetModules(module)
	if !p.withoutMediaPage {
		panel.Resources(mediaResource[U](p))
	}
}

// Boot refuses the Media page in a panel with tenants unless AcrossTenants
// lets it list every tenant's media: Spatie's media table keeps no tenant,
// so the page would show one tenant's media to another's staff. It also
// refuses two properties of one key, and a key that holds no text.
func (p *Plugin[U]) Boot(_ *laravel.Registrar, panel halogen.PanelInfo) error {
	if panel.HasTenancy() && !p.withoutMediaPage && !p.acrossTenants {
		return errors.New("the panel has tenants, and the Media page lists every tenant's media, since Spatie's media table keeps no tenant: call AcrossTenants on the plugin where whoever sees the page may see them all, or WithoutMediaPage")
	}
	if problems := problemsOf(p.properties); len(problems) > 0 {
		return fmt.Errorf("the media library: %s", strings.Join(problems, "; "))
	}
	p.locales = panel.ContentLocales

	return nil
}

// settings is what the field and the Media page read of the
// panel's plugin, whatever the panel's user type.
type settings interface {
	pagePreview() string
	// opensMediaPage reports whether the user on ctx may see every media, as
	// the panel answers it for the Media page, after its AuthorizeFunc hooks.
	opensMediaPage(ctx context.Context) (bool, error)
	// contentLocales are the panel's content languages, the main one first.
	contentLocales() []halogen.ContentLocale
	// pageTexts are the texts of the Media page.
	pageTexts() mediaTexts
}

func (p *Plugin[U]) pagePreview() string { return p.preview }

func (p *Plugin[U]) contentLocales() []halogen.ContentLocale { return p.locales }

func (p *Plugin[U]) pageTexts() mediaTexts { return mediaTexts{p.properties, p.locales} }

func (p *Plugin[U]) opensMediaPage(ctx context.Context) (bool, error) {
	user := auth.User[U](ctx)
	if user == nil || p.panel == nil {
		return false, nil
	}
	for _, ability := range p.panel.Abilities(ctx) {
		// A cluster's path goes before the page's slug.
		if path.Base(ability.Slug) == mediaSlug && ability.Subject == halogen.AbilitySubjectResource && ability.Name == policyOwner+"::view_any" {
			allowed, err := p.panel.Allows(ctx, user, ability)
			return allowed != nil && *allowed, err
		}
	}

	return false, nil
}

func settingsOf(ctx context.Context) (settings, error) {
	return halogen.PluginOf[settings](ctx)
}
