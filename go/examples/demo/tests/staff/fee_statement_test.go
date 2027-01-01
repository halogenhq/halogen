package staff

import (
	"net/http"
	"path"
	"strconv"
	"strings"
	"testing"
	"time"

	pdf "github.com/spatie/laravel-pdf-go"
	"go.laravel.com/cache"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"github.com/halogenhq/halogen-documents/go/documentstest"

	"demo/admin"
	"demo/bootstrap"
	"demo/models"
	"demo/tests"
)

func TestAnAdminDownloadsAFreelancersFeeStatementOnceFromTheirRow(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	contributor := tests.Staff(t, client.Context(), models.RoleContributor)
	key := strconv.FormatInt(contributor.ID, 10)
	record := "/admin/forge/staff/" + key
	paid, err := model.Query[models.Post]().Where("user_id", "=", contributor.ID).WhereNotNull("fee").Count(ctx)
	if err != nil || paid == 0 {
		t.Fatalf("the contributor has %d paid posts, %v", paid, err)
	}

	admin := tests.As(t, client, models.RoleAdmin)
	halogentest.ReadList(t, admin.Get("/admin/forge/staff").AssertOK()).AssertRecordActionVisible(key, "download-fee-statement")
	link := halogentest.CallAction(admin.From("/admin/forge/staff").WithoutRedirects(), record, "download-fee-statement", nil).
		AssertStatus(http.StatusFound).
		Header.Get("Location")

	token, _, _ := strings.Cut(path.Base(link), "?")
	if kept, ok, err := cache.Get[string](ctx, "halogen.actions.download:"+token); err != nil || !ok || strings.Contains(kept, "fee-statement") {
		t.Errorf("the run waits as %q, %v", kept, err)
	}

	// The editor, who sees no fee, can't follow the admin's link either.
	editor := tests.As(t, client, models.RoleEditor)
	editor.Get(link).AssertNotFound()

	statement := admin.Get(link).AssertOK().AssertDownload(contributor.Name + " fee statement.csv")
	rows := halogentest.ReadCSV(t, []byte(statement.Body))
	if len(rows) != int(paid)+1 || rows[0][0] != "Title" || rows[0][2] != "Fee (VND)" {
		t.Errorf("the statement is %q, for %d paid posts", rows, paid)
	}
	admin.Get(link).AssertNotFound()

	halogentest.ReadList(t, editor.Get("/admin/forge/staff").AssertOK()).AssertRecordActionHidden(key, "download-fee-statement")
	halogentest.CallAction(editor.From("/admin/forge/staff"), record, "download-fee-statement", nil).AssertForbidden()
}

func TestAnAdminOpensAndEmailsAWritersStatementOfAMonthAsItWasFirstMade(t *testing.T) {
	printer := &pdf.FakeDriver{}
	options := bootstrap.Options()
	options.Packages = append(options.Packages, pdf.New(func(cfg *pdf.Config) {
		cfg.Drivers, cfg.Driver = map[string]pdf.Driver{"fake": printer}, "fake"
	}))
	client := tests.NewOf(t, options)
	ctx := client.Context()
	contributor := tests.Staff(t, ctx, models.RoleContributor)
	if _, err := model.Query[models.User]().Where("id", "=", contributor.ID).Update(ctx, map[string]any{"locale": "vi"}); err != nil {
		t.Fatal(err)
	}
	posts, err := model.Query[models.Post]().Where("user_id", "=", contributor.ID).OrderBy("id").Limit(2).Get(ctx)
	if err != nil || len(posts) != 2 {
		t.Fatalf("the contributor has the posts %v, %v", posts, err)
	}
	zone, err := time.LoadLocation("Asia/Ho_Chi_Minh")
	if err != nil {
		t.Fatal(err)
	}
	now := client.Now().In(zone)
	underWay := time.Date(now.Year(), now.Month(), 1, 0, 0, 0, 0, zone)
	first := underWay.AddDate(0, -1, 0)
	// The second came out in the last minute of the month before, in Hanoi.
	for i, at := range []time.Time{first.Add(time.Minute), first.Add(-time.Minute)} {
		if _, err := model.Query[models.Post]().Where("id", "=", posts[i].ID).
			Update(ctx, map[string]any{"title": []string{"<b>Ownership</b>", "Lifetimes"}[i], "fee": 1_500_000, "published": true, "published_at": at.UTC()}); err != nil {
			t.Fatal(err)
		}
	}

	record := "/admin/forge/staff/" + strconv.FormatInt(contributor.ID, 10)
	statement := admin.FeeStatement{}
	admin := tests.As(t, client, models.RoleAdmin).From("/admin/forge/staff")
	month := map[string]any{"key": first.Format("2006-01")}
	open := func() schema.FileDetails {
		return halogentest.CallAction(admin, record, "open-fee-statement", month).AssertRedirect("/admin/forge/staff").Flash[schema.FileDetails]("file")
	}
	// The month under way gets no statement before it ends.
	halogentest.CallAction(admin, record, "open-fee-statement", map[string]any{"key": underWay.Format("2006-01")}).AssertInvalid("key")
	if file := open(); file.Viewer != schema.FileViewerPDF || !strings.HasSuffix(file.Name, first.Format("01-2006")+".pdf") {
		t.Errorf("the statement opens as %+v", file)
	}
	open()
	printed := printer.Requests()
	if len(printed) != 1 {
		t.Fatalf("the statement was printed %d times", len(printed))
	}
	for text, shows := range map[string]bool{"Bảng nhuận bút " + first.Format("01/2006"): true, "&lt;b&gt;Ownership": true, "1\u00a0500\u00a0000": true, "Lifetimes": false} {
		if strings.Contains(printed[0].HTML, text) != shows {
			t.Errorf("the statement shows %q: %t, in %s", text, !shows, printed[0].HTML)
		}
	}

	emails := mailtest.New(client)
	halogentest.CallAction(admin, record, "email-fee-statement", map[string]any{"key": month["key"], "to": contributor.Email}).AssertRedirect("/admin/forge/staff")
	emails.AssertQueued(func(_ mail.Message, email mail.QueuedEmail) bool { return email.HasTo(contributor.Email) })
	documentstest.AssertDocumentSent(t, ctx, statement, contributor, first.Format("2006-01"), contributor.Email)
	admin.Get("/admin/forge/generated-documents").AssertOK()

	editor := tests.As(t, client, models.RoleEditor).From("/admin/forge/staff")
	halogentest.CallAction(editor, record, "open-fee-statement", month).AssertForbidden()
	editor.Get("/admin/forge/generated-documents").AssertForbidden()
}

func TestAnAdminDownloadsTheFeeStatementsOfTheSelectedWritersInOneFile(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	contributor, viewer := tests.Staff(t, ctx, models.RoleContributor), tests.Staff(t, ctx, models.RoleViewer)
	paid, err := model.Query[models.Post]().Where("user_id", "=", contributor.ID).WhereNotNull("fee").Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	admin := tests.As(t, client, models.RoleAdmin).From("/admin/forge/staff").WithoutRedirects()
	link := func(keys ...any) string {
		return halogentest.CallBulkAction(admin, "/admin/forge/staff", "download-fee-statements", keys, nil).
			AssertStatus(http.StatusFound).Header.Get("Location")
	}

	rows := halogentest.ReadCSV(t, []byte(admin.Get(link(contributor.ID, viewer.ID)).AssertOK().AssertDownload("Fee statements.csv").Body))
	if len(rows) != int(paid)+1 || rows[0][0] != "Writer" || rows[1][0] != contributor.Name {
		t.Errorf("the statements are %q, for %d paid posts", rows, paid)
	}

	// Someone who writes nothing is owed nothing, which a toast says in place of an empty file.
	admin.Get(link(viewer.ID)).AssertRedirect("/admin/forge/staff")

	// A record that is gone when the link is followed takes the file with it.
	late := link(contributor.ID, viewer.ID)
	if _, err := model.Query[models.User]().Where("id", "=", viewer.ID).Delete(ctx); err != nil {
		t.Fatal(err)
	}
	admin.Get(late).AssertRedirect("/admin/forge/staff")

	halogentest.ReadList(t, tests.As(t, client, models.RoleEditor).Get("/admin/forge/staff").AssertOK()).
		AssertBulkActionNotAllowed(contributor.ID, "download-fee-statements")
}

func TestAnAdminGetsEveryFeeStatementFromTheBellOnceTheQueueMadeTheFile(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	paid, err := model.Query[models.Post]().WhereNotNull("fee").Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	queue, notifications := queuetest.New(client), notificationtest.New(client)
	admin := tests.As(t, client, models.RoleAdmin).From("/admin/forge/staff")
	halogentest.CallResourceAction(admin, "/admin/forge/staff", "download-all-fee-statements", nil).
		AssertRedirect("/admin/forge/staff").
		AssertFlashMissing("file")
	batch := halogentest.AssertActionQueued(t, queue, "staff", "download-all-fee-statements")
	client.Attempt(batch.Jobs[0]).AssertSucceeded()
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, queue, "staff")).AssertSucceeded()

	var open string
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleAdmin), func(n schema.Notification) bool {
		if len(n.Actions) != 1 || n.Actions[0].Label != "Download" || n.Actions[0].RunURL == nil {
			return false
		}
		open = *n.Actions[0].RunURL

		return n.Status == schema.StatusSuccess
	})

	file := admin.PostJSON(open, map[string]any{}).AssertRedirect("/admin/forge/staff").Flash[schema.FileDetails]("file")
	if file.Viewer != "" || file.URL != nil {
		t.Errorf("the statements open as %+v", file)
	}
	rows := halogentest.ReadCSV(t, []byte(admin.Get(*file.DownloadURL).AssertOK().AssertDownload("Fee statements.csv").Body))
	if len(rows) != int(paid)+1 || rows[0][0] != "Writer" {
		t.Errorf("the statements hold %d rows, for %d paid posts", len(rows), paid)
	}

	tests.As(t, client, models.RoleEditor).PostJSON(open, map[string]any{}).AssertNotFound()
	admin.PostJSON(open+"x", map[string]any{}).AssertNotFound()

	var kept []string
	for path, err := range client.Disk("local").AllFiles(ctx, "halogen-files") {
		if err != nil {
			t.Fatal(err)
		}
		kept = append(kept, path)
	}
	if len(kept) != 1 {
		t.Fatalf("the files disk holds %v, not the statements alone", kept)
	}

	// The prune deletes the file past its retention, and the bell says so before it and after.
	client.Travel(49 * time.Hour)
	for range 2 {
		admin.PostJSON(open, map[string]any{}).
			AssertRedirect("/admin/forge/staff").
			AssertFlashMissing("file").
			AssertFlash("toasts.0.title", "Files are kept for 2 days. Run it again for a new one.")
		client.Command("halogen:prune").AssertSuccessful()
	}
	client.Disk("local").AssertMissing(kept[0])
}
