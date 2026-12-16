package audience

import (
	"fmt"
	"net/http"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	"github.com/xuri/excelize/v2"
	"go.laravel.com/broadcasttest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queuetest"
	"go.laravel.com/web"
	"go.laravel.com/workflowtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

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
	queue, workflows := queuetest.New(client), workflowtest.New(client)

	// The organizer's sheet names the address "E-mail", which the import
	// guesses, and leaves a known reader's last name blank, which keeps the
	// one on the list.
	sheet := "E-mail,First name,Last name,Interests,Locale\r\n" +
		strings.ToUpper(known.Email) + ",Renamed,,\"weekly, events\",en\r\n" +
		"mai.tran@example.com,Mai,Tran,releases,vi\r\n"
	admin := tests.As(t, client, models.RoleAdmin)
	halogentest.Import(admin.From("/admin/forge/subscribers"), "/admin/forge/subscribers", "meetup.csv", []byte(sheet), nil).
		AssertRedirect("/admin/forge/subscribers").
		AssertFlash("toasts.0.title", "Import started").
		AssertFlash("toasts.0.body", "2 rows are being imported. You'll get a notification once they're done.")
	run := halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
	batch := halogentest.AssertImportQueued(t, queue, "subscribers", 1)
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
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

func TestAnImportRefusesAFileItCantTakeAndAMappingWithoutItsRequiredColumns(t *testing.T) {
	client := tests.New(t)
	// The dialog reads the refusals as JSON.
	admin := tests.As(t, client, models.RoleAdmin).WithHeader("Accept", "application/json")
	fake := queuetest.New(client)
	list := "/admin/forge/subscribers"

	halogentest.Import(admin, list, "empty.csv", []byte("Email,First name\r\n"), nil).
		AssertUnprocessable().
		AssertJSONPath("errors.file.0", "The file has no rows to import.")
	wide := strings.Repeat("a,", 200) + "a\r\n" + strings.Repeat("b,", 200) + "b\r\n"
	halogentest.Import(admin, list, "wide.csv", []byte(wide), nil).
		AssertUnprocessable().
		AssertJSONPath("errors.file.0", "A row of the file has more than 200 columns.")
	halogentest.Import(admin, list, "names.csv", []byte("Email,Name\r\nann@example.com,Ann\r\n"), nil).
		AssertUnprocessable().
		AssertInvalidMessage("mapping.first_name", "Choose the file's column for First name.")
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
	queue, workflows := queuetest.New(client), workflowtest.New(client)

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
	batch := halogentest.AssertImportQueued(t, queue, "subscribers", 1)
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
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
	want := halogentest.ImportOutcomeFailed("The email field must be a valid email address.")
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
	queue, workflows, broadcasts := queuetest.New(client), workflowtest.New(client), broadcasttest.New(client)
	linh := tests.As(t, client, models.RoleAdmin)

	sheet := strings.Builder{}
	sheet.WriteString("Email,First name\r\n")
	for i := range 250 {
		fmt.Fprintf(&sheet, "reader%d@sign-ups.example,Reader\r\n", i)
	}
	halogentest.Import(linh.From("/admin/forge/subscribers"), "/admin/forge/subscribers", "meetup.csv", []byte(sheet.String()), nil).
		AssertRedirect("/admin/forge/subscribers")
	halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
	for _, job := range halogentest.AssertImportQueued(t, queue, "subscribers", 3).Jobs {
		client.Attempt(job).AssertSucceeded()
	}

	if told := recordsTold(t, broadcasts); !slices.Equal(told, []int{100, 100, 50}) {
		t.Errorf("the chunks' events name %v readers, not 100, 100 and 50", told)
	}
}

// A worker that stops before it writes a chunk of a meetup's sheet leaves
// its batch to finish without it: the import's run writes the chunk itself
// once the batch is done, and tells the admin how it went.
func TestAnImportWritesTheChunkThatItsWorkerLeft(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	queue, workflows, notifications := queuetest.New(client), workflowtest.New(client), notificationtest.New(client)
	linh := tests.As(t, client, models.RoleAdmin)

	sheet := "Email,First name\r\nmai.tran@example.com,Mai\r\nbao.ngo@example.com,Bao\r\n"
	halogentest.Import(linh.From("/admin/forge/subscribers"), "/admin/forge/subscribers", "meetup.csv", []byte(sheet), nil).
		AssertRedirect("/admin/forge/subscribers")
	run := halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
	batch := halogentest.AssertImportQueued(t, queue, "subscribers", 1)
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
	queue, workflows, notifications := queuetest.New(client), workflowtest.New(client), notificationtest.New(client)
	linh := tests.As(t, client, models.RoleAdmin)

	sheet := "Email,First name\r\nmai.tran@example.com,Mai\r\n"
	halogentest.Import(linh.From("/admin/forge/subscribers"), "/admin/forge/subscribers", "meetup.csv", []byte(sheet), nil).
		AssertRedirect("/admin/forge/subscribers")
	run := halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
	halogentest.AssertImportQueued(t, queue, "subscribers", 1)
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
// it once. It stops again when they move again, which their runs offer to try
// again too, and then goes on from the files that it kept, once.
func TestAnImportThatStoppedGoesOnFromItsNotification(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	queue, workflows, notifications := queuetest.New(client), workflowtest.New(client), notificationtest.New(client)
	moderator := tests.As(t, client, models.RoleModerator)
	list := "/admin/forge/subscribers"
	sheet := "Email,First name\r\nmai.tran@example.com,Mai\r\n"
	halogentest.Import(moderator.From(list), list, "meetup.csv", []byte(sheet), nil).AssertRedirect(list)
	run := halogentest.RunImportWorkflow(t, client, workflows, "subscribers")
	batch := halogentest.AssertImportQueued(t, queue, "subscribers", 1)

	member := tests.Staff(t, ctx, models.RoleModerator)
	moveTo := func(role models.Role) {
		member.Role = role
		if err := model.Save(ctx, member); err != nil {
			t.Fatal(err)
		}
	}
	moveTo(models.RoleAuthor)
	client.Attempt(batch.Jobs[0]).AssertFailed()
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
	at := strings.Index(retry, list+"/imports/")
	if at < 0 || !strings.HasSuffix(retry, "/actions/retry") {
		t.Fatalf("the notification tries again at %q", retry)
	}
	retry = retry[at:]

	// An author imports no readers, and a colleague finds no import of
	// theirs there.
	moderator.PostJSON(retry, map[string]any{}).AssertForbidden()
	colleague := tests.Hire(t, ctx, models.RoleModerator, "lan.pham@example.com")
	tests.AsUser(client, colleague).PostJSON(retry, map[string]any{}).AssertNotFound()

	// Back on the audience team, the moderator tries again, twice, and their
	// runs show the import once.
	tryAgain := func() {
		moderator.From(list).WithoutRedirects().PostJSON(retry, map[string]any{}).
			AssertRedirect(list).
			AssertFlash("toasts.0.title", "Import resumed")
	}
	moveTo(models.RoleModerator)
	tryAgain()
	tryAgain()
	runs := moderator.Get(list).AssertProp("queuedRuns.0.isCancelled", false).Prop[[]map[string]any]("queuedRuns")
	if len(runs) != 1 || runs[0]["retryUrl"] != nil {
		t.Errorf("the moderator follows %v, not the one import that goes on", runs)
	}

	// It stops once more, and their runs try it again as the notification does.
	moveTo(models.RoleAuthor)
	run.Advance().AssertFailed()
	moveTo(models.RoleModerator)
	stopped := moderator.Get(list).AssertProp("queuedRuns.0.isCancelled", true)
	if again := stopped.Prop[string]("queuedRuns.0.retryUrl"); !strings.HasSuffix(again, retry) {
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

	// Once the import is done, its notification has nothing left to try.
	moderator.From(list).WithoutRedirects().PostJSON(retry, map[string]any{}).
		AssertRedirect(list).
		AssertFlash("toasts.0.title", "This import can't be resumed")
}

// An admin who imports a sheet into the list while their last import there
// still runs is asked to wait for it, which the pages show them with its
// progress; a colleague's import runs beside it, and once the admin cancels
// theirs, the sheet imports.
func TestASecondImportWaitsForTheFirst(t *testing.T) {
	client := tests.New(t)
	queuetest.New(client)
	linh := tests.As(t, client, models.RoleAdmin)
	list := "/admin/forge/subscribers"
	sheet := []byte("Email,First name\r\nmai.tran@example.com,Mai\r\n")

	halogentest.Import(linh.From(list), list, "meetup.csv", sheet, nil).AssertRedirect(list)
	page := linh.Get(list).
		AssertProp("queuedRuns.0.label", "Import Subscribers").
		AssertProp("queuedRuns.0.records", 1).
		AssertProp("queuedRuns.0.progress", 0).
		AssertProp("queuedRuns.0.isFinished", false)
	halogentest.Import(linh.WithHeader("Accept", "application/json"), list, "meetup.csv", sheet, nil).
		AssertUnprocessable().
		AssertJSONPath("errors.file.0", "Your last import here is still running. Import this file once it has finished.")
	halogentest.Import(tests.As(t, client, models.RoleModerator).From(list), list, "meetup.csv", sheet, nil).
		AssertRedirect(list)

	linh.WithoutRedirects().From(list).Delete("/admin/forge/queued-runs/" + page.Prop[string]("queuedRuns.0.id")).AssertRedirect(list)
	linh.Get(list).AssertProp("queuedRuns.0.isCancelled", true)
	halogentest.Import(linh.From(list), list, "meetup.csv", sheet, nil).AssertRedirect(list)
}
