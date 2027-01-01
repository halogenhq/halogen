package samples

import (
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	activity "shop/docs/resources/activity-log/admin"
	"shop/docs/resources/activity-log/migrations"
	restorable "shop/docs/resources/activity-log/restorable"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestAnOrdersEarlierNotesComeBackFromItsTimeline(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Migrations = append(o.Migrations, migrations.All...)
		o.Packages[len(o.Packages)-1] = halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
			ActivityLog(activity.ActivityLog).Resources(restorable.Orders())
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.Notes = new("Leave at the door") })
	browser := client.ActingAs(&staff).Client
	record := "/admin/orders/" + order.Number
	edit := browser.Get(record + "/edit").AssertOK()
	input := halogentest.ReadFormPage(t, edit).Submitted()
	input["notes"] = "Gift wrap"
	halogentest.ResourceAt("/admin/orders").SubmittedFrom(t, edit).AtVersion(edit.Prop[schema.RecordVersion]("record.$version")).Update(t, browser, order.Number, input).AssertRedirect(record + "/edit")
	changed := halogentest.AssertActivityLogged(t, client.Context(), activity.ActivityLog, "/admin", "orders", order.ID,
		func(entry halogen.StoredActivity[models.User]) bool { return entry.Event == "updated" })

	entries := browser.Get(record).AssertOK().ReloadOnly("activity").AssertOK().Prop[[]schema.ActivityEntry]("activity.data")
	at := slices.IndexFunc(entries, func(entry schema.ActivityEntry) bool { return entry.ID == changed.ID })
	if at < 0 || entries[at].RestoreURL == nil {
		t.Fatalf("the timeline offers no restore: %+v", entries)
	}
	restore := strings.TrimPrefix(*entries[at].RestoreURL, "http://example.com")
	preview := browser.GetJSON(restore).AssertOK().AssertJSONPath("changes.0.new", "Leave at the door").JSON[schema.ActivityRestorePreview]()

	browser.From(record).WithHeader("If-Match", string(*preview.Version)).PostJSON(restore, map[string]any{"fields": []string{"notes"}}).
		AssertFlash("toasts.0.status", "success")
	client.AssertDatabaseHas("orders", db.Values{"id": order.ID, "notes": "Leave at the door"})
	halogentest.AssertActivityLogged(t, client.Context(), activity.ActivityLog, "/admin", "orders", order.ID,
		func(entry halogen.StoredActivity[models.User]) bool {
			return entry.Event == "values_restored" && entry.RestoredFrom == changed.ID
		})
}
