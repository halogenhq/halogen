package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"slices"
	"strconv"
	"testing"
	"testing/synctest"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/queuetest"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/turn/turntest"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

func TestAQueuedRunSplitsItsSelectionIntoJobsOfAHundredButAnAtomicOnesNot(t *testing.T) {
	keys := make([]string, 250)
	for i := range keys {
		keys[i] = strconv.Itoa(i + 1)
	}
	for _, c := range []struct {
		atomic bool
		jobs   []int
	}{
		{false, []int{100, 100, 50}},
		// A record past the first 100 that fails rolls back the records
		// before it only when they run in the same job.
		{true, []int{250}},
	} {
		run := queuedRun{Kind: queuedBulk, Keys: keys, Chunk: chunkOf(&bind.Action{Atomic: c.atomic}, len(keys))}
		if run.chunks() != len(c.jobs) {
			t.Fatalf("an atomic (%v) run of 250 records takes %d jobs, not %d", c.atomic, run.chunks(), len(c.jobs))
		}
		for chunk, want := range c.jobs {
			if got := len(run.part(chunk).Keys); got != want {
				t.Errorf("job %d of an atomic (%v) run runs on %d records, not %d", chunk, c.atomic, got, want)
			}
		}
	}
	if run := (queuedRun{Chunk: chunkOf(&bind.Action{Atomic: true}, 0)}); run.Chunk != 1 {
		t.Errorf("an atomic run of no records chunks by %d", run.Chunk)
	}
}

// The queue encodes the run in each job's payload, the action's queue, timeout and lock included.
func TestAQueuedRunKeepsItsOptionsThroughTheJobsPayload(t *testing.T) {
	sent := queuedRun{Kind: queuedPage, Queue: "search", Timeout: int64(30 * time.Minute), Lock: &heldLock{Name: "lock", Owner: "owner"}}
	encoded, err := json.Marshal(sent)
	if err != nil {
		t.Fatal(err)
	}
	var read queuedRun
	if err := json.Unmarshal(encoded, &read); err != nil {
		t.Fatal(err)
	}
	if read.Kind != queuedPage || read.Queue != "search" || time.Duration(read.Timeout) != 30*time.Minute || *read.Lock != *sent.Lock {
		t.Errorf("the run reads back as %+v from %s", read, encoded)
	}
}

func TestTheEventsOfAQueuedRunNameItsPlace(t *testing.T) {
	p := &panel{id: "admin", path: "/admin"}
	page := queuedRun{ID: "01J", Origin: origin{Resource: "reports/traffic", Owner: "31"}, Action: "rebuild", Kind: queuedPage, Chunk: queuedChunk}
	if got := page.started(t.Context(), p); got.Page != "reports/traffic" || got.Resource != "" || got.Records != 0 {
		t.Errorf("the run of a page's action starts as %+v", got)
	}
	related := queuedRun{ID: "01J", Origin: origin{Resource: "staff", Record: "7", Relation: "posts"}, Kind: queuedBulk, Keys: make([]string, 150), Chunk: queuedChunk}.part(1)
	if got := related.started(t.Context(), p); got.Resource != "staff/7/relations/posts" || got.Page != "" || got.Records != 150 {
		t.Errorf("the run of a relation manager's action starts as %+v", got)
	}
}

func TestAnImportIsKeyedByItsUserPanelTenantAndList(t *testing.T) {
	list := origin{Panel: "admin", Resource: "subscribers", Owner: "31"}
	related := origin{Panel: "admin", TenantKey: "1", Resource: "staff", Record: "7", Relation: "posts", Owner: "31"}
	nested := origin{Panel: "admin", TenantKey: "a b", Resource: "meetups/agenda-items", Parent: "x/y", Owner: "31"}
	for _, c := range []struct {
		at         origin
		key, batch string
	}{
		{list, "halogen.import.31/admin//subscribers", "halogen.import.subscribers"},
		{related, "halogen.import.31/admin/1/staff/7/relations/posts", "halogen.import.staff.posts"},
		{nested, "halogen.import.31/admin/a%20b/meetups/x%2Fy/agenda-items", "halogen.import.meetups/agenda-items"},
	} {
		if key := (&queuedImport{Origin: c.at}).uniqueKey(); key != c.key {
			t.Errorf("the import's key is %s, not %s", key, c.key)
		}
		if batch := c.at.batchName("import"); batch != c.batch {
			t.Errorf("the import's batches are named %s, not %s", batch, c.batch)
		}
	}
	if batch := related.batchName("action", "publish"); batch != "halogen.action.staff.posts.publish" {
		t.Errorf("the action's batch is named %s", batch)
	}
}

func TestAnImportsWorkFilesNameItAndNoOtherFileDoes(t *testing.T) {
	directory := origin{Panel: "admin", Tenant: "forge", TenantKey: "1", Resource: "subscribers", Owner: "7"}.directory()
	im := queuedImport{ID: "01KCB4Q4ZQ0000000000000000", Origin: origin{Panel: "admin", Tenant: "forge", TenantKey: "1", Resource: "subscribers", Owner: "7"}}
	for _, file := range []string{im.chunkFile(0), im.resultFile(12)} {
		if id, ok := importOfWorkFile(file); !ok || id != im.ID {
			t.Errorf("the work file %s names the import %q, %v", file, id, ok)
		}
	}
	// A relation manager's import works in its own directory.
	managed := im
	managed.Origin.Record, managed.Origin.Relation = "12", "subscribers"
	if id, ok := importOfWorkFile(managed.chunkFile(1)); !ok || id != im.ID {
		t.Errorf("a manager's work file names the import %q, %v", id, ok)
	}
	for _, file := range []string{
		importFailuresFile(im.Origin, im.ID),
		directory + "/01KCB4Q4ZQ0000000000000000.csv",
		directory + "/imports/not-an-import/000000.json",
		// A resource whose slug is imports exports into a directory of
		// that name.
		origin{Panel: "admin", Resource: "imports", Owner: "7"}.directory() + "/01KCB4Q4ZQ0000000000000000.csv",
	} {
		if id, ok := importOfWorkFile(file); ok {
			t.Errorf("%s names the import %s", file, id)
		}
	}
}

func TestAQueuedBulkRunsToastKeepsTheActionsTitles(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } })
	if problems := panel.engine.languages.boot(); len(problems) > 0 {
		t.Fatal(problems)
	}
	action := &bind.Action{SuccessTitle: "Every reader got the email", FailureTitle: "Not every reader got the email"}
	run := &queuedRun{Kind: queuedBulk, Label: "Email the readers", Keys: []string{"1", "2"}, Chunk: chunkOf(action, 2), SuccessTitle: action.SuccessTitle, FailureTitle: action.FailureTitle}

	// A cancelled run attempted none of its records.
	toast, _, err := panel.engine.finishRun(client.Context(), run, true)
	if err != nil {
		t.Fatal(err)
	}
	if toast.toast.Title != "Not every reader got the email" {
		t.Errorf("the run's toast is titled %q", toast.toast.Title)
	}
}

type archive struct{}

func (archive) Capabilities() SourceCapabilities { return SourceCapabilities{} }

func (archive) Records(context.Context, SourceQuery, *storyUser) (SourcePage[story], error) {
	return SourcePage[story]{}, nil
}

func (archive) Find(_ context.Context, key string, _ *storyUser) (*story, error) {
	id, err := strconv.ParseInt(key, 10, 64)
	if err != nil {
		return nil, err
	}

	return &story{ID: id}, nil
}

func TestAnInRequestBulkRunStopsBetweenRecordsAfterTwentySeconds(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } })
	if problems := panel.engine.languages.boot(); len(problems) > 0 {
		t.Fatal(problems)
	}
	resource := stories(t, func(map[string]*bind.Input) {})
	resource.resolved.keyColumn, resource.records = "id", storeOf(archive{}, nil)
	pages := &resourcePages{panel: panel.engine, resource: resource}
	request := submit(http.MethodPost, "{}").WithContext(auth.WithUser(client.Context(), &storyUser{ID: 1}))
	keys := []string{"7", "8", "9", "10"}
	calls := 0
	action := &bind.Action{
		Schema: schema.Action{Name: "publish"},
		Kind:   bind.ActionBulk,
		Handle: func(context.Context, any, any) (*bind.Result, error) {
			calls++
			time.Sleep(10*time.Second + time.Millisecond)
			return nil, nil
		},
	}

	synctest.Test(t, func(t *testing.T) {
		run := actionRun{action: action, batch: "publish"}
		answer, err := pages.run(request, run.onKeys(keys))
		if err != nil || calls != 2 || len(answer.outcomes) != len(keys) {
			t.Fatalf("%d calls, outcomes %v: %v", calls, answer.outcomes, err)
		}
		wantOutcomes := []schema.Outcome{
			schema.OutcomeSucceeded, schema.OutcomeSucceeded,
			schema.OutcomeNotAttempted, schema.OutcomeNotAttempted,
		}
		for i, want := range wantOutcomes {
			if got := answer.outcomes[i]; got.Key != keys[i] || got.Outcome != want {
				t.Errorf("story %s: got %+v, want %s", keys[i], got, want)
			}
		}
		toast := panel.engine.bulkSummary(request, "Publish", false, answer.outcomes, "", "").toast
		if toast.Status != schema.StatusWarning || toast.Title != "Publish: done for 2, skipped 2" || toast.Body == nil || *toast.Body != "2 not attempted: out of time." {
			t.Errorf("the summary is %+v", toast)
		}
	})
}

// The outcome is stored and read later, so it holds what production tells of the error with APP_DEBUG on too.
func TestAQueuedRunKeepsWhatProductionTellsOfItsError(t *testing.T) {
	for name, test := range map[string]struct {
		failure error
		want    string
	}{
		"a conflict under its developer's context": {fmt.Errorf("reserving stock for story 7: %w", web.Errorf(http.StatusConflict, "Sold out")), "Sold out"},
		"a record that a query didn't find":        {fmt.Errorf("reserving stock for story 7: %w", &db.NotFoundError{Table: "stock_levels"}), "Not Found"},
	} {
		for _, debug := range []string{"false", "true"} {
			client := laraveltest.New(t, laravel.Options{}, laraveltest.Env(map[string]string{"APP_DEBUG": debug}))
			panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } })
			if problems := panel.engine.languages.boot(); len(problems) > 0 {
				t.Fatal(problems)
			}
			resource := stories(t, func(map[string]*bind.Input) {})
			resource.resolved.keyColumn, resource.records = "id", storeOf(archive{}, nil)
			resource.resolved.actions.bound[placeRecord] = []bind.ActionItem{{Action: &bind.Action{
				Schema:    schema.Action{Name: "reserve"},
				Kind:      bind.ActionRecord,
				Authorize: func(context.Context, any) error { return nil },
				Handle:    func(context.Context, any, any) (*bind.Result, error) { return nil, test.failure },
			}}}
			pages := &resourcePages{panel: panel.engine, resource: resource}
			run := &queuedRun{Action: "reserve", Kind: queuedRecord, Keys: []string{"7"}, Input: jsontext.Value("{}"), Chunk: 1}

			outcomes, err := pages.runQueued(submit(http.MethodPost, "{}").WithContext(auth.WithUser(client.Context(), &storyUser{ID: 1})), run, nil)
			if err != nil {
				t.Fatalf("%s, with APP_DEBUG=%s: the run fails with %v", name, debug, err)
			}
			outcome := outcomes.Records[0]
			if outcome.Outcome != schema.OutcomeFailed || outcome.Reason == nil || *outcome.Reason != test.want {
				t.Errorf("%s, with APP_DEBUG=%s: the run keeps %+v, not %q", name, debug, outcome, test.want)
			}
			if outcomes.Toast == nil || outcomes.Toast.Title != test.want {
				t.Errorf("%s, with APP_DEBUG=%s: the run's notification is %+v, not %q", name, debug, outcomes.Toast, test.want)
			}
		}
	}
}

func TestABulkRunOutOfTimeBeforeItsFirstRecordAttemptedNone(t *testing.T) {
	translator, err := messages.New()
	if err != nil {
		t.Fatal(err)
	}
	p := &panel{}
	p.languages.translator = translator
	ctx := laraveltest.New(t, laravel.Options{}).Context()
	failed, left := schema.OutcomeFailed, schema.OutcomeNotAttempted
	for _, c := range []struct {
		name     string
		kind     queuedKind
		kept     queuedOutcomes
		together bool
		want     []schema.Outcome
	}{
		{"a run that began no record", queuedBulk, queuedOutcomes{}, false, []schema.Outcome{left, left}},
		{"a run on its second record", queuedBulk, queuedOutcomes{Records: []schema.RecordOutcome{{Key: "1", Outcome: schema.OutcomeSucceeded}}, Running: "2"}, false, []schema.Outcome{schema.OutcomeSucceeded, failed}},
		{"an atomic run", queuedBulk, queuedOutcomes{}, true, []schema.Outcome{failed, failed}},
	} {
		run := &queuedRun{Kind: c.kind, Keys: []string{"1", "2"}}
		var got []schema.Outcome
		for _, record := range run.outOfTime(ctx, p, c.kept, c.together).Records {
			got = append(got, record.Outcome)
		}
		if !slices.Equal(got, c.want) {
			t.Errorf("%s reports %v, not %v", c.name, got, c.want)
		}
	}
}

type vaultInput struct {
	Password string `json:"password"`
	Note     string `json:"note"`
}

func TestAQueuedRunKeepsNoCurrentPassword(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{
		Jobs:     []any{queuedRunChunk[storyUser]{}, queuedRunFinished[storyUser]{}},
		Services: func(*config.Env, *laravel.App) any { return &registry.Panels{} },
	})
	queued := queuetest.New(client)
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } })
	if problems := panel.engine.languages.boot(); len(problems) > 0 {
		t.Fatal(problems)
	}
	probe, in := bind.NewProbe[vaultInput]()
	bound, err := form.New(form.NewTextInput(&in.Password).Password().CurrentPassword().Required(), form.NewTextInput(&in.Note)).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	seal := &bind.Action{Schema: schema.Action{Name: "seal"}, Inputs: bound.Inputs, NewInput: func() any { return new(vaultInput) }}
	ctx := auth.WithUser(client.Context(), &storyUser{ID: 1})
	sent := map[string]jsontext.Value{"password": jsontext.Value(`"secret"`), "note": jsontext.Value(`"Soon"`)}

	pages := &resourcePages{panel: panel.engine}
	if _, _, err := pages.enqueue(submit(http.MethodPost, "{}").WithContext(ctx), actionRun{action: seal, values: sent}, queuedPage, nil, "vault"); err != nil {
		t.Fatal(err)
	}
	jobs := queued.BatchedJobs[queuedRunChunk[storyUser]]()
	if len(jobs) != 1 || string(jobs[0].Run.Input) != `{"note":"Soon"}` {
		t.Fatalf("the run's jobs are %+v", jobs)
	}

	kept, err := validate.Members(jobs[0].Run.Input)
	if err != nil {
		t.Fatal(err)
	}
	input, err := modalInput(ctx, actionRun{action: seal, values: kept, confirmed: true})
	if err != nil || input != (vaultInput{Note: "Soon"}) {
		t.Errorf("the job runs with %+v: %v", input, err)
	}
}

func TestARunCanceledWhileTheStoreTakesItsLockGoesOnTheQueue(t *testing.T) {
	store := turntest.New()
	client := laraveltest.New(t, laravel.Options{
		Cache:    store,
		Jobs:     []any{queuedRunChunk[storyUser]{}, queuedRunFinished[storyUser]{}},
		Services: func(*config.Env, *laravel.App) any { return &registry.Panels{} },
	})
	queued := queuetest.New(client)
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } })
	if problems := panel.engine.languages.boot(); len(problems) > 0 {
		t.Fatal(problems)
	}
	pages := &resourcePages{panel: panel.engine}
	ctx, cancel := context.WithCancel(auth.WithUser(client.Context(), &storyUser{ID: 1}))
	store.Cancel = cancel
	run := actionRun{action: &bind.Action{Schema: schema.Action{Name: "rebuild"}, WithoutOverlapping: true}}
	_, batch, err := pages.enqueue(submit(http.MethodPost, "{}").WithContext(ctx), run, queuedPage, nil, "maintenance")
	if err != nil || batch == "" {
		t.Errorf("the run answered the batch %q, %v", batch, err)
	}
	queued.AssertBatchCount(1)
}

func TestARunNamesAWorkerOfItsQueueUntilItsFirstJobBegins(t *testing.T) {
	now := time.Date(2026, 7, 1, 9, 0, 0, 0, time.UTC)
	waiting := followedRun{ID: "01JA", Kind: followedAction, QueuedAt: now}
	if !waiting.isWaiting() || waiting.workerCommand() != "laravel queue:work" {
		t.Errorf("a run on the default queue waits: %v, for %q", waiting.isWaiting(), waiting.workerCommand())
	}
	waiting.Queue = "mail"
	if got := waiting.workerCommand(); got != "laravel queue:work --queue=mail" {
		t.Errorf("a run on the mail queue waits for %q", got)
	}
	begun, ended := waiting, waiting
	begun.StartedAt, ended.Notification = now, &schema.Notification{}
	if begun.isWaiting() || ended.isWaiting() {
		t.Error("a run waits after its first job began, or after it ended")
	}
}
