package staff

import (
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/cache"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/activitylog"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func TestTheTimelineLoadsOnDemandAndWithholdsTheFee(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	chief := tests.As(t, c, models.RoleAdmin)
	queue := queuetest.New(c)
	const path = "/admin/forge/posts/2"
	chief.WithoutRedirects().PatchJSON(path, map[string]any{"title": "The compiler handbook", "fee": 1500000}).AssertFound()
	updated := func(e activitylog.Entry) bool { return e.Event == "updated" }
	entry := halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", 2, updated)
	if entry.UserID == nil || *entry.UserID != "1" || entry.Tenant == nil || *entry.Tenant != "1" {
		t.Fatalf("wrong actor or tenant: %+v", entry)
	}
	view := chief.Get(path).AssertOK().AssertProp("hasActivity", true).AssertPropMissing("activity").
		AssertProp("activityUrl", "http://example.com/admin/forge/activity?filter[resource][]=posts&search=2")
	timeline := view.ReloadOnly("activity").AssertOK()
	timeline.AssertProp("activity.data.0.label", "Updated").AssertProp("activity.data.0.actor.id", 1)
	changes := timeline.Prop[[]schema.ActivityChange]("activity.data.0.changes")
	if !slices.ContainsFunc(changes, func(c schema.ActivityChange) bool {
		return c.Field == "fee" && string(c.New) == "1500000" && c.Component != nil
	}) {
		t.Fatalf("fee missing from %+v", changes)
	}
	viewer := tests.As(t, c, models.RoleViewer)
	hidden := viewer.Get(path).AssertOK().ReloadOnly("activity").AssertOK()
	if strings.Contains(hidden.Body, "1500000") || strings.Contains(hidden.Body, `"fee"`) {
		t.Fatal("the board saw the fee")
	}
	hidden.AssertProp("activity.data.0.changes.0.label", "Title").AssertProp("activity.data.0.changes.0.new", "The compiler handbook")
	halogentest.AssertActivityQueued(t, queue, func(j admin.ReindexPost) bool { return j.PostID == 2 && j.Actor == "1" })
	tests.As(t, c, models.RoleEditor).Get("/admin/forge/activity").AssertForbidden()
}

func TestAnActivityFilterAndPruneKeepOnlyTheMatchingEntries(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	chief := tests.As(t, c, models.RoleAdmin)
	chief.WithoutRedirects().PatchJSON("/admin/forge/tags/1", map[string]any{"name": "Rust language", "handle": "rust"}).AssertFound()
	c.Travel(366 * 24 * time.Hour)
	chief.WithoutRedirects().PatchJSON("/admin/forge/tags/2", map[string]any{"name": "Laravel framework", "handle": "laravel"}).AssertFound()
	page := chief.Get("/admin/forge/activity?filter[resource][]=tags&filter[event][]=updated&filter[user_id][]=1&search=2").AssertOK()
	page.AssertProp("records.data.0.entry.changes.0.old", "Laravel").AssertProp("records.data.0.entry.changes.0.new", "Laravel framework")
	if rows := page.Prop[[]map[string]any]("records.data"); len(rows) != 1 {
		t.Errorf("the record filter returned %d records", len(rows))
	}
	before := time.Now().UTC().Add(48 * time.Hour).Format("2006-01-02")
	chief.Get("/admin/forge/activity?filter[created_at]=.."+before).AssertOK().AssertProp("records.data.0.record_key", "1")
	c.Command("halogen:prune").AssertSuccessful()
	halogentest.AssertActivityNotLogged(t, ctx, admin.Activity, "/admin", "tags", 1)
	halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "tags", 2, func(e activitylog.Entry) bool { return e.Event == "updated" })
}

func TestAPruneLeavesTheEntriesToARunThatIsStillGoing(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	chief := tests.As(t, c, models.RoleAdmin)
	chief.WithoutRedirects().PatchJSON("/admin/forge/tags/1", map[string]any{"name": "Rust language", "handle": "rust"}).AssertFound()
	c.Travel(366 * 24 * time.Hour)
	// Another server's run, which holds the command's lock.
	running := cache.Lock("framework/command:13:halogen:prune", time.Hour)
	if held, err := running.Acquire(ctx); err != nil || !held {
		t.Fatalf("the prune's lock: held %v, %v", held, err)
	}
	c.Command("halogen:prune").AssertSuccessful().AssertOutputContains("The [halogen:prune] command is already running.")
	halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "tags", 1, func(e activitylog.Entry) bool { return e.Event == "updated" })
	if _, err := running.Release(ctx); err != nil {
		t.Fatal(err)
	}
	c.Command("halogen:prune").AssertSuccessful()
	halogentest.AssertActivityNotLogged(t, ctx, admin.Activity, "/admin", "tags", 1)
}

func TestTheActivityPageReadsPastItsFirstHundredEntries(t *testing.T) {
	c := tests.New(t)
	for range 130 {
		if err := admin.Activity.Record(c.Context(), activitylog.Entry{Panel: "/admin", Event: "indexed"}); err != nil {
			t.Fatal(err)
		}
	}
	chief := tests.As(t, c, models.RoleAdmin)

	var ids []string
	for number, size := range map[string]int{"1": 100, "2": 30} {
		page := chief.Get("/admin/forge/activity?per_page=100&page=" + number).AssertOK()
		rows := page.Prop[[]map[string]any]("records.data")
		if len(rows) != size {
			t.Fatalf("page %s has %d entries, not %d", number, len(rows), size)
		}
		for _, row := range rows {
			ids = append(ids, row["id"].(string))
		}
	}
	slices.Sort(ids)
	if distinct := len(slices.Compact(ids)); distinct != 130 {
		t.Errorf("the pages list %d of the 130 entries", distinct)
	}
}

func TestPublishingRecordsOnlyTheSuccessfulMembersOfTheBatch(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	editor := tests.As(t, c, models.RoleEditor)
	halogentest.CallBulkAction(editor.WithoutRedirects(), "/admin/forge/posts", "publish-selected", []any{"1", "2", "4", "12"}, nil).AssertFound()
	halogentest.AssertActivityNotLogged(t, ctx, admin.Activity, "/admin", "posts", 2)
	entry := halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", 4, func(e activitylog.Entry) bool {
		return e.Event == "publish-selected" && e.Batch != nil && *e.Batch != ""
	})
	halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", 12, func(e activitylog.Entry) bool { return e.Batch != nil && *e.Batch == *entry.Batch })
	editor.Get("/admin/forge/posts/4").AssertOK().AssertPropMissing("activityUrl").ReloadOnly("activity").AssertOK().
		AssertProp("activity.data.0.kind", "bulkAction").AssertProp("activity.data.0.batchSize", 2)
}

func TestActivityFollowsLiveSharedRecordsAcrossTitles(t *testing.T) {
	c := tests.New(t)
	chief := tests.As(t, c, models.RoleAdmin)
	chief.Get("/admin/forge/activity").AssertOK().AssertProp("records.data", []any{})
	chief.WithoutRedirects().PatchJSON("/admin/forge/meetups/1/agenda-items/3", map[string]any{
		"title": "Production observability", "starts_at": "20:30:00", "minutes": 20,
	}).AssertFound()
	chief.Get("/admin/anvil/activity?filter[resource][]=agenda-items&search=3").AssertOK().
		AssertProp("records.data.0.entry.changes.0.new", "Production observability").
		AssertPropMissing("records.data.0.entry.recordUrl")
}

func TestTheStaffHeaderOpensTheActorsHistory(t *testing.T) {
	c := tests.New(t)
	for _, role := range []models.Role{models.RoleAdmin, models.RoleViewer} {
		page := tests.As(t, c, role).Get("/admin/forge/staff/2").AssertOK()
		halogentest.AssertRecordActionHasURL(t, page, "activity", "http://example.com/admin/forge/activity?filter[user_id][]=2")
	}
	halogentest.AssertHeaderActionHidden(t, tests.As(t, c, models.RoleEditor).Get("/admin/forge/staff/2").AssertOK(), "activity")
}

func TestARefusedSaveLeavesNoHistoryOrIndexingJob(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	editor := tests.As(t, c, models.RoleEditor)
	queue := queuetest.New(c)
	editor.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Taken"}).AssertFound()
	editor.From("/admin/forge/posts/2/edit").PatchJSON("/admin/forge/posts/2", map[string]any{"title": "Taken"}).
		AssertFlash("toasts.0.title", `Another post already has the address "taken". Choose another title.`)
	halogentest.AssertActivityNotLogged(t, ctx, admin.Activity, "/admin", "posts", 2)
	queue.AssertNotPushed[admin.ReindexPost]()
}

func TestADeletedPostLeavesItsHistoryOnlyWithItsOwnTitle(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	chief := tests.As(t, c, models.RoleAdmin)
	chief.WithoutRedirects().PostJSON("/admin/forge/posts/5/actions/delete", map[string]any{}).AssertFound()
	halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", 5, func(e activitylog.Entry) bool {
		return e.Event == "deleted" && slices.ContainsFunc(e.Changes.V, func(change halogen.FieldChange) bool {
			return change.Field == "title" && string(change.Old) != "null" && string(change.New) == "null"
		})
	})
	const path = "/activity?filter[resource][]=posts&filter[event][]=deleted&search=5"
	chief.Get("/admin/forge"+path).AssertOK().AssertProp("records.data.0.entry.kind", "deleted").AssertPropMissing("records.data.0.entry.recordUrl")
	chief.Get("/admin/anvil"+path).AssertOK().AssertProp("records.data", []any{})
}
