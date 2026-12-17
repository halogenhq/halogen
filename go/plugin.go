// Package backup is the Backup plugin of Halogen panels, over Spatie's
// laravel-backup: a card for each destination that says what is wrong with it,
// the archives on all of them, and a button that makes a backup on the queue
// and follows it to its end.
//
// The application's user says who sees the backups, who makes them and deletes
// an archive, and who downloads one, through User, and the panel adds the
// plugin:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Plugins(backup.New[models.User](func(cfg *spatie.Config) {
//			cfg.Disks = []string{"backups"}
//		}))
//
// The plugin installs Spatie's package with its commands, so the application
// doesn't list it. The panel and its workers share the default cache store,
// which keeps the run and its lock.
package backup

import (
	spatie "github.com/spatie/laravel-backup-go"
	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
)

// Plugin shows the application's backups on a page of the panel.
type Plugin[U User] struct {
	backup  *spatie.Package
	cluster *halogen.Cluster
	group   *i18n.Label
	queue   string
}

// New returns the plugin over Spatie's package, configured as configure says.
func New[U User](configure ...func(*spatie.Config)) *Plugin[U] {
	return &Plugin[U]{backup: spatie.New(configure...)}
}

// Cluster files the page in the application's cluster, under its path and in
// its sub-navigation.
func (p *Plugin[U]) Cluster(cluster *halogen.Cluster) *Plugin[U] {
	p.cluster = cluster

	return p
}

// NavigationGroup files the page under the application's sidebar group labeled
// label, words or a catalog's label.
func (p *Plugin[U]) NavigationGroup[T i18n.Words](label T) *Plugin[U] {
	p.group = new(i18n.LabelOf(label))

	return p
}

// Queue makes the backups on the queue name, where a long one holds up no
// other job.
func (p *Plugin[U]) Queue(name string) *Plugin[U] {
	p.queue = name

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "backup" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// Install installs Spatie's package, the job and the listeners, once for the
// application.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	app.Jobs(MakeBackup{})
	app.Listeners(listeners()...)

	return p.backup.Register(app)
}

// Register adds the page where the application files it, for the users who see
// the backups.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	backups := backupsResource[U](p.queue)
	switch {
	case p.cluster != nil:
		backups.Cluster(p.cluster)
	case p.group != nil:
		backups.NavigationGroup(*p.group)
	}
	panel.Catalog(catalog).Resources(backups)
}
