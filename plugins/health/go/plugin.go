// Package health is the Health plugin of Halogen panels: the application's
// health checks, which github.com/spatie/laravel-health-go runs, on a page of
// the panel. The page shows each check's last result and the runs before it,
// runs the checks again, and carries the number of failing checks in the
// sidebar. The home dashboard gets a summary that leads there.
//
// The application's user says who sees the checks and who runs them, through
// User, and the panel takes the checks:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Plugins(health.New[models.User](func(config *checks.Config) {
//			config.Checks = []checks.Registration{
//				checks.Register("Database", checks.DatabaseCheck{}),
//				checks.Register("Disk space", checks.UsedDiskSpaceCheck{WarnAbove: 70, FailAbove: 90}),
//			}
//		}))
//
// The plugin installs the package, with its commands and its settings, and the
// table that keeps the runs, so the application doesn't list it.
package health

import (
	"embed"
	"io/fs"

	spatie "github.com/spatie/laravel-health-go"
	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/widgets"

	"github.com/halogenhq/halogen-health/go/migrations"
)

//go:embed lang/*.json
var langFiles embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var translations, _ = fs.Sub(langFiles, "lang")

// Plugin shows the application's health checks on a page of the panel, with a
// summary on its home dashboard. Its setters hold what the application decides
// in code for one panel.
type Plugin[U User] struct {
	configure []func(*spatie.Config)
	placement halogen.Placement
	// Declared once for the page and the summary, since two declarations of
	// one name stop the boot.
	view ability.Ability[U]
}

// New returns the plugin with the checks that configure registers, beside the
// stores and the notifications that it changes. The runs are kept in the
// application's database for five days unless it names other stores.
func New[U User](configure ...func(*spatie.Config)) *Plugin[U] {
	return &Plugin[U]{configure: configure, view: ability.New("HealthPolicy", "view", viewsHealth[U])}
}

// Cluster files the page in the application's cluster, under its path and in
// its sub-navigation.
func (p *Plugin[U]) Cluster(cluster *halogen.Cluster) *Plugin[U] {
	p.placement.Cluster(cluster)

	return p
}

// NavigationGroup files the page under the application's sidebar group labeled
// label.
func (p *Plugin[U]) NavigationGroup[T i18n.Words](label T) *Plugin[U] {
	p.placement.NavigationGroup(label)

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "health" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// Install installs the package of the checks and the plugin's translations,
// once for the application. The port keeps its results in the cache by default,
// which holds no history, so the plugin puts its database store first, as the
// crate's default is, unless the application configures other stores.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	app.Translations(translations)
	app.Migrations(migrations.All...)
	inDatabase := func(config *spatie.Config) {
		config.Stores = []spatie.ResultStore{spatie.DatabaseStore("")}
	}

	return spatie.New(append([]func(*spatie.Config){inDatabase}, p.configure...)...).Register(app)
}

// Register adds the page where the application files it, and the summary to the
// home dashboard, for the users who see the checks.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	page := healthPage(p.view).Placement(&p.placement)
	panel.
		Pages(page).
		Widgets(widgets.New(HealthSummary[U]{page: page}).VisibleFor(p.view))
}
