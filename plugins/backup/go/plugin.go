// Package backup is the Backup plugin of Halogen panels, over Spatie's
// laravel-backup: a card for each destination that says what is wrong with it,
// the archives on all of them, and a button that makes a backup on the backups
// queue, which the panel follows to its end.
//
// The application's user says who sees the backups, who makes them and deletes
// an archive, and who downloads one, through User, and the panel adds the
// plugin:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		DatabaseNotifications(databasenotifications.New("notifications")).
//		Plugins(backup.New[models.User](func(cfg *spatie.Config) {
//			cfg.Disks = []string{"backups"}
//		}))
//
// The plugin installs Spatie's package with its commands, so the application
// doesn't list it. The panel keeps database notifications, which tell who
// pressed the button how it went, and a worker of the backups queue runs the
// backups. The panel and its workers share the default cache store, which
// keeps the reading of the disks and the lock.
package backup

import (
	"embed"
	"io/fs"
	"time"

	spatie "github.com/spatie/laravel-backup-go"
	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
)

//go:embed lang/*.json
var langFiles embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var translations, _ = fs.Sub(langFiles, "lang")

// Plugin shows the application's backups on a page of the panel.
type Plugin[U User] struct {
	backup    *spatie.Package
	placement halogen.Placement
	timeout   time.Duration
}

// New returns the plugin over Spatie's package, configured as configure says.
func New[U User](configure ...func(*spatie.Config)) *Plugin[U] {
	return &Plugin[U]{backup: spatie.New(configure...), timeout: defaultTimeout}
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

// Timeout stops a BackUpNow that takes longer than length, in place of six
// hours. The panel takes from a second to a day.
func (p *Plugin[U]) Timeout(length time.Duration) *Plugin[U] {
	p.timeout = length

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "backup" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// Install installs Spatie's package, the plugin's translations and the
// listeners, once for the application.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	app.Translations(translations)
	app.Listeners(listeners()...)

	return p.backup.Register(app)
}

// Register adds the page where the application files it, for the users who see
// the backups.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.Resources(backupsResource[U](p.timeout).Placement(&p.placement))
}
