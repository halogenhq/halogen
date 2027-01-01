package operations_test

import (
	"cmp"
	"context"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	dbschema "go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/console"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	operations "github.com/halogenhq/halogen-operations/go"
)

// staffer is a user in the users table, by whose ID a queued run reads them
// again. The first manages the queued work, and the others see it.
type staffer struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

func (staffer) TableName() string           { return "users" }
func (s staffer) AuthIdentifier() string    { return strconv.FormatInt(s.ID, 10) }
func (staffer) AuthPassword() string        { return "" }
func (staffer) AuthRememberToken() string   { return "" }
func (staffer) CanViewOperations() bool     { return true }
func (s staffer) CanManageOperations() bool { return s.ID == 1 }

var (
	ada = staffer{ID: 1, Name: "Ada"}
	bao = staffer{ID: 2, Name: "Bao"}
)

type sendReminder struct{}

func (sendReminder) JobName() string              { return "tests.send-reminder" }
func (sendReminder) Handle(context.Context) error { return nil }

type countView struct{}

func (countView) JobName() string              { return "tests.count-view" }
func (countView) Handle(context.Context) error { return nil }

type rebuildIndex struct{}

func (rebuildIndex) Definition(d *action.Definition[operations.Task, struct{}]) *action.Definition[operations.Task, struct{}] {
	return d.Label("Rebuild the index").
		RequiresConfirmation().
		ModalDescription("Every product is indexed again.").
		Queue("search").
		WithoutOverlapping()
}

func (rebuildIndex) Authorize(_ context.Context, user *staffer, _ *operations.Task) error {
	return auth.Allow(user.CanManageOperations())
}

func (rebuildIndex) Handle(context.Context, *operations.Task, *staffer, struct{}) (*action.Result, error) {
	return action.Success("The index is rebuilt."), nil
}

// sendReminders puts its work on a queue and ends before it.
type sendReminders struct{}

func (sendReminders) Definition(d *action.Definition[operations.Task, struct{}]) *action.Definition[operations.Task, struct{}] {
	return d.Label("Send the reminders").Queued()
}

func (sendReminders) Authorize(context.Context, *staffer, *operations.Task) error { return nil }

func (sendReminders) Handle(ctx context.Context, _ *operations.Task, _ *staffer, _ struct{}) (*action.Result, error) {
	_, err := queue.Dispatch(ctx, sendReminder{})

	return action.Success("The reminders are queued."), err
}

func staffPanel(plugin *operations.Plugin[staffer]) *halogen.Panel[staffer] {
	return halogen.NewPanel("admin", func() auth.Ability[staffer] {
		return func(context.Context, *staffer) error { return nil }
	}).
		Renderer(react.New()).
		DatabaseNotifications(halogentest.FixtureNotifications()).
		Plugins(plugin)
}

// newStaffApp returns an application of Ada and Bao whose jobs wait on the
// database queue for a worker, with what the plugin keeps.
func newStaffApp(t *testing.T, plugin *operations.Plugin[staffer]) *laraveltest.Client {
	t.Helper()
	client := laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: []laravel.Package{staffPanel(plugin), console.New[staffer]()},
		Jobs:     []any{sendReminder{}, countView{}, sendReset{}},
		Migrations: append([]db.Migration{
			{Name: "0001_01_01_000000_create_users_table", Run: func(ctx context.Context) error {
				return dbschema.Create(ctx, "users", func(table *dbschema.Blueprint) {
					table.ID()
					table.String("name")
				})
			}},
			{Name: "0001_01_01_000002_create_jobs_table", Run: queue.CreateTables},
		}, halogentest.FixtureMigrations...),
	}, laraveltest.Env(map[string]string{
		"APP_KEY":      "base64:aGFsb2dlbi1vcGVyYXRpb25zLXRlc3Qta2V5LTMyYnk=",
		"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:"),
	}), laraveltest.RefreshDatabase, laraveltest.Queue("database"))
	for _, user := range []staffer{ada, bao} {
		if err := db.Table("users").Insert(client.Context(), db.Values{"id": user.ID, "name": user.Name}); err != nil {
			t.Fatal(err)
		}
	}

	return client
}

// run runs job on a worker.
func run(t *testing.T, client *laraveltest.Client, job any) {
	t.Helper()
	ctx := client.Context()
	if _, err := queue.OnConnection("database").OnQueue("default").Dispatch(ctx, job); err != nil {
		t.Fatal(err)
	}
	worker, err := queue.From(ctx).Worker("database")
	if err != nil {
		t.Fatal(err)
	}
	reserved, err := worker.Reserve(ctx, []string{"default"})
	if err != nil || reserved == nil {
		t.Fatalf("the job isn't on the queue: %v", err)
	}
	if _, err := worker.Process(ctx, reserved); err != nil {
		t.Fatal(err)
	}
}

func keptRuns(t *testing.T, client *laraveltest.Client) []operations.FinishedJob {
	t.Helper()
	runs, err := model.Query[operations.FinishedJob]().OrderBy("id").Get(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return runs
}

func TestTheFinishedJobsAreWhatTheWorkerEnded(t *testing.T) {
	client := newStaffApp(t, operations.New[staffer]().
		FinishedJobs().
		FinishedJobsRetention(48*time.Hour).
		WithoutFinishedJobs("tests.count-view"))
	run(t, client, sendReminder{})
	run(t, client, countView{})
	run(t, client, sendReset{Token: "s3cret"})

	var listed []string
	for _, job := range keptRuns(t, client) {
		listed = append(listed, job.Name+" "+string(job.Kind)+" "+string(job.Outcome))
	}
	if want := []string{"tests.send-reminder job succeeded", "accounts.send-reset job failed"}; !slices.Equal(listed, want) {
		t.Fatalf("the plugin keeps %v, not %v", listed, want)
	}
	client.ActingAs(&bao).Get("/admin/finished-jobs").AssertOK().
		AssertDontSee("s3cret").
		AssertDontSee("the mail server refused the message").
		AssertProp("records.data.0.label", "accounts.send-reset").
		AssertProp("records.data.0.attempts", 1).
		AssertProp("records.data.1.label", "tests.send-reminder")

	for run, ago := range map[string]time.Duration{"01JGZ0000000000000000000AA": 300, "01JGZ0000000000000000000BB": 400} {
		err := db.Table("halogen_operations_runs").Insert(client.Context(), db.Values{
			"run_id": run, "kind": "task", "name": "rebuild-index", "label": "Rebuild the index", "outcome": "succeeded",
			"finished_at": time.Now().Add(-ago * 24 * time.Hour), "panel": "/admin", "user_id": "1",
		})
		if err != nil {
			t.Fatal(err)
		}
	}
	client.Travel(72 * time.Hour)
	client.Command("halogen:prune").AssertSuccessful()
	if left := keptRuns(t, client); len(left) != 1 || left[0].RunID != "01JGZ0000000000000000000AA" {
		t.Errorf("the prune leaves %+v, and not the task's run of this year alone", left)
	}
}

func TestNoFinishedJobIsKeptUntilTheApplicationAsks(t *testing.T) {
	client := newStaffApp(t, operations.New[staffer]())
	run(t, client, sendReminder{})
	if left := len(keptRuns(t, client)); left != 0 {
		t.Errorf("the plugin keeps %d jobs", left)
	}
	client.ActingAs(&ada).Get("/admin/finished-jobs").AssertNotFound()
	client.ActingAs(&ada).Get("/admin/operations-tasks").AssertNotFound()
}

const tasksPage = "/admin/operations-tasks"

func withTasks() *operations.Plugin[staffer] {
	return operations.New[staffer]().
		Tasks(operations.NewTask(rebuildIndex{}), operations.NewTask(sendReminders{}).Queuing())
}

func start(client *laraveltest.Client, user *staffer, task, name string) {
	halogentest.CallAction(client.ActingAs(user).From(tasksPage).Client, tasksPage+"/"+task, name, nil).AssertOK()
}

// A task is a queued action on a record of a store, and its run is a row
// whether or not the finished jobs are kept.
func TestATaskRunsOnItsQueueAndKeepsItsRuns(t *testing.T) {
	client := newStaffApp(t, withTasks())
	fake := queuetest.New(client)
	notifications := notificationtest.New(client)
	client.ActingAs(&bao).Get(tasksPage).AssertOK().
		AssertProp("records.data.0.label", "Rebuild the index").
		AssertProp("records.data.0.description", "Every product is indexed again.").
		AssertProp("records.data.0.outcome", nil).
		AssertProp("records.data.1.label", "Send the reminders")

	halogentest.CallAction(client.ActingAs(&bao).Client, tasksPage+"/rebuild-index", "rebuild-index", nil).AssertForbidden()
	halogentest.CallAction(client.ActingAs(&ada).Client, tasksPage+"/send-reminders", "rebuild-index", nil).AssertForbidden()
	if batches := fake.Batches(); len(batches) > 0 {
		t.Fatalf("a refused press queued %+v", batches)
	}

	start(client, &ada, "rebuild-index", "rebuild-index")
	batch := halogentest.QueuedRun(t, fake, "operations-tasks")
	if batch.Queue != "search" {
		t.Errorf("the run is on the queue %q", batch.Queue)
	}
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
	}
	client.ActingAs(&bao).Get(tasksPage).AssertOK().AssertProp("records.data.0.outcome", "running")
	halogentest.RunBatchFinally(t, client.Context(), batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, fake, "operations-tasks")).AssertSucceeded()
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, &ada, func(n schema.Notification) bool {
		return n.Title == "The index is rebuilt." && n.Status == schema.StatusSuccess
	})

	client.ActingAs(&bao).Get(tasksPage).AssertOK().
		AssertProp("records.data.0.outcome", "succeeded").
		AssertProp("records.data.0.started_by", "Ada").
		AssertProp("records.data.1.outcome", nil)
	client.ActingAs(&bao).Get(tasksPage+"/rebuild-index").AssertOK().
		AssertProp("record.runs.0.values.outcome", "succeeded").
		AssertProp("record.runs.0.values.started_by", "Ada").
		AssertPropMissing("record.runs.1")
}

func TestATaskThatQueuesItsWorkReadsQueued(t *testing.T) {
	client := newStaffApp(t, withTasks())
	fake := queuetest.New(client)
	notificationtest.New(client)
	start(client, &bao, "send-reminders", "send-reminders")
	batch := halogentest.QueuedRun(t, fake, "operations-tasks")
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
	}
	halogentest.RunBatchFinally(t, client.Context(), batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, fake, "operations-tasks")).AssertSucceeded()

	runs := keptRuns(t, client)
	if len(runs) != 1 || runs[0].Kind != operations.RunKindTask || runs[0].Outcome != operations.RunOutcomeQueued || *runs[0].UserID != "2" {
		t.Errorf("the plugin keeps %+v", runs)
	}
}

// A worker that died leaves its run without an end, which shows as failed
// after a day, and the prune ends it.
func TestARunThatNeverEndsIsAFailedOneAfterADay(t *testing.T) {
	client := newStaffApp(t, withTasks())
	err := db.Table("halogen_operations_runs").Insert(client.Context(), db.Values{
		"run_id": "01JGZ0000000000000000000AA", "kind": "task", "name": "rebuild-index", "label": "Rebuild the index",
		"outcome": "running", "started_at": time.Now(), "panel": "/admin", "user_id": "1",
	})
	if err != nil {
		t.Fatal(err)
	}
	client.Travel(25 * time.Hour)
	client.ActingAs(&bao).Get(tasksPage).AssertOK().AssertProp("records.data.0.outcome", "failed")
	client.Command("halogen:prune").AssertSuccessful()
	if runs := keptRuns(t, client); len(runs) != 1 || runs[0].Outcome != operations.RunOutcomeFailed || runs[0].FinishedAt == nil {
		t.Errorf("the prune leaves %+v", runs)
	}
}

// The key of a user of another panel's may be another user's here.
func TestAStarterFromAPanelOfOtherUsersGoesByTheKey(t *testing.T) {
	client := newStaffApp(t, operations.New[staffer]().FinishedJobs())
	for panel, run := range map[string]string{"/admin": "01JGZ0000000000000000000AA", "/readers": "01JGZ0000000000000000000BB"} {
		err := db.Table("halogen_operations_runs").Insert(client.Context(), db.Values{
			"run_id": run, "kind": "action", "name": "send", "label": panel, "outcome": "succeeded",
			"finished_at": time.Now(), "panel": panel, "user_id": "1",
		})
		if err != nil {
			t.Fatal(err)
		}
	}
	page := client.ActingAs(&bao).Get("/admin/finished-jobs").AssertOK()
	shown := page.ReloadOnly("lazyStates").Prop[map[string]struct {
		StartedBy string `json:"started_by"`
	}]("lazyStates")
	for _, run := range keptRuns(t, client) {
		want := map[string]string{"/admin": "Ada", "/readers": "1"}[run.Label]
		if got := shown[strconv.FormatInt(run.ID, 10)].StartedBy; got != want {
			t.Errorf("the run of %s was started by %q, not %q", run.Label, got, want)
		}
	}
	if people := page.Prop[map[string]string]("filters.2.options"); len(people) != 1 || people["1"] != "Ada" {
		t.Errorf("the filter offers %v", people)
	}
	client.ActingAs(&bao).Get("/admin/finished-jobs?filter[user_id]=2").AssertOK().AssertPropMissing("records.data.0")
}

type countProducts struct{ rebuildIndex }

func (countProducts) Definition(d *action.Definition[operations.Task, struct{}]) *action.Definition[operations.Task, struct{}] {
	return d.Label("Count the products")
}

func TestThePanelRefusesATaskOfTheRequestAndARetentionThatKeepsNothing(t *testing.T) {
	err := staffPanel(operations.New[staffer]().
		FinishedJobsRetention(0).
		Tasks(operations.NewTask(countProducts{}))).Check()
	for _, want := range []string{
		"the task count-products runs in the request that starts it",
		"the finished jobs' retention of 0s is shorter than a second",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the panel boots with %v, and not %q", err, want)
		}
	}
}

func TestAPluginWithTasksAndFinishedJobsConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, staffPanel(withTasks().FinishedJobs()), "operations", os.DirFS(t.TempDir()))
}
