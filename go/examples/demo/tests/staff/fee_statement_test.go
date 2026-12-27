package staff

import (
	"net/http"
	"path"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/cache"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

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
