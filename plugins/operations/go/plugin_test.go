package operations_test

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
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
	dbschema "go.laravel.com/schema"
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

// sendReset is a job whose payload holds a token, and whose mail server
// refuses the message.
type sendReset struct{ Token string }

func (sendReset) JobName() string { return "accounts.send-reset" }

func (sendReset) Handle(context.Context) error {
	return errors.New("the mail server refused the message")
}

// charge is a payment whose provider answers or doesn't.
type charge struct {
	Payment  int
	Declined bool
}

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
	_, err = run.WaitFor(workflow.Token[string]("the bank's answer to payment " + strconv.Itoa(c.Payment)))

	return err
}

func panel(plugin *operations.Plugin[user]) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin)
}

func nightly(_ context.Context, s *schedule.Schedule) {
	s.Call("newsletter", func(context.Context) error { return nil }).Cron("0 7 * * *")
}

// The migrations of every test's application, since those that need one on
// PostgreSQL or MySQL share a database, which the first migrates.
var migrations = append([]db.Migration{
	{Name: "0001_01_01_000000_create_users_table", Run: func(ctx context.Context) error {
		return dbschema.Create(ctx, "users", func(table *dbschema.Blueprint) {
			table.ID()
			table.String("name")
		})
	}},
	{Name: "0001_01_01_000002_create_jobs_table", Run: queue.CreateTables},
	{Name: "0001_01_01_000003_create_workflow_tables", Run: workflow.CreateTables},
}, halogentest.FixtureMigrations...)

// newApp returns an application with the panel, on SQLite in memory or on
// the database that DATABASE_URL names, with the queue's and the workflows'
// tables and the schedule monitor's. Its jobs run as they're dispatched, as the
// workflows' steps do, unless options say otherwise.
func newApp(t testing.TB, options ...laraveltest.Option) *laraveltest.Client {
	t.Helper()
	plugin := operations.New[user]().
		Queues(operations.Queue{Connection: "database", Name: "mail"}, operations.Queue{Connection: "redis", Name: "mail"}).
		ScheduleMonitor()
	env := laraveltest.Env(map[string]string{
		"DATABASE_URL":   cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:"),
		"WORKFLOW_STORE": "database",
		// Nothing answers here, whatever Redis the machine runs.
		"REDIS_URL": "redis://127.0.0.1:1",
	})

	return laraveltest.New(t, laravel.Options{
		Drivers:    []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages:   []laravel.Package{panel(plugin)},
		Jobs:       []any{sendReset{}},
		Workflows:  []any{charge{}},
		Schedule:   nightly,
		Migrations: migrations,
	}, append([]laraveltest.Option{env, laraveltest.RefreshDatabase}, options...)...)
}

// newQueuedApp returns the application of newApp whose jobs wait on the
// database queue for a worker, as failJob's do.
func newQueuedApp(t testing.TB) *laraveltest.Client {
	t.Helper()

	return newApp(t, laraveltest.Queue("database"))
}

// failJob runs a sendReset on the database connection's queue name, where it
// fails for good, and returns its ID.
func failJob(t *testing.T, client *laraveltest.Client, name string) string {
	t.Helper()
	id, err := queue.OnConnection("database").OnQueue(name).Dispatch(client.Context(), sendReset{Token: "s3cret"})
	if err != nil {
		t.Fatal(err)
	}
	work(t, client, name)

	return string(id)
}

// work runs the next job of the database connection's queue name, which
// fails for good.
func work(t *testing.T, client *laraveltest.Client, name string) {
	t.Helper()
	ctx := client.Context()
	worker, err := queue.From(ctx).Worker("database")
	if err != nil {
		t.Fatal(err)
	}
	reserved, err := worker.Reserve(ctx, []string{name})
	if err != nil || reserved == nil {
		t.Fatalf("the job isn't on the queue: %v", err)
	}
	if processed, err := worker.Process(ctx, reserved); err != nil || processed.Outcome != queue.Failed {
		t.Fatalf("the job ended %v: %v", processed.Outcome, err)
	}
}

// valueOf returns a stat's value as the page shows it.
func valueOf(t *testing.T, stat schema.Stat) string {
	t.Helper()
	var value any
	if err := json.Unmarshal(stat.Value, &value); err != nil {
		t.Fatal(err)
	}

	return fmt.Sprint(value)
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
	checked := halogen.NewPanel("admin", func() auth.Ability[operations.CheckUser] {
		return func(context.Context, *operations.CheckUser) error { return nil }
	}).Renderer(react.New()).Plugins(operations.New[operations.CheckUser]())
	halogentest.AssertPluginConforms(t, checked, "operations", schemas)
}

// The abilities that a roles plugin grants: the Rust crate's names and answers, and the
// retry of a batch, which only Go has.
func TestThePanelListsThePluginsAbilitiesUnderTheNamesOfBothLanguages(t *testing.T) {
	admin := panel(operations.New[user]().ScheduleMonitor())
	laraveltest.New(t, laravel.Options{Drivers: []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver}, Packages: []laravel.Package{admin}})

	var listed []string
	for _, ability := range admin.Abilities(t.Context()) {
		allowed, err := admin.Allows(t.Context(), &viewer, ability)
		if err != nil {
			t.Fatal(err)
		}
		answer := "depends on the record"
		if allowed != nil {
			answer = map[bool]string{true: "allowed", false: "denied"}[*allowed]
		}
		listed = append(listed, ability.Slug+" · "+ability.Name+": "+answer)
	}
	slices.Sort(listed)
	want := slices.Sorted(slices.Values([]string{
		"batches · CancelBatch::authorize: depends on the record",
		"batches · OperationsPolicy::create: denied",
		"batches · OperationsPolicy::delete: depends on the record",
		"batches · OperationsPolicy::update: depends on the record",
		"batches · OperationsPolicy::view: depends on the record",
		"batches · OperationsPolicy::view_any: allowed",
		"failed-jobs · OperationsPolicy::create: denied",
		"failed-jobs · OperationsPolicy::delete: depends on the record",
		"failed-jobs · OperationsPolicy::update: depends on the record",
		"failed-jobs · OperationsPolicy::view: depends on the record",
		"failed-jobs · OperationsPolicy::view_any: allowed",
		"failed-jobs · RetryJob::authorize: depends on the record",
		"failed-jobs · RetryJobs::authorize: depends on the record",
		"queues · OperationsPolicy::view_any: allowed",
		"schedule · OperationsPolicy::create: denied",
		"schedule · OperationsPolicy::delete: depends on the record",
		"schedule · OperationsPolicy::update: depends on the record",
		"schedule · OperationsPolicy::view: depends on the record",
		"schedule · OperationsPolicy::view_any: allowed",
		"workflow-runs · CancelRun::authorize: depends on the record",
		"workflow-runs · OperationsPolicy::create: denied",
		"workflow-runs · OperationsPolicy::delete: depends on the record",
		"workflow-runs · OperationsPolicy::update: depends on the record",
		"workflow-runs · OperationsPolicy::view: depends on the record",
		"workflow-runs · OperationsPolicy::view_any: allowed",
		"workflow-runs · RetryRun::authorize: depends on the record",
		// Go alone retries a batch's failed jobs.
		"batches · RetryBatch::authorize: depends on the record",
	}))
	if !slices.Equal(listed, want) {
		t.Errorf("the panel lists\n%s\nnot\n%s", strings.Join(listed, "\n"), strings.Join(want, "\n"))
	}
}

func TestTheSidebarFilesThePagesInOneGroupAndCountsTheFailedJobs(t *testing.T) {
	client := newQueuedApp(t)
	failJob(t, client, "default")

	page := client.ActingAs(&manager).Get("/admin/queues").AssertOK()
	page.AssertProp("panel.navigation.0.label", "Operations")
	for i, label := range []string{"Queues", "Failed jobs", "Batches", "Workflows"} {
		page.AssertProp("panel.navigation.0.items."+strconv.Itoa(i)+".label", label)
	}
	page.ReloadOnly("navigationBadges").AssertOK().
		AssertProp("navigationBadges./admin/failed-jobs", map[string]any{"label": "1", "color": "danger"})
}

func TestTheQueuesPageHasACardForTheDefaultQueueAndEachNamedOne(t *testing.T) {
	client := newQueuedApp(t)
	if _, err := queue.OnConnection("database").Dispatch(client.Context(), sendReset{Token: "s3cret"}); err != nil {
		t.Fatal(err)
	}
	page := client.ActingAs(&viewer).Get("/admin/queues").AssertOK()

	var labels []string
	cards := halogentest.StatsOverviewData[operations.QueueSizes[user]](t, page).Stats
	for _, card := range cards {
		labels = append(labels, card.Label)
	}
	if want := []string{"default on database", "mail on database", "mail on redis"}; !slices.Equal(labels, want) {
		t.Fatalf("the cards are %v, not %v", labels, want)
	}
	if got := valueOf(t, cards[0]); got != "1" {
		t.Errorf("the default queue has %s jobs waiting", got)
	}
	description := ""
	if cards[0].Description != nil {
		description = *cards[0].Description
	}
	if _, ok := cards[0].DescriptionValues["oldest"]; !ok || !strings.HasSuffix(description, "The oldest was queued :oldest.") {
		t.Errorf("the default queue's card doesn't say when its oldest job was queued: %q", description)
	}
	if _, ok := cards[1].DescriptionValues["oldest"]; ok {
		t.Error("an empty queue has an oldest job")
	}
	if got := valueOf(t, cards[2]); got != "No answer" {
		t.Errorf("the card of an unreadable queue says %s", got)
	}
}

func TestTheFailedJobsAreListedNewestFirstWithoutTheirPayload(t *testing.T) {
	client := newQueuedApp(t)
	failJob(t, client, "default")
	client.Travel(time.Hour)
	newest := failJob(t, client, "mail")

	client.ActingAs(&viewer).Get("/admin/failed-jobs").AssertOK().
		AssertDontSee("s3cret").
		AssertProp("records.total", 2).
		AssertProp("records.data.0.job_id", newest).
		AssertProp("records.data.0.job", "accounts.send-reset").
		AssertPropMissing("records.data.0.error")
	client.ActingAs(&viewer).Get("/admin/failed-jobs?search=mail%20server").AssertOK().
		AssertProp("records.total", 2)
	client.ActingAs(&viewer).Get("/admin/failed-jobs/"+newest).AssertOK().
		AssertDontSee("s3cret").
		AssertProp("record.error", "the mail server refused the message")
}

func TestOnlyAUserWhoManagesTheWorkForgetsAFailedJob(t *testing.T) {
	client := newQueuedApp(t)
	job := "/admin/failed-jobs/" + failJob(t, client, "default")

	halogentest.CallAction(client.ActingAs(&viewer).Client, job, "delete", nil).AssertForbidden()
	if left := count(t, client.Context(), "failed_jobs"); left != 1 {
		t.Fatalf("%d failed jobs are left", left)
	}
	halogentest.CallAction(client.ActingAs(&manager).WithoutRedirects().Client, job, "delete", nil).AssertFound()
	if left := count(t, client.Context(), "failed_jobs"); left != 0 {
		t.Errorf("%d failed jobs are left", left)
	}
}

func TestOnlyAUserWhoManagesTheWorkForgetsASelectionOfFailedJobs(t *testing.T) {
	client := newQueuedApp(t)
	var keys []any
	for range 3 {
		keys = append(keys, failJob(t, client, "default"))
	}

	halogentest.CallBulkAction(client.ActingAs(&viewer).Client, "/admin/failed-jobs", "delete", keys[:2], nil)
	if left := count(t, client.Context(), "failed_jobs"); left != 3 {
		t.Fatalf("%d failed jobs are left after a viewer's run", left)
	}
	halogentest.CallBulkAction(client.ActingAs(&manager).From("/admin/failed-jobs").Client, "/admin/failed-jobs", "delete", keys[:2], nil).AssertOK()
	if left := count(t, client.Context(), "failed_jobs"); left != 1 {
		t.Errorf("%d failed jobs are left", left)
	}
}

func TestAJobThatCantBeQueuedAgainStays(t *testing.T) {
	client := newQueuedApp(t)
	id := failJob(t, client, "default")
	if _, err := db.Table("failed_jobs").Where("job_id", "=", id).Update(client.Context(), db.Values{"connection": "gone"}); err != nil {
		t.Fatal(err)
	}

	ran := halogentest.CallAction(client.ActingAs(&manager).From("/admin/failed-jobs").Client, "/admin/failed-jobs/"+id, "retry-job", nil)
	halogentest.AssertNotified(t, ran, schema.StatusDanger, "The job wasn't queued again. Another dispatch may hold its unique lock, and the log has the error.")
	if left := count(t, client.Context(), "failed_jobs"); left != 1 {
		t.Errorf("%d failed jobs are left", left)
	}
}

func TestASelectionOfFailedJobsIsQueuedAgainButForTheOneThatCantBe(t *testing.T) {
	client := newQueuedApp(t)
	ctx := client.Context()
	var keys []any
	for range 3 {
		keys = append(keys, failJob(t, client, "default"))
	}
	if _, err := db.Table("failed_jobs").Where("job_id", "=", keys[1]).Update(ctx, db.Values{"connection": "gone"}); err != nil {
		t.Fatal(err)
	}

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
	run, err := workflow.Start(client.Context(), charge{Payment: 1, Declined: true})
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&viewer).Get("/admin/workflow-runs/"+string(run)).AssertOK().
		AssertProp("record.status", "failed").
		AssertProp("record.steps.0.values.name", "charge the card")
	ran := halogentest.CallAction(client.ActingAs(&manager).From("/admin/workflow-runs").Client, "/admin/workflow-runs/"+string(run), "retry-run", nil)
	halogentest.AssertNotified(t, ran, schema.StatusSuccess, "The run goes on.")
}

func TestAPanelInVietnameseFiltersTheRunsByTheirStatusesInVietnamese(t *testing.T) {
	inVietnamese := laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages[0].(*halogen.Panel[user]).Locale("vi")
	})
	client := newApp(t, inVietnamese)

	client.ActingAs(&viewer).Get("/admin/workflow-runs").AssertOK().
		AssertProp("resource.table.filters.0.options.pending", "Đang chờ").
		AssertProp("resource.table.filters.0.options.failed", "Thất bại")
}

func TestARunThatGoesOnIsCancelledUnlessItIsAPanelsImport(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	run, err := workflow.Start(ctx, charge{Payment: 1})
	if err != nil {
		t.Fatal(err)
	}
	imported, err := workflow.Attribute("import", "subscribers").Attribute("rows", "12").Attribute("list", "subscribers:1").Start(ctx, charge{Payment: 2})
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
	client.ActingAs(&viewer).Get("/admin/schedule").AssertOK().AssertProp("panel.navigation.0.items.4.label", "Schedule")
	client.ActingAs(&writer).Get("/admin/schedule").AssertForbidden()
	health := func() string {
		t.Helper()
		page := client.ActingAs(&viewer).Get("/admin/schedule").AssertOK()
		for _, task := range page.Prop[[]operations.ScheduledTask]("records.data") {
			if task.Name == "newsletter" {
				return string(task.Health)
			}
		}
		t.Fatal("the page doesn't list the newsletter")

		return ""
	}

	if got := health(); got != "not_synced" {
		t.Errorf("before the sync, the newsletter is %s", got)
	}
	client.ActingAs(&viewer).Get("/admin/schedule").AssertOK().
		ReloadOnly("navigationBadges").AssertOK().
		AssertProp("navigationBadges./admin/schedule.color", "warning")
	if err := monitor.From(client.Context()).Sync(client.Context(), false); err != nil {
		t.Fatal(err)
	}
	if got := health(); got != "healthy" {
		t.Errorf("after the sync, the newsletter is %s", got)
	}
}

func TestAScheduledTaskListsItsNewestRuns(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	if err := monitor.From(ctx).Sync(ctx, false); err != nil {
		t.Fatal(err)
	}
	for _, log := range []struct {
		kind string
		ago  time.Duration
		meta map[string]any
	}{
		{monitor.Starting, 62 * time.Minute, nil},
		{monitor.Finished, 61 * time.Minute, map[string]any{"runtime": 60, "exit_code": 0}},
		{monitor.Starting, 2 * time.Minute, nil},
		{monitor.Failed, time.Minute, map[string]any{
			"runtime": 1.5, "exit_code": 1, "failure_message": "The mail server refused the message.", "output": "s3cret",
		}},
	} {
		if _, err := (monitor.DatabaseStore{}).Record(ctx, "newsletter", log.kind, log.meta, false, date.Now(ctx).Add(-log.ago)); err != nil {
			t.Fatal(err)
		}
	}

	client.ActingAs(&viewer).Get("/admin/schedule/newsletter").AssertOK().
		AssertDontSee("s3cret").
		AssertProp("record.runs.0.values.outcome", "failed").
		AssertProp("record.runs.0.values.took", "1.5\u00a0s").
		AssertProp("record.runs.0.values.exit_code", 1).
		AssertProp("record.runs.0.values.error", "The mail server refused the message.").
		AssertProp("record.runs.1.values.outcome", "succeeded").
		AssertProp("record.runs.1.values.took", "1\u00a0min 0\u00a0s").
		AssertPropMissing("record.runs.2")
	client.ActingAs(&writer).Get("/admin/schedule/newsletter").AssertForbidden()
	client.ActingAs(&viewer).Get("/admin/schedule/unknown").AssertNotFound()
}

func TestAUserWhoCantSeeTheWorkGetsNoneOfIt(t *testing.T) {
	client := newApp(t)
	for _, page := range []string{"queues", "failed-jobs", "batches", "workflow-runs"} {
		client.ActingAs(&writer).Get("/admin/" + page).AssertForbidden()
	}
}

func TestOnlyAUserWhoManagesTheWorkRetriesAFailedJob(t *testing.T) {
	client := newQueuedApp(t)
	job := "/admin/failed-jobs/" + failJob(t, client, "default")

	halogentest.CallAction(client.ActingAs(&viewer).Client, job, "retry-job", nil).AssertForbidden()
	if left := count(t, client.Context(), "failed_jobs"); left != 1 {
		t.Fatalf("%d failed jobs are left after a viewer's retry", left)
	}
	ran := halogentest.CallAction(client.ActingAs(&manager).From("/admin/failed-jobs").Client, job, "retry-job", nil)
	halogentest.AssertNotified(t, ran, schema.StatusSuccess, "The job is queued again.")
	if left := count(t, client.Context(), "failed_jobs"); left != 0 {
		t.Errorf("%d failed jobs are left", left)
	}
}

func TestABatchsFailedJobsAreQueuedAgain(t *testing.T) {
	client := newQueuedApp(t)
	resets := queue.NewBatch(sendReset{Token: "s3cret"}, sendReset{Token: "s3cret"}).Name("Password resets").AllowFailures()
	id, err := resets.OnConnection("database").OnQueue("default").Dispatch(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	work(t, client, "default")
	work(t, client, "default")
	batch := "/admin/batches/" + string(id)

	client.ActingAs(&viewer).Get(batch).AssertOK().AssertProp("record.state", "failing")
	halogentest.CallAction(client.ActingAs(&viewer).Client, batch, "retry-batch", nil).AssertForbidden()
	ran := halogentest.CallAction(client.ActingAs(&manager).From("/admin/batches").Client, batch, "retry-batch", nil)
	halogentest.AssertNotified(t, ran, schema.StatusSuccess, "The batch's 2 failed jobs are queued again.")
	if left := count(t, client.Context(), "failed_jobs"); left != 0 {
		t.Errorf("%d failed jobs are left", left)
	}
}

func TestOnlyAUserWhoManagesTheWorkRetriesOrCancelsARun(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	failed, err := workflow.Start(ctx, charge{Payment: 1, Declined: true})
	if err != nil {
		t.Fatal(err)
	}
	waiting, err := workflow.Start(ctx, charge{Payment: 2})
	if err != nil {
		t.Fatal(err)
	}

	halogentest.CallAction(client.ActingAs(&viewer).Client, "/admin/workflow-runs/"+string(failed), "retry-run", nil).AssertForbidden()
	halogentest.CallAction(client.ActingAs(&viewer).Client, "/admin/workflow-runs/"+string(waiting), "cancel-run", nil).AssertForbidden()
	for id, want := range map[workflow.RunID]workflow.Status{failed: workflow.Failed, waiting: workflow.Waiting} {
		if found, _, err := workflow.Find(ctx, id); err != nil || found.Status != want {
			t.Errorf("the run %s is %s: %v", id, found.Status, err)
		}
	}
}

func TestAFailedImportIsResumedByItsOwnerAndNotRetriedHere(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	imported, err := workflow.Attribute("import", "subscribers").Attribute("rows", "12").Attribute("list", "subscribers:1").Start(ctx, charge{Payment: 1, Declined: true})
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&viewer).Get("/admin/workflow-runs/"+string(imported)).AssertOK().
		AssertProp("record.resumed_by", "From the panel's notifications, which check that the import's file is still kept.")
	halogentest.CallAction(client.ActingAs(&manager).Client, "/admin/workflow-runs/"+string(imported), "retry-run", nil).AssertForbidden()
	if found, _, err := workflow.Find(ctx, imported); err != nil || found.Status != workflow.Failed {
		t.Errorf("the import's run is %s: %v", found.Status, err)
	}
}

func TestAFullLastPageOfRunsOffersNoNextOne(t *testing.T) {
	client := newApp(t)
	for payment := range 25 {
		if _, err := workflow.Start(client.Context(), charge{Payment: payment}); err != nil {
			t.Fatal(err)
		}
	}

	client.ActingAs(&viewer).Get("/admin/workflow-runs").AssertOK().
		AssertProp("records.to", 25).
		AssertProp("records.next_page_url", nil)
}

func TestWhateverIsGoneIsToldFromWhatIsOutOfReach(t *testing.T) {
	client := newQueuedApp(t)
	ctx := client.Context()
	id := failJob(t, client, "default")
	run, err := workflow.Start(ctx, charge{Payment: 1})
	if err != nil {
		t.Fatal(err)
	}

	exists := func(store interface {
		Exists(ctx context.Context, key string) (bool, error)
	}, key string, want bool,
	) {
		t.Helper()
		if got, err := store.Exists(ctx, key); err != nil || got != want {
			t.Errorf("%T holds %s: %t, %v", store, key, got, err)
		}
	}
	exists(operations.FailedJobs[user]{}, id, true)
	halogentest.CallAction(client.ActingAs(&manager).From("/admin/failed-jobs").Client, "/admin/failed-jobs/"+id, "delete", nil).AssertOK()
	exists(operations.FailedJobs[user]{}, id, false)
	exists(operations.Batches[user]{}, "0199f3c2-5b8d-7f3e-9a16-2d4b8e0c7f53", false)
	exists(operations.WorkflowRuns[user]{}, string(run), true)
	exists(operations.WorkflowRuns[user]{}, "not-a-run", false)
}
