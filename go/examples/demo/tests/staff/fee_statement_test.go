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
