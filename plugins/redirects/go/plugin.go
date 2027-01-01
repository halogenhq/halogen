// Package redirects is the website's redirects in a Halogen panel. A renamed
// record keeps its old address, editors add redirects by hand, for one
// address or a whole section such as /blog/*, and the Missing pages list the
// addresses that visitors asked for and that the website has no page at.
//
// The application's user says who manages the redirects with User, and a
// model whose records have a page says where with HasLink:
//
//	func (u User) CanManageRedirects() bool { return u.IsEditor }
//
//	func (Post) LinkColumn() string { return "slug" }
//
//	func (Post) Link(_ context.Context, slug string) (string, error) {
//		return "/blog/" + slug, nil
//	}
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Plugins(redirects.New[models.User]().Owner[models.Post]().MissingPages())
//
// The plugin brings its two tables, which migrate runs with the
// application's, and the middleware AnswerOldLinks, which looks only at what
// the website answers with a 404. It speaks English and Vietnamese.
package redirects

import (
	"context"
	"embed"
	"errors"
	"fmt"
	"io/fs"
	"reflect"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
)

//go:embed lang/*.json
var langFiles embed.FS

var translations, _ = fs.Sub(langFiles, "lang")

// What the Missing pages leave out unless IgnoredPaths says otherwise: what a
// scanner asks for, files whose name starts with a dot, and an API's routes.
var ignoredPaths = []string{"/wp-*", "*.php", "*/.*", "/api/*"}

// User is what the plugin asks of the application's user.
//
// One that also has a method CanViewRedirects() bool says with it who sees
// the redirects and the missing pages. Without it, whoever manages them does.
type User interface {
	auth.Authenticatable
	// CanManageRedirects reports whether the user adds, changes and deletes
	// redirects, and answers the missing pages.
	CanManageRedirects() bool
}

// What the plugin's setters say of the website, which every panel that has the
// plugin shares.
type settings struct {
	owners          []string
	externalOrigins []string
	missingPages    bool
	ignoredPaths    []string
}

func settingsOf(ctx context.Context) *settings { return laravel.ServicesOf[*settings](ctx) }

// Plugin is the redirects of one panel. Its setters hold what the application
// decides in code.
type Plugin[U User] struct {
	settings      settings
	listeners     []laravel.Listener
	placement     halogen.Placement
	acrossTenants bool
}

// New returns the plugin with the redirects that somebody adds, and without
// the Missing pages.
func New[U User]() *Plugin[U] {
	return &Plugin[U]{settings: settings{ignoredPaths: ignoredPaths}}
}

// Owner keeps the old address of a renamed M, and forgets it with the record.
// The plugin hears each write that fires the model's events, in the panel or
// anywhere else. A bulk update of a query fires none.
func (p *Plugin[U]) Owner[M HasLink]() *Plugin[U] {
	p.settings.owners = append(p.settings.owners, model.MorphName[M]())
	p.listeners = append(p.listeners, laravel.ListenAtDispatch(keepOldLink[M]), laravel.ListenAtDispatch(forgetOldLinks[M]))

	return p
}

// ExternalOrigins lets a redirect lead to another website, each named by its
// scheme and host, such as https://shop.example. None unless set, so that
// nobody sends the website's visitors to a stranger's.
func (p *Plugin[U]) ExternalOrigins(origins ...string) *Plugin[U] {
	p.settings.externalOrigins = origins

	return p
}

// MissingPages lists the addresses that visitors asked for and that the
// website has no page at. Each visit writes to the database, within limits:
// at most 10 new addresses and 300 visits a minute, and 10,000 addresses in
// all.
func (p *Plugin[U]) MissingPages() *Plugin[U] {
	p.settings.missingPages = true

	return p
}

// IgnoredPaths leaves the addresses that match one of paths out of the
// missing pages, in which * stands for any characters. They replace the
// plugin's own: /wp-*, *.php, */.* and /api/*.
func (p *Plugin[U]) IgnoredPaths(paths ...string) *Plugin[U] {
	p.settings.ignoredPaths = paths

	return p
}

// AcrossTenants takes one list for every tenant, on a panel that has tenants:
// whoever sees the pages sees them all.
func (p *Plugin[U]) AcrossTenants() *Plugin[U] {
	p.acrossTenants = true

	return p
}

// Cluster files the pages in the application's cluster, under its path and in
// its sub-navigation.
func (p *Plugin[U]) Cluster(cluster *halogen.Cluster) *Plugin[U] {
	p.placement.Cluster(cluster)

	return p
}

// NavigationGroup files the pages under the application's sidebar group
// labeled label.
func (p *Plugin[U]) NavigationGroup[T i18n.Words](label T) *Plugin[U] {
	p.placement.NavigationGroup(label)

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "redirects" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// Install adds the plugin's tables, translations, listeners and middleware,
// once for the application.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	shared := laravel.Builder[settings](app)
	*shared = p.settings
	app.Migrations(migrations...)
	app.Translations(translations)
	app.Listeners(p.listeners...)
	app.Middleware(func(m *laravel.Middleware) { m.Global.Append(&AnswerOldLinks{settings: shared}) })

	return nil
}

// Register adds the pages where the application files them.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	policies := newPolicies[U]()
	redirects := redirectResource(policies).Placement(&p.placement)
	panel.
		Resources(redirects).
		ResourcesFunc(func(added halogen.PanelResource[U], additions *halogen.ResourceAdditions[U]) *halogen.ResourceAdditions[U] {
			if added != halogen.PanelResource[U](redirects) {
				return additions
			}
			return additions.AddColumn(halogen.NewPanelColumn("record", owners[U]).Label("Record").Placeholder("Added by hand"))
		})
	if !p.settings.missingPages {
		return
	}
	panel.
		Resources(missingPageResource(policies).Placement(&p.placement)).
		OnPrune("missing pages", func(ctx context.Context) (int64, error) {
			return model.Query[MissingPage]().WhereNull("ignored_at").WhereLt("last_seen_at", date.Now(ctx).Add(-30*24*time.Hour)).Delete(ctx)
		})
}

// Boot refuses an origin that isn't one, a panel whose tenants would share
// the redirects unless the application says so, and settings that differ from
// another panel's.
func (p *Plugin[U]) Boot(app *laravel.Registrar, panel halogen.PanelInfo) error {
	for _, origin := range p.settings.externalOrigins {
		if !isOrigin(origin) {
			return fmt.Errorf("its ExternalOrigins names %q, which isn't a scheme and a host alone, such as https://shop.example", origin)
		}
	}
	if panel.HasTenancy() && !p.acrossTenants {
		return fmt.Errorf("the panel %s has tenants, and the redirects are one list for all of them: add the plugin with AcrossTenants where whoever sees the page may see every tenant's, or leave it off this panel", panel.ID)
	}
	if !reflect.DeepEqual(*laravel.Builder[settings](app), p.settings) {
		return errors.New("another panel adds the plugin with other settings, and the website has one list of redirects: give both the same Owner, ExternalOrigins, MissingPages and IgnoredPaths")
	}
	own := ownPanel{domain: panel.Domain, path: strings.TrimRight(panel.Path, "/")}
	// A panel at the root of the website's own host shares every path with the website.
	if own != (ownPanel{}) {
		app.Middleware(func(m *laravel.Middleware) {
			for _, middleware := range m.Global {
				if answer, ok := middleware.(*AnswerOldLinks); ok {
					answer.panels = append(answer.panels, own)
				}
			}
		})
	}

	return nil
}

// CheckUser is the user whom the plugin directory's check signs in, who may
// do everything.
type CheckUser struct{ ID int64 }

// AuthIdentifier returns the user's key.
func (CheckUser) AuthIdentifier() string { return "1" }

// AuthPassword returns no password.
func (CheckUser) AuthPassword() string { return "" }

// AuthRememberToken returns no token.
func (CheckUser) AuthRememberToken() string { return "" }

// CanManageRedirects lets the user change every redirect.
func (CheckUser) CanManageRedirects() bool { return true }
