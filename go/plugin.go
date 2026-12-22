// Package operations is the Operations plugin of Halogen panels: what the
// application does outside its requests. It shows how much waits on each
// queue, the jobs that failed for good, the batches, the runs of the
// workflows and, with a schedule monitor, the scheduled tasks, under one group
// of the sidebar.
//
// The application's user says who sees the work and who changes it, through
// User, and the panel adds the plugin:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Plugins(operations.New[models.User]())
//
// A job's payload and what a workflow takes and returns show nowhere, since
// they may hold a reset link, a token or a customer's data. An error may quote
// them, so it shows on the page of its job or its run alone.
package operations

import (
	"embed"
	"io/fs"

	monitor "github.com/spatie/laravel-schedule-monitor-go"
	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/i18n"
)

//go:embed lang/*.json
var langFiles embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var translations, _ = fs.Sub(langFiles, "lang")

// Plugin shows the application's queued work in the panel, under the sidebar
// group Operations. Its setters hold what the application decides in code for
// one panel.
type Plugin[U User] struct {
	placement halogen.Placement
	queues    []Queue
	schedule  *monitor.Package
	// viewAny opens the pages and the lists. The plugin declares it once,
	// since two declarations of one name stop the panel's boot.
	viewAny ability.Ability[U]
}

// New returns the plugin with a card for the default connection's own queue
// and no Schedule page.
func New[U User]() *Plugin[U] {
	p := &Plugin[U]{viewAny: ability.New(owner, "view_any", View[U]())}
	p.placement.NavigationGroup("Operations")

	return p
}

// Cluster files the pages in the application's cluster, under its path and in
// its sub-navigation.
func (p *Plugin[U]) Cluster(cluster *halogen.Cluster) *Plugin[U] {
	p.placement.Cluster(cluster)

	return p
}

// NavigationGroup files the pages under the application's sidebar group
// labeled label, in place of the plugin's.
func (p *Plugin[U]) NavigationGroup[T i18n.Words](label T) *Plugin[U] {
	p.placement.NavigationGroup(label)

	return p
}

// Queues counts the jobs of queues too, beside the default connection's own:
//
//	Queues(operations.Queue{Connection: "redis", Name: "mail"})
func (p *Plugin[U]) Queues(queues ...Queue) *Plugin[U] {
	p.queues = append(p.queues, queues...)

	return p
}

// ScheduleMonitor shows the tasks of the application's schedule on a Schedule
// page, and installs the package that follows them as configure says. The
// application names its tasks and runs schedule-monitor:sync.
func (p *Plugin[U]) ScheduleMonitor(configure ...func(*monitor.Config)) *Plugin[U] {
	p.schedule = monitor.New(configure...)

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "operations" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// Install adds the plugin's translations and the schedule's monitor, when the
// plugin has one, once for the application.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	app.Translations(translations)
	if p.schedule == nil {
		return nil
	}

	return p.schedule.Register(app)
}

// Register adds the pages where the application files them, for the users who
// see the queued work.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	pages := []*halogen.Page[struct{}, U]{queuesPage(p.viewAny, p.queues)}
	if p.schedule != nil {
		pages = append(pages, schedulePage(p.viewAny))
	}
	for _, page := range pages {
		panel.Pages(page.Placement(&p.placement))
	}
	panel.Resources(
		failedJobsResource(p.viewAny).Placement(&p.placement),
		batchesResource(p.viewAny).Placement(&p.placement),
		workflowRunsResource(p.viewAny).Placement(&p.placement),
	)
}
