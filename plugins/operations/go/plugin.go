// Package operations is the Operations plugin of Halogen panels: what the
// application does outside its requests. It shows how much waits on each
// queue, the jobs that failed for good, the batches, the runs of the
// workflows and, with a schedule monitor, the scheduled tasks with their runs,
// under one group of the sidebar.
//
// The application's user says who sees the work and who changes it, through
// User, and the panel adds the plugin:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Plugins(operations.New[models.User]())
//
// FinishedJobs keeps what ended, and Tasks names the work that the staff
// starts from the panel.
//
// A job's payload and what a workflow takes and returns show nowhere, since
// they may hold a reset link, a token or a customer's data. An error may quote
// them, so it shows on the page of its job or its run alone.
package operations

import (
	"embed"
	"errors"
	"fmt"
	"io/fs"
	"reflect"
	"time"

	monitor "github.com/spatie/laravel-schedule-monitor-go"
	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/i18n"

	"github.com/halogenhq/halogen-operations/go/migrations"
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
	tasks     []*TaskAction[U]

	finishedJobs bool
	retention    time.Duration
	without      []string

	// path is the panel's, by which a run names it.
	path string
	// viewAny opens the pages and the lists. The plugin declares it once,
	// since two declarations of one name stop the panel's boot.
	viewAny ability.Ability[U]
}

// New returns the plugin with a card for the default connection's own queue,
// and no Finished jobs, Schedule or Tasks page.
func New[U User]() *Plugin[U] {
	p := &Plugin[U]{retention: keptJobs, viewAny: ability.New(owner, "view_any", View[U]())}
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

// FinishedJobs keeps a row for each job that ends on a worker and each action
// that the panels queue, and lists them on a Finished jobs page: the name, how
// it ended, how long it took and who started it. A queue of many small jobs
// writes as many rows, which WithoutFinishedJobs leaves out by name.
func (p *Plugin[U]) FinishedJobs() *Plugin[U] {
	p.finishedJobs = true

	return p
}

// FinishedJobsRetention keeps the finished jobs for retention in place of a
// week. halogen:prune deletes the older ones. Where two panels set it, the
// shorter time holds.
func (p *Plugin[U]) FinishedJobsRetention(retention time.Duration) *Plugin[U] {
	p.retention = retention

	return p
}

// WithoutFinishedJobs keeps no row for the jobs with these names, each as the
// Finished jobs page shows it: what the job's JobName returns, or its type
// with the path of its package, such as example.com/shop/jobs.CountView.
func (p *Plugin[U]) WithoutFinishedJobs(names ...string) *Plugin[U] {
	p.without = append(p.without, names...)

	return p
}

// Tasks lists tasks on a Tasks page, where the staff starts each:
//
//	Tasks(operations.NewTask(RebuildSearchIndex{}))
func (p *Plugin[U]) Tasks(tasks ...*TaskAction[U]) *Plugin[U] {
	p.tasks = append(p.tasks, tasks...)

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

// CheckSettings refuses a retention that keeps nothing, and a task that runs
// in the request, whose run the Tasks page can't follow.
func (p *Plugin[U]) CheckSettings() error {
	var problems []error
	if p.retention < time.Second {
		problems = append(problems, fmt.Errorf("the finished jobs' retention of %s is shorter than a second", p.retention))
	}
	for _, task := range p.tasks {
		if task.name != "" && !task.queued {
			problems = append(problems, fmt.Errorf("the task %s runs in the request that starts it, and the Tasks page follows a queued one: add Queued or Queue to its definition", task.name))
		}
	}

	return errors.Join(problems...)
}

// Install adds the plugin's table, its translations, what keeps the finished
// jobs and the tasks' runs and, when the plugin has one, the schedule's
// monitor, once for the application.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	app.Migrations(migrations.All...)
	app.Translations(translations)
	app.Listeners(
		laravel.Listen(reporting(jobEnded)),
		laravel.Listen(reporting(actionStarted)),
		laravel.Listen(reporting(actionEnded)),
	)
	if p.schedule == nil {
		return nil
	}

	return p.schedule.Register(app)
}

// Register adds the pages where the application files them, for the users who
// see the queued work.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.Pages(queuesPage(p.viewAny, p.queues).Placement(&p.placement))
	failed := failedJobsResource(p.viewAny).Placement(&p.placement)
	panel.Resources(failed)
	if p.finishedJobs {
		panel.Resources(finishedJobsResource(p.viewAny, failed).Placement(&p.placement))
	}
	panel.Resources(
		batchesResource(p.viewAny).Placement(&p.placement),
		workflowRunsResource(p.viewAny).Placement(&p.placement),
	)
	if len(p.tasks) > 0 {
		panel.Resources(tasksResource(p).Placement(&p.placement))
	}
	if p.schedule != nil {
		panel.Resources(scheduledTasksResource(p.viewAny).Placement(&p.placement))
	}
	panel.OnPrune("finished jobs", prune)
}

// Boot adds what this panel asks to keep to what the others do.
func (p *Plugin[U]) Boot(app *laravel.Registrar, panel halogen.PanelInfo) error {
	p.path = panel.Path
	kept := laravel.Builder[recorder](app)
	if kept.users == nil {
		kept.users, kept.queuing = map[string]reflect.Type{}, map[string]bool{}
	}
	kept.users[panel.Path] = reflect.TypeFor[U]()
	for _, task := range p.tasks {
		if task.queuing {
			kept.queuing[task.name] = true
		}
	}
	if p.finishedJobs {
		kept.keepJobs(p.retention, p.without)
	}

	return nil
}
