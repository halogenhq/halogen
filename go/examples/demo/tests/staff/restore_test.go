package staff

import (
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func TestAnAdminRestoresAMembersNameAndNeverTheirPassword(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	chief := tests.As(t, c, models.RoleAdmin)
	author := tests.Staff(t, ctx, models.RoleAuthor)
	record := staffURL(author)
	chief.From(record+"/edit").WithoutRedirects().
		WithHeader("If-Match", "*").PatchJSON(record+"?_section=1", map[string]any{"name": "An Phạm", "password": "correct horse", "password_confirmation": "correct horse"}).
		AssertFound()
	renamed := halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "staff", author.ID, func(e halogen.StoredActivity[models.User]) bool {
		return e.Event == "updated"
	})

	entries := chief.Get(record).AssertOK().ReloadOnly("activity").AssertOK().Prop[[]schema.ActivityEntry]("activity.data")
	at := slices.IndexFunc(entries, func(e schema.ActivityEntry) bool { return e.ID == renamed.ID })
	if at < 0 || entries[at].RestoreURL == nil {
		t.Fatalf("the rename offers no restore: %+v", entries)
	}
	for _, change := range entries[at].Changes {
		if restorable := change.Restorable != nil && *change.Restorable; restorable != (change.Field == "name") {
			t.Errorf("the %s change is restorable: %v", change.Field, restorable)
		}
	}
	restore := strings.TrimPrefix(*entries[at].RestoreURL, "http://example.com")
	chief.GetJSON(restore + "?field=password").AssertUnprocessable().AssertInvalid("password")

	chief.From(record).WithHeader("If-Match", "*").PostJSON(restore, map[string]any{"fields": []string{"name"}}).AssertFlash("toasts.0.status", "success")
	if member := c.Find[models.User](author.ID); member.Name != author.Name {
		t.Errorf("the restore left the name %q", member.Name)
	}
}
