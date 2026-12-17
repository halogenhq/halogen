package operations_test

import (
	"cmp"
	"context"
	"errors"
	"os"
	"slices"
	"strconv"
	"testing"
	"time"

	monitor "github.com/spatie/laravel-schedule-monitor-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/queue"
	"go.laravel.com/schedule"
	"go.laravel.com/workflow"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	operations "github.com/halogenhq/halogen-operations/go"
)

// user is the tests' user. The first manages the queued work, the second
// sees it, and the third doesn't.
type user struct{ ID int64 }

func (u user) AuthIdentifier() string    { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string        { return "" }
func (user) AuthRememberToken() string   { return "" }
func (u user) CanViewOperations() bool   { return u.ID <= 2 }
func (u user) CanManageOperations() bool { return u.ID == 1 }

var (
	manager = user{ID: 1}
	viewer  = user{ID: 2}
	writer  = user{ID: 3}
)

// everyone lets every user into the panel.
func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

// sendReset is a job whose payload holds a token.
type sendReset struct{ Token string }

func (sendReset) Handle(context.Context) error { return nil }

// charge is a payment whose provider answers or doesn't.
type charge struct{ Declined bool }

func (c charge) Handle(run *workflow.Run) error {
	err := run.Do("charge the card", func(context.Context) error {
		if c.Declined {
			return errors.New("the card was declined")
		}

		return nil
	}, workflow.Tries(1))
	if err != nil {
		return err
	}
	_, err = run.WaitFor(workflow.Token[string]("the bank's answer"))

	return err
}

func panel(plugin *operations.Plugin[user]) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin)
}

func nightly(_ context.Context, s *schedule.Schedule) {
	s.Call("newsletter", func(context.Context) error { return nil }).Cron("0 7 * * *")
}

// newApp returns an application with the panel, on SQLite in memory or on
// the database that DATABASE_URL names, with the queue's and the workflows'
// tables.
func newApp(t testing.TB) *laraveltest.Client {
	t.Helper()
	plugin := operations.New[user]().
		Queues(operations.Queue{Connection: "database", Name: "mail"}).
		ScheduleMonitor()

	return laraveltest.New(t, laravel.Options{
		Drivers:   []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages:  []laravel.Package{panel(plugin)},
		Jobs:      []any{sendReset{}},
		Workflows: []any{charge{}},
		Schedule:  nightly,
		Migrations: []db.Migration{
			{Name: "0001_01_01_000002_create_jobs_table", Run: queue.CreateTables},
			{Name: "0001_01_01_000003_create_workflow_tables", Run: workflow.CreateTables},
		},
	},
		laraveltest.Env(map[string]string{
			"DATABASE_URL":   cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:"),
			"WORKFLOW_STORE": "database",
		}),
		laraveltest.RefreshDatabase,
	)
}

func failJob(t *testing.T, ctx context.Context, id, queue string, ago time.Duration) {
	t.Helper()
	err := db.Table("failed_jobs").Insert(ctx, db.Values{
		"job_id":     id,
		"connection": "database",
		"queue":      queue,
		"payload":    `{"job":"accounts.send-reset","data":{"Token":"s3cret"}}`,
		"error":      "The mail server refused the message.",
		"failed_at":  date.Now(ctx).Add(-ago),
	})
	if err != nil {
		t.Fatal(err)
	}
}

func count(t *testing.T, ctx context.Context, table string) int {
	t.Helper()
	rows, err := db.Table(table).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return rows
}

func TestThePluginConforms(t *testing.T) {
	schemas := os.DirFS(t.TempDir())
	halogentest.AssertPluginConforms(t, panel(operations.New[user]()), "operations", schemas)
	halogentest.AssertPluginConforms(t, panel(operations.New[user]().
		NavigationGroup("Administration").
		Queues(operations.Queue{Connection: "redis", Name: "mail"}).
		ScheduleMonitor()), "operations", schemas)
	halogentest.AssertPluginConforms(t, panel(operations.New[user]().Cluster(halogen.NewCluster("Support"))), "operations", schemas)
}

func TestTheSidebarFilesThePagesInOneGroupAndCountsTheFailedJobs(t *testing.T) {
	client := newApp(t)
	failJob(t, client.Context(), "job-1", "default", 5*time.Minute)

	page := client.ActingAs(&manager).Get("/admin/queues").AssertOK()
	page.AssertProp("panel.navigation.0.label", "Operations")
	for i, label := range []string{"Queues", "Failed jobs", "Batches", "Workflows", "Schedule"} {
		page.AssertProp("panel.navigation.0.items."+strconv.Itoa(i)+".label", label)
	}
	page.ReloadOnly("navigationBadges").AssertOK().
		AssertProp("navigationBadges", map[string]any{"/admin/failed-jobs": map[string]any{"label": "1", "color": "danger"}})
}

func TestTheQueuesPageHasACardForEachQueueThatKeepsJobs(t *testing.T) {
	page := newApp(t).ActingAs(&viewer).Get("/admin/queues").AssertOK()

	var labels []string
	for _, card := range halogentest.StatsOverviewData[operations.QueueSizes[user]](t, page).Stats {
		labels = append(labels, card.Label)
	}
	for _, label := range []string{"default on database", "mail on database"} {
		if !slices.Contains(labels, label) {
			t.Errorf("the cards %v lack %q", labels, label)
		}
	}
}

func TestTheFailedJobsAreListedNewestFirstWithoutTheirPayload(t *testing.T) {
	client := newApp(t)
	failJob(t, client.Context(), "job-1", "default", time.Hour)
	failJob(t, client.Context(), "job-2", "mail", 5*time.Minute)

	client.ActingAs(&viewer).Get("/admin/failed-jobs").AssertOK().
		AssertDontSee("s3cret").
		AssertProp("records.total", 2).
		AssertProp("records.data.0.job_id", "job-2").
		AssertProp("records.data.0.job", "accounts.send-reset").
		AssertPropMissing("records.data.0.error")
	client.ActingAs(&viewer).Get("/admin/failed-jobs?search=mail%20server").AssertOK().
		AssertProp("records.total", 2)
	client.ActingAs(&viewer).Get("/admin/failed-jobs/job-2").AssertOK().
		AssertDontSee("s3cret").
		AssertProp("record.error", "The mail server refused the message.")
}

func TestOnlyAUserWhoManagesTheWorkForgetsAFailedJob(t *testing.T) {
	client := newApp(t)
	failJob(t, client.Context(), "job-1", "default", time.Minute)

	halogentest.CallAction(client.ActingAs(&viewer).Client, "/admin/failed-jobs/job-1", "delete", nil).AssertForbidden()
	if left := count(t, client.Context(), "failed_jobs"); left != 1 {
		t.Fatalf("%d failed jobs are left", left)
	}
	halogentest.CallAction(client.ActingAs(&manager).Client, "/admin/failed-jobs/job-1", "delete", nil).AssertFound()
	if left := count(t, client.Context(), "failed_jobs"); left != 0 {
		t.Errorf("%d failed jobs are left", left)
	}
}

func TestAJobThatCantBeQueuedAgainStays(t *testing.T) {
	client := newApp(t)
	failJob(t, client.Context(), "job-1", "default", time.Minute)
	if _, err := db.Table("failed_jobs").Where("job_id", "=", "job-1").Update(client.Context(), db.Values{"connection": "gone"}); err != nil {
		t.Fatal(err)
	}

	ran := halogentest.CallAction(client.ActingAs(&manager).From("/admin/failed-jobs").Client, "/admin/failed-jobs/job-1", "retry-job", nil)
	halogentest.AssertNotified(t, ran, schema.StatusDanger, "The job wasn't queued again. Another dispatch may hold its unique lock, and the log has the error.")
	if left := count(t, client.Context(), "failed_jobs"); left != 1 {
		t.Errorf("%d failed jobs are left", left)
	}
}

func TestASelectionOfFailedJobsIsQueuedAgainButForTheOneThatCantBe(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	for _, id := range []string{"job-1", "job-2", "job-3"} {
		failJob(t, ctx, id, "default", time.Minute)
	}
	if _, err := db.Table("failed_jobs").Where("job_id", "=", "job-2").Update(ctx, db.Values{"connection": "gone"}); err != nil {
		t.Fatal(err)
	}
	keys := []any{"job-1", "job-2", "job-3"}

	halogentest.CallBulkAction(client.ActingAs(&viewer).Client, "/admin/failed-jobs", "retry-jobs", keys, nil)
	if left := count(t, ctx, "failed_jobs"); left != 3 {
		t.Fatalf("%d failed jobs are left after a viewer's run", left)
	}
	halogentest.CallBulkAction(client.ActingAs(&manager).From("/admin/failed-jobs").Client, "/admin/failed-jobs", "retry-jobs", keys, nil)
	if left := count(t, ctx, "failed_jobs"); left != 1 {
		t.Errorf("%d failed jobs are left", left)
	}
}

func TestABatchShowsItsProgressAndIsCancelled(t *testing.T) {
	const id = "0199f3c2-5b8d-7f3e-9a16-2d4b8e0c7f53"
	client := newApp(t)
	err := db.Table("job_batches").Insert(client.Context(), db.Values{
		"id": id, "name": "Import of subscribers", "total_jobs": 4, "pending_jobs": 3, "failed_jobs": 1,
		"options": "{}", "created_at": date.Now(client.Context()),
	})
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&viewer).Get("/admin/batches").AssertOK().
		AssertProp("records.data.0.name", "Import of subscribers").
		AssertProp("records.data.0.state", "failing").
		AssertProp("records.data.0.progress", 25)
	halogentest.CallAction(client.ActingAs(&viewer).Client, "/admin/batches/"+id, "cancel-batch", nil).AssertForbidden()
	ran := halogentest.CallAction(client.ActingAs(&manager).From("/admin/batches").Client, "/admin/batches/"+id, "cancel-batch", nil)
	halogentest.AssertNotified(t, ran, schema.StatusSuccess, "The batch is cancelled.")
	client.ActingAs(&viewer).Get("/admin/batches").AssertOK().AssertProp("records.data.0.state", "cancelled")
}

func TestAFailedRunShowsItsStepAndIsRetried(t *testing.T) {
	client := newApp(t)
	run, err := workflow.Start(client.Context(), charge{Declined: true})
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&viewer).Get("/admin/workflow-runs/"+string(run)).AssertOK().
		AssertProp("record.status", "failed").
		AssertProp("record.steps.0.name", "charge the card")
	ran := halogentest.CallAction(client.ActingAs(&manager).From("/admin/workflow-runs").Client, "/admin/workflow-runs/"+string(run), "retry-run", nil)
	halogentest.AssertNotified(t, ran, schema.StatusSuccess, "The run goes on.")
}

func TestARunThatGoesOnIsCancelledUnlessItIsAPanelsImport(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	run, err := workflow.Start(ctx, charge{})
	if err != nil {
		t.Fatal(err)
	}
	imported, err := workflow.Attribute("import", "subscribers").Attribute("rows", "12").Attribute("list", "subscribers:1").Start(ctx, charge{})
	if err != nil {
		t.Fatal(err)
	}
	status := func(id workflow.RunID) workflow.Status {
		found, _, err := workflow.Find(ctx, id)
		if err != nil {
			t.Fatal(err)
		}

		return found.Status
	}
	cancel := func(id workflow.RunID) {
		halogentest.CallAction(client.ActingAs(&manager).From("/admin/workflow-runs").Client, "/admin/workflow-runs/"+string(id), "cancel-run", nil)
	}

	cancel(imported)
	if got := status(imported); got != workflow.Waiting {
		t.Errorf("the import's run is %s", got)
	}
	cancel(run)
	if got := status(run); got != workflow.Cancelled {
		t.Errorf("the run is %s", got)
	}
}

func TestTheScheduleSaysWhichTaskIsNotSynced(t *testing.T) {
	client := newApp(t)
	client.ActingAs(&viewer).Get("/admin/schedule").AssertOK().
		AssertProp("table.records.data.0.name", "newsletter").
		AssertProp("table.records.data.0.health", "not_synced")
	if err := monitor.From(client.Context()).Sync(client.Context(), false); err != nil {
		t.Fatal(err)
	}
	client.ActingAs(&viewer).Get("/admin/schedule").AssertOK().AssertProp("table.records.data.0.health", "healthy")
}

func TestAUserWhoCantSeeTheWorkGetsNoneOfIt(t *testing.T) {
	client := newApp(t)
	for _, page := range []string{"queues", "failed-jobs", "batches", "workflow-runs", "schedule"} {
		client.ActingAs(&writer).Get("/admin/" + page).AssertForbidden()
	}
}
