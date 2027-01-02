package audience

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"net/http"
	"reflect"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/xuri/excelize/v2"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queuetest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func TestTheCommunityTeamExportsTheReadersSelectedForASponsorAsAWorkbook(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	readers, err := model.Query[models.Subscriber]().WhereEq("publication_id", forge.ID).OrderBy("id").Limit(2).Get(ctx)
	if err != nil || len(readers) != 2 {
		t.Fatalf("the seed's readers of The Forge: %v", err)
	}
	ann := readers[0]
	// A sponsor reads who gets the edition, and not how to write to them.
	choice := halogentest.ExportChoice{
		Columns: []string{"email", "name"},
		Keys:    []string{strconv.FormatInt(ann.ID, 10)},
		Options: admin.SubscriberExportOptions{MaskAddresses: true},
	}
	fake := queuetest.New(client)

	// An editor helps the community team with the readers, whose list they
	// open but don't export.
	editor := tests.As(t, client, models.RoleEditor)
	editor.Get("/admin/forge/subscribers").AssertOK()
	halogentest.Export(editor, "/admin/forge/subscribers", choice).AssertForbidden()
	fake.AssertNothingPushed()

	// The admin's export of the sponsor's readers is a workbook, which a
	// queue writes: the plan freezes the selection's key, the batch writes
	// its range, and its callback the file.
	admin := tests.As(t, client, models.RoleAdmin)
	halogentest.Export(admin.From("/admin/forge/subscribers"), "/admin/forge/subscribers", choice).
		AssertRedirect("/admin/forge/subscribers").
		AssertProp("queuedRuns.0.label", "Export Subscribers").
		AssertProp("queuedRuns.0.records", 0).
		AssertProp("queuedRuns.0.isWaiting", true).
		AssertPropMissing("queuedRuns.0.progress").
		AssertPropMissing("queuedRuns.0.cancelUrl").
		AssertPropMissing("queuedRuns.0.notification")
	client.Attempt(halogentest.QueuedExportPlan(t, fake, "subscribers")).AssertSucceeded()
	admin.Get("/admin/forge/subscribers").AssertProp("queuedRuns.0.isWaiting", false)
	batch := halogentest.AssertExportQueued(t, fake, "subscribers", 1)
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
	}
	halogentest.RunBatchThen(t, ctx, batch)
	client.Attempt(halogentest.QueuedExportFinish(t, fake, "subscribers")).AssertSucceeded()

	files := client.Disk("local")
	var written []string
	for path, err := range files.AllFiles(ctx, "halogen-files") {
		if err != nil {
			t.Fatal(err)
		}
		written = append(written, path)
	}
	if len(written) != 1 || !strings.HasSuffix(written[0], ".xlsx") {
		t.Fatalf("the files disk holds %v, not the workbook alone", written)
	}
	name := written[0][strings.LastIndex(written[0], "/")+1:]
	ended := admin.Get("/admin/forge/subscribers").
		AssertProp("queuedRuns.0.notification.title", "Export ready").
		AssertProp("queuedRuns.0.notification.actions.0.label", "Download")
	if link := ended.Prop[string]("queuedRuns.0.notification.actions.0.url"); !strings.HasSuffix(link, "/admin/forge/subscribers/exports/"+name) {
		t.Errorf("the run downloads %s", link)
	}
	download := admin.Get("/admin/forge/subscribers/exports/" + name).
		AssertOK().
		AssertDownload("subscribers.xlsx")
	// A download that stops halfway goes on from where it stopped.
	rest := admin.WithHeader("Range", "bytes=0-1").Get("/admin/forge/subscribers/exports/" + name).
		AssertStatus(http.StatusPartialContent).
		AssertDownload("subscribers.xlsx")
	if rest.Body != "PK" {
		t.Errorf("the workbook's first two bytes are %q", rest.Body)
	}
	workbook, err := excelize.OpenReader(bytes.NewReader([]byte(download.Body)))
	if err != nil {
		t.Fatal(err)
	}
	rows, err := workbook.GetRows("Sheet1")
	if err != nil {
		t.Fatal(err)
	}
	_, domain, _ := strings.Cut(ann.Email, "@")
	if want := [][]string{{"Email", "Full name"}, {ann.Email[:1] + "•••@" + domain, ann.FirstName}}; !reflect.DeepEqual(rows, want) {
		t.Errorf("the workbook holds %q, want %q", rows, want)
	}

	// The file is the admin's alone, and The Forge's: the admin works for
	// The Anvil too, whose readers' list doesn't lead to it.
	tests.As(t, client, models.RoleModerator).Get("/admin/forge/subscribers/exports/" + name).AssertNotFound()
	editor.Get("/admin/forge/subscribers/exports/" + name).AssertForbidden()
	admin.Get("/admin/anvil/subscribers").AssertOK()
	admin.Get("/admin/anvil/subscribers/exports/" + name).AssertNotFound()
}

// The queue writes the pages of a range to a part, and the part to the workbook.
func TestTheWorkbookOfManyReadersHoldsTheRowsOfTheirStreamedFile(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	// More than two of the export's pages, whose readers joined on one of three days.
	readers := make([]models.Subscriber, 1_100)
	for i := range readers {
		readers[i] = models.Subscriber{
			PublicationID: forge.ID,
			Email:         fmt.Sprintf("guild.%d@guild.example", i),
			FirstName:     []string{"Thảo", `Anh "Ace"`, "Mai,\nVy"}[i%3],
			Status:        models.SubscriberStatusSubscribed,
			ConfirmedAt:   new(time.Date(2026, 3, 1+i%3, 11, 0, 0, 0, time.UTC)),
			Interests:     db.JSON[[]string]{V: []string{}},
			CreatedAt:     time.Date(2026, 3, 1+i%3, 9, 0, 0, 0, time.UTC),
		}
	}
	if err := model.InsertMany(ctx, readers); err != nil {
		t.Fatal(err)
	}
	admin := tests.As(t, client, models.RoleAdmin)
	const list = "/admin/forge/subscribers"
	choice := halogentest.ExportChoice{Columns: []string{"email", "name", "created_at"}, Query: "search=guild.example&sort=-created_at"}
	choice.Format = "csv"
	streamed := halogentest.ExportRows(t, admin, list, choice)
	if len(streamed) != 1+len(readers) {
		t.Fatalf("the file holds %d rows", len(streamed))
	}

	fake := queuetest.New(client)
	choice.Format = "xlsx"
	halogentest.Export(admin, list, choice).AssertRedirect(list + "?" + choice.Query)
	client.Attempt(halogentest.QueuedExportPlan(t, fake, "subscribers")).AssertSucceeded()
	batch := halogentest.AssertExportQueued(t, fake, "subscribers", 1)
	client.Attempt(batch.Jobs[0]).AssertSucceeded()
	halogentest.RunBatchThen(t, ctx, batch)
	client.Attempt(halogentest.QueuedExportFinish(t, fake, "subscribers")).AssertSucceeded()
	for path, err := range client.Disk("local").AllFiles(ctx, "halogen-files") {
		if err != nil {
			t.Fatal(err)
		}
		file, err := client.Disk("local").Get(ctx, path)
		if err != nil {
			t.Fatal(err)
		}
		workbook, err := excelize.OpenReader(bytes.NewReader(file))
		if err != nil {
			t.Fatal(err)
		}
		if rows, err := workbook.GetRows("Sheet1"); err != nil || !reflect.DeepEqual(rows, streamed) {
			t.Errorf("the workbook holds %d rows, %v, that aren't the streamed file's %d", len(rows), err, len(streamed))
		}
		return
	}
	t.Error("the queue wrote no workbook")
}

func TestASecondClickOnExportStartsNoSecondWorkbook(t *testing.T) {
	client := tests.New(t)
	fake := queuetest.New(client)
	admin := tests.As(t, client, models.RoleAdmin)
	const list = "/admin/forge/subscribers"
	choice := halogentest.ExportChoice{Columns: []string{"email"}}
	for range 2 {
		halogentest.Export(admin.From(list), list, choice).AssertRedirect(list).AssertPropCount("queuedRuns", 1)
	}
	fake.AssertPushedTimes[any](1)

	// A while later, the same list exports again.
	client.Travel(time.Minute)
	halogentest.Export(admin.From(list), list, choice).AssertRedirect(list).AssertPropCount("queuedRuns", 2)
	fake.AssertPushedTimes[any](2)
}

func TestAModeratorMovedToTheEditorsDeskBeforeThePlanRunsExportsNoReader(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	fake := queuetest.New(client)
	moderator := tests.As(t, client, models.RoleModerator)
	halogentest.Export(moderator, "/admin/forge/subscribers", halogentest.ExportChoice{Columns: []string{"email"}}).AssertRedirect("/admin/forge/subscribers")
	plan := halogentest.QueuedExportPlan(t, fake, "subscribers")

	// An editor opens the readers' list but doesn't export it, so the plan
	// reads no reader's key.
	member, err := model.Query[models.User]().WhereEq("role", models.RoleModerator).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	member.Role = models.RoleEditor
	if err := model.Save(ctx, &member); err != nil {
		t.Fatal(err)
	}
	client.Attempt(plan).AssertFailed()
	fake.AssertNothingBatched()
	for path, err := range client.Disk("local").AllFiles(ctx, "halogen-files") {
		if err != nil {
			t.Fatal(err)
		}
		t.Errorf("the plan wrote %s", path)
	}
}

func TestAReaderWhoLeavesTheListWhileTheExportRunsIsLeftOutOfIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	readers, err := model.Query[models.Subscriber]().WhereEq("publication_id", forge.ID).OrderBy("id").Limit(2).Get(ctx)
	if err != nil || len(readers) != 2 {
		t.Fatalf("the seed's readers of The Forge: %v", err)
	}
	for i := range readers {
		if err := model.Update(ctx, &readers[i], db.Values{
			"email": fmt.Sprintf("sponsor-%d@guild.example", i), "status": models.SubscriberStatusSubscribed, "confirmed_at": time.Now(),
		}); err != nil {
			t.Fatal(err)
		}
	}
	fake := queuetest.New(client)
	admin := tests.As(t, client, models.RoleAdmin)
	halogentest.Export(admin, "/admin/forge/subscribers", halogentest.ExportChoice{Columns: []string{"email"}, Query: "search=guild.example"}).AssertRedirect("/admin/forge/subscribers?search=guild.example")
	client.Attempt(halogentest.QueuedExportPlan(t, fake, "subscribers")).AssertSucceeded()
	batch := halogentest.AssertExportQueued(t, fake, "subscribers", 1)

	// The second reader's address leaves the search between the plan and its range.
	if err := model.Update(ctx, &readers[1], db.Values{"email": "elsewhere@reader.example"}); err != nil {
		t.Fatal(err)
	}
	client.Attempt(batch.Jobs[0]).AssertSucceeded()
	var parts []string
	for path, err := range client.Disk("local").AllFiles(ctx, "halogen-files") {
		if err != nil {
			t.Fatal(err)
		}
		if strings.HasSuffix(path, ".part") {
			part, err := client.Disk("local").Get(ctx, path)
			if err != nil {
				t.Fatal(err)
			}
			parts = append(parts, string(part))
		}
	}
	if len(parts) != 1 || !strings.Contains(parts[0], "sponsor-0@guild.example") || strings.Contains(parts[0], "elsewhere") || strings.Contains(parts[0], "sponsor-1") {
		t.Errorf("the range holds %q", parts)
	}

	notifications := notificationtest.New(client)
	halogentest.RunBatchThen(t, ctx, batch)
	client.Attempt(halogentest.QueuedExportFinish(t, fake, "subscribers")).AssertSucceeded()
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleAdmin), func(n schema.Notification) bool {
		return n.Body != nil && strings.HasPrefix(*n.Body, "1 ")
	})
}

func TestAnExportRefusesMoreReadersThanASelectionHolds(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)
	keys := make([]string, 1001)
	for i := range keys {
		keys[i] = strconv.Itoa(i + 1)
	}
	choice := halogentest.ExportChoice{Columns: []string{"email"}, Format: "csv", Keys: keys}
	halogentest.Export(admin, "/admin/forge/subscribers", choice).AssertUnprocessable()
	choice.Keys = keys[:1000]
	halogentest.Export(admin, "/admin/forge/subscribers", choice).AssertOK()
}

func TestAModeratorMovedToTheEditorsDeskWhileTheExportRunsIsToldItFailed(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	fake := queuetest.New(client)
	notifications := notificationtest.New(client)
	moderator := tests.As(t, client, models.RoleModerator)
	halogentest.Export(moderator, "/admin/forge/subscribers", halogentest.ExportChoice{Columns: []string{"email"}}).AssertRedirect("/admin/forge/subscribers")
	client.Attempt(halogentest.QueuedExportPlan(t, fake, "subscribers")).AssertSucceeded()
	batch := halogentest.AssertExportQueued(t, fake, "subscribers", 1)

	// Once the moderator helps the editors, who don't export the readers,
	// the range writes none of them, and the export fails.
	member, err := model.Query[models.User]().WhereEq("role", models.RoleModerator).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	member.Role = models.RoleEditor
	if err := model.Save(ctx, &member); err != nil {
		t.Fatal(err)
	}
	client.Attempt(batch.Jobs[0]).AssertFailed()
	halogentest.RunBatchCatch(t, ctx, batch, nil)
	client.Attempt(halogentest.QueuedExportFinish(t, fake, "subscribers")).AssertSucceeded()

	// The frozen keys go, and the member is told, in their language.
	for path, err := range client.Disk("local").AllFiles(ctx, "halogen-files") {
		if err != nil {
			t.Fatal(err)
		}
		t.Errorf("the failed export left %s behind", path)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, &member, func(n schema.Notification) bool {
		return n.Title == "Xuất thất bại" && n.Status == schema.StatusDanger
	})
}

// A worker that is killed counts as a failed try, as one whose disk is away does.
func TestAnExportOutlivesTheTriesThatFailAndTellsItsUserOnce(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	fake := queuetest.New(client)
	notifications := notificationtest.New(client)
	moderator := tests.As(t, client, models.RoleModerator)
	const list = "/admin/forge/subscribers"
	halogentest.Export(moderator, list, halogentest.ExportChoice{Columns: []string{"email"}}).AssertRedirect(list)
	files := client.Disk("local")

	// A plan that is handed out again queues no second batch.
	plan := halogentest.QueuedExportPlan(t, fake, "subscribers")
	client.Attempt(plan).AssertSucceeded()
	client.Attempt(plan, queuetest.Number(2)).AssertSucceeded()
	fake.AssertBatchCount(1)
	batch := halogentest.AssertExportQueued(t, fake, "subscribers", 1)

	without := func(suffix string, job any) {
		t.Helper()
		path, content := storedFile(t, ctx, files, suffix)
		if err := files.Delete(ctx, path); err != nil {
			t.Fatal(err)
		}
		if !client.Attempt(job).AssertFailed().Retryable {
			t.Errorf("the queue doesn't try the job without its %s again", suffix)
		}
		if err := files.Put(ctx, path, content); err != nil {
			t.Fatal(err)
		}
		client.Attempt(job, queuetest.Number(2)).AssertSucceeded()
	}
	without(".keys", batch.Jobs[0])
	halogentest.RunBatchThen(t, ctx, batch)
	finish := halogentest.QueuedExportFinish(t, fake, "subscribers")
	without(".part", finish)

	// The queue hands the last job out again, and one that failed for good before it.
	client.Attempt(finish, queuetest.Number(3)).AssertSucceeded()
	halogentest.RunBatchCatch(t, ctx, batch, nil)
	client.Attempt(halogentest.QueuedExportFinish(t, fake, "subscribers")).AssertSucceeded()
	notifications.AssertSentTimes[*halogen.Notification](1)
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleModerator), func(n schema.Notification) bool {
		return n.Status == schema.StatusSuccess
	})
	path, _ := storedFile(t, ctx, files, ".xlsx")
	moderator.Get(list + "/exports/" + path[strings.LastIndex(path, "/")+1:]).AssertOK()
}

func TestAPlanThatFailsForGoodTellsItsUser(t *testing.T) {
	client := tests.New(t)
	fake := queuetest.New(client)
	notifications := notificationtest.New(client)
	moderator := tests.As(t, client, models.RoleModerator)
	halogentest.Export(moderator, "/admin/forge/subscribers", halogentest.ExportChoice{Columns: []string{"email"}}).AssertRedirect("/admin/forge/subscribers")
	plan := halogentest.QueuedExportPlan(t, fake, "subscribers")
	if err := plan.(interface {
		Failed(context.Context, error) error
	}).Failed(client.Context(), errors.New("the database is away")); err != nil {
		t.Fatal(err)
	}
	client.Attempt(halogentest.QueuedExportFinish(t, fake, "subscribers")).AssertSucceeded()
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, client.Context(), models.RoleModerator), func(n schema.Notification) bool {
		return n.Status == schema.StatusDanger
	})
}

func storedFile(t *testing.T, ctx context.Context, files *laraveltest.Disk, suffix string) (string, []byte) {
	t.Helper()
	for path, err := range files.AllFiles(ctx, "halogen-files") {
		if err != nil {
			t.Fatal(err)
		}
		if !strings.HasSuffix(path, suffix) {
			continue
		}
		content, err := files.Get(ctx, path)
		if err != nil {
			t.Fatal(err)
		}
		return path, content
	}
	t.Fatalf("the files disk holds no %s", suffix)

	return "", nil
}

func TestAStreamedExportOfTheReadersRefusesAColumnItDoesntHave(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)

	rows := halogentest.ExportRows(t, admin, "/admin/forge/subscribers", halogentest.ExportChoice{Columns: []string{"email"}, Format: "csv", Query: "search=example.net"})
	if len(rows) < 2 || !reflect.DeepEqual(rows[0], []string{"Email"}) {
		t.Errorf("the file starts %q", rows[:min(len(rows), 2)])
	}
	if len(rows) > 1 && strings.Contains(rows[1][0], "•") {
		t.Errorf("the mailing service reads the address %q", rows[1][0])
	}
	halogentest.Export(admin, "/admin/forge/subscribers", halogentest.ExportChoice{Columns: []string{"email", "secret"}, Format: "csv"}).
		AssertUnprocessable().
		AssertJSONPath("errors.columns.0", "The export has no column secret")
	halogentest.Export(admin, "/admin/forge/subscribers", halogentest.ExportChoice{Columns: []string{}, Format: "csv"}).
		AssertUnprocessable().
		AssertJSONPath("errors.columns.0", "Choose at least one column")
	halogentest.Export(admin, "/admin/forge/subscribers", halogentest.ExportChoice{Format: "pdf"}).
		AssertUnprocessable().
		AssertJSONPath("errors.format.0", "Choose a format from the list")
}

func TestAWorkbookExpiresAndLeavesThePrivateDiskAfterTwoDays(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	ann, err := model.Query[models.Subscriber]().WhereEq("publication_id", forge.ID).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	fake := queuetest.New(client)
	admin := tests.As(t, client, models.RoleAdmin)
	choice := halogentest.ExportChoice{Columns: []string{"email"}, Keys: []string{strconv.FormatInt(ann.ID, 10)}}
	halogentest.Export(admin, "/admin/forge/subscribers", choice).AssertRedirect("/admin/forge/subscribers")
	client.Attempt(halogentest.QueuedExportPlan(t, fake, "subscribers")).AssertSucceeded()
	batch := halogentest.AssertExportQueued(t, fake, "subscribers", 1)
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
	}
	halogentest.RunBatchThen(t, ctx, batch)
	client.Attempt(halogentest.QueuedExportFinish(t, fake, "subscribers")).AssertSucceeded()
	files := client.Disk("local")
	var written []string
	for path, err := range files.AllFiles(ctx, "halogen-files") {
		if err != nil {
			t.Fatal(err)
		}
		written = append(written, path)
	}
	if len(written) != 1 {
		t.Fatalf("the files disk holds %v, not the workbook alone", written)
	}
	link := "/admin/forge/subscribers/exports/" + written[0][strings.LastIndex(written[0], "/")+1:]

	client.Travel(24 * time.Hour)
	client.Command("halogen:prune").AssertSuccessful()
	admin.Get(link).AssertOK()

	// Past its retention, the link says that the workbook expired, before
	// the prune deletes it and after.
	client.Travel(48 * time.Hour)
	for range 2 {
		admin.Get(link).
			AssertStatus(http.StatusGone).
			AssertInertia("Halogen/Error").
			AssertProp("error.message", "Files are kept for 2 days. Run it again for a new one.")
		client.Command("halogen:prune").AssertSuccessful()
	}
	files.AssertMissing(written[0])
}

type auditor struct{ ID int64 }

func (a auditor) AuthIdentifier() string  { return strconv.FormatInt(a.ID, 10) }
func (auditor) AuthPassword() string      { return "" }
func (auditor) AuthRememberToken() string { return "" }

// The auditors share the store that keeps the staff's notifications, so nothing tells them of a queue's file.
func TestAUserWithoutTheBellDownloadsAnExportThatTheQueueWouldWrite(t *testing.T) {
	anyone := func() auth.Ability[auditor] { return func(context.Context, *auditor) error { return nil } }
	none := func(*models.Tag) auth.Ability[auditor] {
		return func(context.Context, *auditor) error { return auth.Deny("The auditors read.") }
	}
	export := func(most int) *laraveltest.Client {
		renderer := halogentest.NewFixtureRenderer()
		return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
			options.Packages = append(options.Packages, renderer, halogen.NewPanel("audit", anyone).
				Renderer(renderer).
				DatabaseNotifications(admin.Notifications).
				Resources(halogen.For[auditor]().NewResource[models.Tag]().
					Policy(halogen.Policy[models.Tag, auditor]{ViewAny: anyone, Create: anyone, Update: none, Delete: none}).
					Table(func(m *models.Tag) *table.Table { return table.New(table.NewTextColumn(&m.Name)) }).
					Export(func(m *models.Tag) *export.Exporter {
						return export.New(export.NewColumn(&m.Name)).Queued().MaxRows(most)
					})))
		}))
	}
	as := func(client *laraveltest.Client) *webtest.Client {
		return client.WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &auditor{ID: 1}) }).Client
	}
	choice := halogentest.ExportChoice{Columns: []string{"name"}}

	client := export(1000)
	count, err := model.Query[models.Tag]().Count(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if rows := halogentest.ExportRows(t, as(client), "/audit/tags", choice); len(rows) != count+1 {
		t.Errorf("the file holds %d rows of %d tags", len(rows), count)
	}

	refused := halogentest.Export(as(export(1)).From("/audit/tags"), "/audit/tags", choice).AssertOK()
	halogentest.AssertNotified(t, refused, schema.StatusDanger, "Too many rows to export")
}
