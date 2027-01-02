package audience

import (
	"context"
	"crypto/sha256"
	"fmt"
	"net/http"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	"github.com/xuri/excelize/v2"
	"go.laravel.com/broadcasttest"
	"go.laravel.com/cache"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	"go.laravel.com/web"
	"go.laravel.com/workflow"
	"go.laravel.com/workflowtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func TestAMeetupsSignUpSheetUpdatesTheReadersOnTheListAndAddsTheRest(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	known, err := model.Query[models.Subscriber]().WhereEq("publication_id", forge.ID).WhereNotNull("last_name").OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	fake, workflows, emails := queuetest.New(client), workflowtest.New(client), mailtest.New(client)

	// The organizer's sheet names the address "E-mail", which the import
	// guesses, and leaves a known reader's last name blank, which keeps the
	// one on the list.
	sheet := "E-mail,First name,Last name,Interests,Locale\r\n" +
		strings.ToUpper(known.Email) + ",Renamed,,\"weekly, events\",en\r\n" +
		"mai.tran@example.com,Mai,Tran,releases,vi\r\n"
	owner := tests.As(t, client, models.RoleAdmin)
	halogentest.Import(owner.From("/admin/forge/subscribers"), "/admin/forge/subscribers", "meetup.csv", []byte(sheet), nil).
		AssertRedirect("/admin/forge/subscribers").
		AssertProp("queuedRuns.0.label", "Import Subscribers").
		AssertProp("queuedRuns.0.records", 2)
	run := halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
	batch := halogentest.AssertImportQueued(t, fake, "subscribers", 1)
	for _, job := range batch.Jobs {
		client.Attempt(job.(queue.Job)).AssertSucceeded()
	}
	halogentest.RunBatchFinally(t, ctx, batch, false)
	run.Advance().AssertCompleted()

	updated, err := model.Query[models.Subscriber]().Find(ctx, known.ID)
	if err != nil {
		t.Fatal(err)
	}
	if updated.FirstName != "Renamed" || updated.LastName == nil || *updated.LastName != *known.LastName ||
		!reflect.DeepEqual(updated.Interests.V, []string{"weekly", "events"}) || updated.Locale != "en" || updated.Source != known.Source {
		t.Errorf("the known reader is now %+v", updated)
	}
	mai, err := model.Query[models.Subscriber]().WhereEq("email", "mai.tran@example.com").First(ctx)
	if err != nil {
		t.Fatalf("the new reader isn't on the list: %v", err)
	}
	// Only the create form asks whether to send the confirmation email.
	emails.AssertQueuedTimes[admin.ConfirmSubscription](0)
	if mai.PublicationID != forge.ID || mai.Source != "import" || mai.Status != models.SubscriberStatusPending || mai.Locale != "vi" {
		t.Errorf("the new reader is %+v", mai)
	}
	for path, err := range client.Disk("local").AllFiles(ctx, "halogen-files") {
		if err != nil {
			t.Fatal(err)
		}
		t.Errorf("the import left %s behind", path)
	}
}

// The organizer asks the new readers of a meetup's sheet to confirm, as the
// website does. One on the list already gets no email, and neither does
// anyone unless the organizer asks for it.
func TestTheNewReadersOfASheetAreAskedToConfirmWhenTheOrganizerWantsIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	emails := mailtest.New(client)
	moderator := tests.As(t, client, models.RoleModerator)
	list := "/admin/forge/subscribers"
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	known, err := model.Query[models.Subscriber]().WhereEq("publication_id", forge.ID).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	halogentest.Import(moderator.From(list), list, "meetup.csv", []byte("Email,First name\r\nbob.vo@example.com,Bob\r\n"), nil).
		AssertRedirect(list)
	emails.AssertQueuedTimes[admin.ConfirmSubscription](0)
	// A column that the sheet leaves out takes its field's default.
	if bob, err := model.Query[models.Subscriber]().WhereEq("email", "bob.vo@example.com").First(ctx); err != nil || bob.Locale != "en" || len(bob.Interests.V) != 0 {
		t.Errorf("Bob is on the list as %+v: %v", bob, err)
	}

	sheet := "Email,First name\r\n" + known.Email + "," + known.FirstName + "\r\nchi.ngo@example.com,Chi\r\n"
	halogentest.ImportWith(t, moderator.From(list), list, "meetup.csv", []byte(sheet), nil, admin.SubscriberImportOptions{SendConfirmation: true}).
		AssertRedirect(list)
	if sent := emails.Queued[admin.ConfirmSubscription](); len(sent) != 1 || !sent[0].HasTo("chi.ngo@example.com") {
		t.Errorf("the import asks %+v to confirm, not Chi alone", sent)
	}
}

func TestAnImportRefusesAFileItCantTakeAndAMappingWithoutItsRequiredColumns(t *testing.T) {
	client := tests.New(t)
	// The dialog reads the refusals as JSON.
	admin := tests.As(t, client, models.RoleAdmin).WithHeader("Accept", "application/json")
	fake := queuetest.New(client)
	list := "/admin/forge/subscribers"

	halogentest.Import(admin, list, "empty.csv", []byte("Email,First name\r\n"), nil).
		AssertUnprocessable().
		AssertJSONPath("errors.file.0", "The file is empty. Choose another one.")
	wide := strings.Repeat("a,", 200) + "a\r\n" + strings.Repeat("b,", 200) + "b\r\n"
	halogentest.Import(admin, list, "wide.csv", []byte(wide), nil).
		AssertUnprocessable().
		AssertJSONPath("errors.file.0", "The file has over 200 columns. Remove some.")
	halogentest.Import(admin, list, "names.csv", []byte("Email,Name\r\nann@example.com,Ann\r\n"), nil).
		AssertUnprocessable().
		AssertInvalidMessage("mapping.first_name", "Choose the file's column for First name")
	fake.AssertNothingBatched()

	// The example sheet holds a reader in each column.
	example := halogentest.ReadCSV(t, []byte(admin.Get(list+"/imports/example").AssertOK().Body))
	if want := [][]string{{"Email", "First name", "Last name", "Editions", "Language"}, {"ann@example.com", "Ann", "Lee", "weekly, events", "en"}}; !reflect.DeepEqual(example, want) {
		t.Errorf("the example sheet holds %q, want %q", example, want)
	}

	// A writer neither imports nor reads the example.
	author := tests.As(t, client, models.RoleAuthor)
	halogentest.Import(author, list, "names.csv", []byte("Email,First name\r\nann@example.com,Ann\r\n"), nil).AssertForbidden()
	author.Get(list + "/imports/example").AssertForbidden()
}

func TestAMeetupsWorkbookAddsTheReadersOfItsFirstSheet(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	before, err := model.Query[models.Subscriber]().Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	fake, workflows := queuetest.New(client), workflowtest.New(client)

	// The organizer's workbook keeps the sign-ups on its first sheet and
	// the venue's notes on another, which is no list.
	workbook := excelize.NewFile()
	t.Cleanup(func() {
		if err := workbook.Close(); err != nil {
			t.Error(err)
		}
	})
	if err := workbook.SetSheetName("Sheet1", "Sign-ups"); err != nil {
		t.Fatal(err)
	}
	if _, err := workbook.NewSheet("Notes"); err != nil {
		t.Fatal(err)
	}
	for cell, value := range map[string]string{
		"Sign-ups!A1": "Email address", "Sign-ups!B1": "First name", "Sign-ups!C1": "Editions",
		"Sign-ups!A2": "Mai@Example.com", "Sign-ups!B2": "Mai", "Sign-ups!C2": "events",
		"Notes!A1": "Doors at 18:30",
	} {
		sheet, at, _ := strings.Cut(cell, "!")
		if err := workbook.SetCellValue(sheet, at, value); err != nil {
			t.Fatal(err)
		}
	}
	file, err := workbook.WriteToBuffer()
	if err != nil {
		t.Fatal(err)
	}

	moderator := tests.As(t, client, models.RoleModerator)
	halogentest.Import(moderator.From("/admin/forge/subscribers"), "/admin/forge/subscribers", "meetup.xlsx", file.Bytes(), nil).
		AssertRedirect("/admin/forge/subscribers")
	run := halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
	batch := halogentest.AssertImportQueued(t, fake, "subscribers", 1)
	for _, job := range batch.Jobs {
		client.Attempt(job.(queue.Job)).AssertSucceeded()
	}
	halogentest.RunBatchFinally(t, ctx, batch, false)
	run.Advance().AssertCompleted()

	mai, err := model.Query[models.Subscriber]().WhereEq("email", "mai@example.com").First(ctx)
	if err != nil {
		t.Fatalf("Mai isn't on the list: %v", err)
	}
	if mai.FirstName != "Mai" || !reflect.DeepEqual(mai.Interests.V, []string{"events"}) {
		t.Errorf("Mai is %+v", mai)
	}
	if after, err := model.Query[models.Subscriber]().Count(ctx); err != nil || after != before+1 {
		t.Errorf("the list holds %d readers, %v, want %d: the other sheet is no list", after, err, before+1)
	}
}

func TestARowOfASheetAddsAReaderOrComesBackWithWhy(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	staff := func(role models.Role) *models.User {
		member, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(ctx)
		if err != nil {
			t.Fatal(err)
		}
		return &member
	}
	moderator, author := staff(models.RoleModerator), staff(models.RoleAuthor)
	importRow := func(user *models.User, email string) (halogentest.ImportOutcome, error) {
		return halogentest.ImportRow(t, ctx, "admin", "forge", "subscribers", user, [][2]string{{"Email", email}, {"First name", "Carl"}}, nil)
	}

	if outcome, err := importRow(moderator, "Carl@Example.com"); err != nil || outcome != halogentest.ImportOutcomeImported() {
		t.Fatalf("Carl's row is %v, %v", outcome, err)
	}
	carl, err := model.Query[models.Subscriber]().WhereEq("email", "carl@example.com").First(ctx)
	if err != nil {
		t.Fatalf("Carl isn't on the list: %v", err)
	}
	if carl.Source != "import" || carl.Status != models.SubscriberStatusPending {
		t.Errorf("Carl is %+v", carl)
	}
	want := halogentest.ImportOutcomeFailed("Trường email phải là địa chỉ email hợp lệ.")
	if outcome, err := importRow(moderator, "not an address"); err != nil || outcome != want {
		t.Errorf("the row without an address is %v, %v, want %v", outcome, err, want)
	}

	// A writer never sees the readers, so imports none.
	if _, err := importRow(author, "dan@example.com"); web.StatusOf(err) != http.StatusForbidden {
		t.Errorf("a writer's row fails with %v, want a 403", err)
	}
	if count, err := model.Query[models.Subscriber]().WhereIn("email", []any{"carl@example.com", "dan@example.com", "not an address"}).Count(ctx); err != nil || count != 1 {
		t.Errorf("the rows added %d readers, %v, want Carl alone", count, err)
	}
}

func TestEachChunkOfASheetTellsTheOpenListsOfItsReadersInOneEvent(t *testing.T) {
	client := tests.New(t)
	fake, workflows, broadcasts := queuetest.New(client), workflowtest.New(client), broadcasttest.New(client)
	linh := tests.As(t, client, models.RoleAdmin)

	sheet := strings.Builder{}
	sheet.WriteString("Email,First name\r\n")
	for i := range 250 {
		fmt.Fprintf(&sheet, "reader%d@sign-ups.example,Reader\r\n", i)
	}
	halogentest.Import(linh.From("/admin/forge/subscribers"), "/admin/forge/subscribers", "meetup.csv", []byte(sheet.String()), nil).
		AssertRedirect("/admin/forge/subscribers")
	halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
	for _, job := range halogentest.AssertImportQueued(t, fake, "subscribers", 3).Jobs {
		client.Attempt(job.(queue.Job)).AssertSucceeded()
	}

	if told := recordsTold(t, broadcasts); !slices.Equal(told, []int{100, 100, 50}) {
		t.Errorf("the chunks' events name %v readers, not 100, 100 and 50", told)
	}
}

func TestARetriedChunkSkipsTheReadersAlreadyWritten(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	fake, workflows, notifications := queuetest.New(client), workflowtest.New(client), notificationtest.New(client)
	member := tests.Staff(t, ctx, models.RoleAdmin)
	browser := tests.AsUser(client, member)
	sheet := "Email,First name\r\nmai.tran@example.com,Mai\r\nbao.ngo@example.com,Bao\r\n"
	halogentest.Import(browser.From(subscribersList), subscribersList, "meetup.csv", []byte(sheet), nil).AssertRedirect(subscribersList)
	run := halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
	batch := halogentest.AssertImportQueued(t, fake, "subscribers", 1)

	// The first worker committed line zero and its receipt. A replay must
	// leave the reader's later edit alone even though this import upserts.
	row := [][2]string{{"Email", "mai.tran@example.com"}, {"First name", "Edited"}}
	if outcome, err := halogentest.ImportRow(t, ctx, "admin", "forge", "subscribers", member, row, nil); err != nil || outcome != halogentest.ImportOutcomeImported() {
		t.Fatalf("the first reader: %v, %v", outcome, err)
	}
	id := workflows.Starts()[0].Attributes["import"]
	if err := db.Table("imported_rows").Insert(ctx, db.Values{"import_id": id, "line": 0}); err != nil {
		t.Fatal(err)
	}

	client.Attempt(batch.Jobs[0].(queue.Job)).AssertSucceeded()
	client.AssertDatabaseHas("imported_rows", db.Values{"import_id": id, "line": 1})
	halogentest.RunBatchFinally(t, ctx, batch, false)
	run.Advance().AssertCompleted()
	client.AssertDatabaseMissing("imported_rows", db.Values{"import_id": id})
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, member, func(n schema.Notification) bool {
		return n.Title == "Import finished" && n.Body != nil && *n.Body == "2 rows imported."
	})

	names, err := model.Query[models.Subscriber]().WhereEq("publication_id", tests.Forge(t, ctx).ID).
		WhereIn("email", []string{"mai.tran@example.com", "bao.ngo@example.com"}).OrderBy("email").Pluck[string](ctx, "first_name")
	if err != nil || !slices.Equal(names, []string{"Bao", "Edited"}) {
		t.Errorf("the replay left readers %v: %v", names, err)
	}
}

// A worker that stops before it writes a chunk of a meetup's sheet leaves
// its batch to finish without it: the import's run writes the chunk itself
// once the batch is done, and tells the admin how it went.
func TestAnImportWritesTheChunkThatItsWorkerLeft(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	fake, workflows, notifications := queuetest.New(client), workflowtest.New(client), notificationtest.New(client)
	linh := tests.As(t, client, models.RoleAdmin)

	sheet := "Email,First name\r\nmai.tran@example.com,Mai\r\nbao.ngo@example.com,Bao\r\n"
	halogentest.Import(linh.From("/admin/forge/subscribers"), "/admin/forge/subscribers", "meetup.csv", []byte(sheet), nil).
		AssertRedirect("/admin/forge/subscribers")
	run := halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
	batch := halogentest.AssertImportQueued(t, fake, "subscribers", 1)
	// The batch's one job never ran, as on a worker that stopped, and the
	// queue failed it, which finishes the batch.
	halogentest.RunBatchFinally(t, ctx, batch, false)
	run.Advance().AssertCompleted()

	if count, err := model.Query[models.Subscriber]().WhereIn("email", []any{"mai.tran@example.com", "bao.ngo@example.com"}).Count(ctx); err != nil || count != 2 {
		t.Errorf("the import added %d of its 2 readers, %v", count, err)
	}
	admin, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, &admin, func(n schema.Notification) bool {
		return n.Title == "Import finished" && n.Body != nil && *n.Body == "2 rows imported."
	})
}

// A batch whose callback failed, as on a database that was down when the
// batch finished, never resumes the import's run: the run reads the batch
// itself once it has waited long enough, writes what the batch left, and
// tells the admin how it went.
func TestAnImportGoesOnOnceItsBatchFinishedWithoutAWord(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	fake, workflows, notifications := queuetest.New(client), workflowtest.New(client), notificationtest.New(client)
	linh := tests.As(t, client, models.RoleAdmin)

	sheet := "Email,First name\r\nmai.tran@example.com,Mai\r\n"
	halogentest.Import(linh.From("/admin/forge/subscribers"), "/admin/forge/subscribers", "meetup.csv", []byte(sheet), nil).
		AssertRedirect("/admin/forge/subscribers")
	run := halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
	halogentest.AssertImportQueued(t, fake, "subscribers", 1)
	run.Advance().AssertStepNotRan("complete batch 0")

	// The fake queue keeps no batch, as after queue:prune-batches, which
	// the run takes for one that finished.
	client.Travel(11 * time.Minute)
	run.Advance().AssertStepRan("check batch 0 #1").AssertCompleted()

	if count, err := model.Query[models.Subscriber]().WhereEq("email", "mai.tran@example.com").Count(ctx); err != nil || count != 1 {
		t.Errorf("the import added %d of its 1 reader, %v", count, err)
	}
	admin, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, &admin, func(n schema.Notification) bool {
		return n.Title == "Import finished" && n.Body != nil && *n.Body == "1 row imported."
	})
}

// A moderator moves to the newsroom while their sheet imports, so the run
// stops, and the batch's callback comes after that. Back on the audience
// team, they try it again from the notification, twice, and their runs show
// it once, without the notification. It stops again when they move again,
// which their runs offer to try again too, and then goes on from the files
// that it kept, once.
func TestAnImportThatStoppedGoesOnFromItsNotification(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	fake, workflows, notifications := queuetest.New(client), workflowtest.New(client), notificationtest.New(client)
	member := tests.Hire(t, ctx, models.RoleModerator, "lan.pham@example.com")
	moderator := tests.AsUser(client.NewBrowser(), member)
	list := "/admin/forge/subscribers"
	sheet := "Email,First name\r\nmai.tran@example.com,Mai\r\n"
	halogentest.Import(moderator.From(list), list, "meetup.csv", []byte(sheet), nil).AssertRedirect(list)
	run := halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
	batch := halogentest.AssertImportQueued(t, fake, "subscribers", 1)

	moveTo := func(role models.Role) {
		member.Role = role
		if err := model.Save(ctx, member); err != nil {
			t.Fatal(err)
		}
	}
	moveTo(models.RoleAuthor)
	client.Attempt(batch.Jobs[0].(queue.Job)).AssertFailed()
	client.Travel(11 * time.Minute)
	run.Advance().AssertStepRan("check batch 0 #1").AssertFailed()
	halogentest.RunBatchFinally(t, ctx, batch, false)
	var retry string
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, member, func(n schema.Notification) bool {
		if n.Title != "Import stopped" || len(n.Actions) != 1 || n.Actions[0].RunURL == nil {
			return false
		}
		retry = *n.Actions[0].RunURL
		return n.Actions[0].Label == "Try again" && n.Actions[0].Close != nil && *n.Actions[0].Close
	})
	at := strings.Index(retry, list+"/imports/retry/")
	if at < 0 {
		t.Fatalf("the notification tries again at %q", retry)
	}
	retry = retry[at:]

	// An author imports no readers, and a colleague finds no import of
	// theirs there.
	moderator.PostJSON(retry, map[string]any{}).AssertForbidden()
	tests.As(t, client, models.RoleModerator).PostJSON(retry, map[string]any{}).AssertNotFound()

	// Back on the audience team, the moderator tries again, twice, and their
	// runs show the import once.
	tryAgain := func() {
		moderator.From(list).PostJSON(retry, map[string]any{}).AssertRedirect(list)
	}
	moveTo(models.RoleModerator)
	tryAgain()
	tryAgain()
	runs := moderator.Get(list).Prop[[]schema.QueuedRun]("queuedRuns")
	if len(runs) != 1 || runs[0].Notification != nil || runs[0].IsCancelled {
		t.Errorf("the moderator follows %v, not the one import that goes on", runs)
	}

	// It stops once more, and their runs try it again as the notification does.
	moveTo(models.RoleAuthor)
	run.Advance().AssertFailed()
	moveTo(models.RoleModerator)
	stopped := moderator.Get(list).
		AssertProp("queuedRuns.0.id", runs[0].ID).
		AssertProp("queuedRuns.0.isCancelled", false).
		AssertProp("queuedRuns.0.notification.title", "Import stopped").
		AssertProp("queuedRuns.0.notification.status", "danger")
	if again := stopped.Prop[string]("queuedRuns.0.notification.actions.0.runUrl"); !strings.HasSuffix(again, retry) {
		t.Errorf("the moderator's runs try the import again at %q, not %q", again, retry)
	}
	tryAgain()
	run.Advance().AssertStepRan("complete batch 0").AssertCompleted()
	if count, err := model.Query[models.Subscriber]().WhereEq("email", "mai.tran@example.com").Count(ctx); err != nil || count != 1 {
		t.Errorf("the import added %d of its 1 reader, %v", count, err)
	}
	finished := 0
	for _, sent := range notifications.Sent[*halogen.Notification]() {
		if message, ok := sent.Message[databasenotifications.Message](); ok && schema.Notification(message).Title == "Import finished" {
			finished++
		}
	}
	if finished != 1 {
		t.Errorf("the import told its end %d times", finished)
	}

	if ends, want := importEnds(t, ctx), []string{"import_failed 0 0", "import_failed 0 0", "import_finished 1 0"}; !slices.Equal(ends, want) {
		t.Errorf("the activity log tells of the ends %q, not %q", ends, want)
	}

	// Once the import is done, its notification has nothing left to try.
	moderator.From(list).PostJSON(retry, map[string]any{}).AssertRedirect(list).AssertFlash("toasts.0.title", "This import can't be resumed")
}

// An admin who imports a sheet into the list while their last import there
// still runs is asked to wait for it, which the pages show them with its
// progress; a colleague's import runs beside it, and once the admin cancels
// theirs, which their runs alone tell them of, the sheet imports.
func TestASecondImportWaitsForTheFirst(t *testing.T) {
	client := tests.New(t)
	queuetest.New(client)
	notifications := notificationtest.New(client)
	linh := tests.As(t, client, models.RoleAdmin)
	list := "/admin/forge/subscribers"
	sheet := []byte("Email,First name\r\nmai.tran@example.com,Mai\r\n")

	halogentest.Import(linh.From(list), list, "meetup.csv", sheet, nil).AssertRedirect(list)
	page := linh.Get(list).
		AssertProp("queuedRuns.0.label", "Import Subscribers").
		AssertProp("queuedRuns.0.records", 1).
		AssertProp("queuedRuns.0.progress", 0).
		AssertPropMissing("queuedRuns.0.notification")
	halogentest.Import(linh.WithHeader("Accept", "application/json"), list, "meetup.csv", sheet, nil).
		AssertUnprocessable().
		AssertJSONPath("errors.file.0", "Your last import is still running. Wait for it to finish.")
	halogentest.Import(tests.As(t, client, models.RoleModerator).From(list), list, "meetup.csv", sheet, nil).
		AssertRedirect(list)

	linh.WithoutRedirects().From(list).Delete("/admin/forge/queued-runs/" + page.Prop[string]("queuedRuns.0.id")).AssertRedirect(list)
	linh.Get(list).
		AssertProp("queuedRuns.0.notification.title", "Import cancelled").
		AssertProp("queuedRuns.0.notification.body", "Rows already imported stay.").
		AssertProp("queuedRuns.0.notification.status", "warning").
		AssertPropMissing("queuedRuns.0.cancelUrl")
	notifications.AssertNothingSent()
	if ends := importEnds(t, client.Context()); !slices.Equal(ends, []string{"import_cancelled 0 0"}) {
		t.Errorf("the activity log tells of the ends %q, not of the cancelled import", ends)
	}
	halogentest.Import(linh.From(list), list, "meetup.csv", sheet, nil).AssertRedirect(list)
}

// importEnds are the activity log's entries of how the imports ended, each
// with the rows that it wrote and refused.
func importEnds(t *testing.T, ctx context.Context) []string {
	t.Helper()
	entries, err := admin.Activity.List(ctx, halogen.ActivityQuery{
		Panel: "/admin", Resources: []string{"subscribers"}, Events: []string{"import_finished", "import_failed", "import_cancelled"}, Limit: 10,
	})
	if err != nil {
		t.Fatal(err)
	}
	slices.Reverse(entries)
	ends := make([]string, len(entries))
	for i, entry := range entries {
		ends[i] = entry.Event
		for _, change := range entry.Changes {
			ends[i] += " " + string(change.New)
		}
	}

	return ends
}

func TestTheActivityLogTellsHowAnImportEnded(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	linh := tests.As(t, client, models.RoleAdmin)
	list := "/admin/forge/subscribers"
	halogentest.Import(linh.From(list), list, "meetup.csv", []byte("Email,First name\r\nmai.tran@example.com,Mai\r\nnot an address,Bao\r\n"), nil).
		AssertRedirect(list)

	// The admin cancels the next one while a worker has its chunk, which tells of the end once it has stopped.
	fake := queuetest.New(client)
	halogentest.Import(linh.From(list), list, "meetup.csv", []byte("Email,First name\r\nan.ho@example.com,An\r\n"), nil).AssertRedirect(list)
	runs, err := workflow.Runs(ctx, workflow.Filter{Limit: 1})
	if err != nil || len(runs) != 1 {
		t.Fatalf("the import started %v: %v", runs, err)
	}
	// A plugin that lists the application's runs tells an import's from the others.
	if !imports.IsRun(runs[0].Attributes) {
		t.Errorf("the import's run has the labels %v", runs[0].Attributes)
	}
	if err := workflow.From(ctx).Advance(ctx, runs[0].ID, nil); err != nil {
		t.Fatal(err)
	}
	batch := halogentest.AssertImportQueued(t, fake, "subscribers", 1)
	linh.WithoutRedirects().From(list).Delete("/admin/forge/queued-runs/" + linh.Get(list).Prop[string]("queuedRuns.1.id")).AssertRedirect(list)
	linh.Get(list).
		AssertProp("queuedRuns.0.notification.actions.0.label", "Download failed rows").
		AssertProp("queuedRuns.1.isCancelled", true).
		AssertPropMissing("queuedRuns.1.notification")
	if ends, want := importEnds(t, ctx), []string{"import_finished 1 1"}; !slices.Equal(ends, want) {
		t.Errorf("before the chunk stopped, the activity log tells of the ends %q, not %q", ends, want)
	}
	client.Attempt(batch.Jobs[0].(queue.Job)).AssertSucceeded()
	halogentest.RunBatchFinally(t, ctx, batch, false)

	linh.Get(list).AssertProp("queuedRuns.1.notification.title", "Import cancelled")
	if ends, want := importEnds(t, ctx), []string{"import_finished 1 1", "import_cancelled 0 0"}; !slices.Equal(ends, want) {
		t.Errorf("the activity log tells of the ends %q, not %q", ends, want)
	}
}

// stoppedImport imports a sheet of one reader as member, whom it moves to
// the newsroom, where nobody sees the readers, until the import's run has
// stopped. It returns the run and the path that tries it again.
func stoppedImport(t *testing.T, client *laraveltest.Client, member *models.User) (workflow.RunID, string) {
	t.Helper()
	ctx := client.Context()
	browser, list := tests.AsUser(client.NewBrowser(), member), "/admin/forge/subscribers"
	halogentest.Import(browser.From(list), list, "meetup.csv", []byte("Email,First name\r\nmai.tran@example.com,Mai\r\n"), nil).AssertRedirect(list)
	id := browser.Get(list).Prop[string]("queuedRuns.0.id")
	runs, err := workflow.Runs(ctx, workflow.Filter{Limit: 1})
	if err != nil || len(runs) != 1 {
		t.Fatalf("the import started %v: %v", runs, err)
	}
	advance := func() {
		if err := workflow.From(ctx).Advance(ctx, runs[0].ID, nil); err != nil {
			t.Fatal(err)
		}
	}
	moveTo := func(role models.Role) {
		member.Role = role
		if err := model.Save(ctx, member); err != nil {
			t.Fatal(err)
		}
	}

	advance()
	// The run reads its batch itself once the batch's callback is late.
	client.Travel(11 * time.Minute)
	moveTo(models.RoleAuthor)
	advance()
	moveTo(models.RoleModerator)
	if run, found, err := workflow.Find(ctx, runs[0].ID); err != nil || !found || run.Status != workflow.Failed {
		t.Fatalf("the import's run is %s: %v", run.Status, err)
	}

	return runs[0].ID, list + "/imports/retry/" + id
}

// A moderator's sheet stopped, and the one that they imported since still
// runs. The first goes on once the second is done with, and no other sheet
// starts beside it then.
func TestASheetThatStoppedWaitsForTheOneImportedSince(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	queuetest.New(client)
	notificationtest.New(client)
	member := tests.Hire(t, ctx, models.RoleModerator, "lan.pham@example.com")
	run, retry := stoppedImport(t, client, member)
	moderator, list := tests.AsUser(client.NewBrowser(), member), "/admin/forge/subscribers"
	sheet := []byte("Email,First name\r\nan.nguyen@example.com,An\r\n")
	running := "Your last import is still running. Wait for it to finish."

	halogentest.Import(moderator.From(list), list, "meetup.csv", sheet, nil).AssertRedirect(list)
	moderator.WithHeader("Accept", "application/json").PostJSON(retry, map[string]any{}).
		AssertUnprocessable().
		AssertJSONPath("errors.file.0", running)
	page := moderator.Get(list).AssertPropMissing("queuedRuns.1.notification")
	if again := page.Prop[string]("queuedRuns.0.notification.actions.0.runUrl"); !strings.HasSuffix(again, retry) {
		t.Errorf("the moderator's runs try the first sheet again at %q, not %q", again, retry)
	}

	moderator.WithoutRedirects().From(list).Delete("/admin/forge/queued-runs/" + page.Prop[string]("queuedRuns.1.id")).AssertRedirect(list)
	moderator.From(list).PostJSON(retry, map[string]any{}).AssertRedirect(list)
	moderator.Get(list).
		AssertPropMissing("queuedRuns.1.notification").
		AssertProp("queuedRuns.0.isCancelled", true)
	halogentest.Import(moderator.WithHeader("Accept", "application/json"), list, "meetup.csv", sheet, nil).
		AssertUnprocessable().
		AssertJSONPath("errors.file.0", running)
	if err := workflow.From(ctx).Advance(ctx, run, nil); err != nil {
		t.Fatal(err)
	}
	if info, _, err := workflow.Find(ctx, run); err != nil || info.Status != workflow.Completed {
		t.Errorf("the first sheet's run is %s: %v", info.Status, err)
	}
}

// The moderator's list, from which their stopped sheet is about to leave,
// loads in another tab just as they try the sheet again, and their runs go on
// showing it.
func TestAListThatLoadsAsASheetIsTriedAgainGoesOnFollowingIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	queuetest.New(client)
	notificationtest.New(client)
	member := tests.Hire(t, ctx, models.RoleModerator, "lan.pham@example.com")
	_, retry := stoppedImport(t, client, member)
	moderator, list := tests.AsUser(client.NewBrowser(), member), "/admin/forge/subscribers"

	client.Travel(time.Minute)
	// The lock that a change of the moderator's runs holds.
	key := sha256.Sum256(fmt.Appendf(nil, "admin\x00%d\x00\x00%d", tests.Forge(t, ctx).ID, member.ID))
	lock := cache.Lock(fmt.Sprintf("halogen.queued-runs:%x:lock", key), time.Minute)
	if acquired, err := lock.Acquire(ctx); err != nil || !acquired {
		t.Fatalf("the runs are locked: %v", err)
	}
	loaded := make(chan struct{})
	go func() {
		defer close(loaded)
		moderator.Get(list)
	}()
	select {
	case <-loaded:
		t.Fatal("the list loads without waiting for the change of the runs")
	case <-time.After(time.Second):
	}
	tried := make(chan struct{})
	go func() {
		defer close(tried)
		tests.AsUser(client.NewBrowser(), member).From(list).PostJSON(retry, map[string]any{}).AssertRedirect(list)
	}()
	if _, err := lock.Release(ctx); err != nil {
		t.Fatal(err)
	}
	<-loaded
	<-tried

	moderator.Get(list).AssertPropCount("queuedRuns", 1).AssertPropMissing("queuedRuns.0.notification")
}
