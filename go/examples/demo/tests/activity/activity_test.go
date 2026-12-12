package activity

import (
	"slices"
	"strings"
	"testing"
	"time"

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
	as := halogentest.ActAsFirst[models.User](t, ctx, "role")
	chief := as(c.Client.NewBrowser(), "admin")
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
	viewer := as(c.Client.NewBrowser(), "viewer")
	hidden := viewer.Get(path).AssertOK().ReloadOnly("activity").AssertOK()
	if strings.Contains(hidden.Body, "1500000") || strings.Contains(hidden.Body, `"fee"`) {
		t.Fatal("the board saw the fee")
	}
	hidden.AssertProp("activity.data.0.changes.0.label", "Title").AssertProp("activity.data.0.changes.0.new", "The compiler handbook")
	job := halogentest.AssertActivityQueued(t, queue, func(j admin.ReindexPost) bool { return j.PostID == 2 && j.Actor == "1" && j.PublicationID == 1 })
	c.Attempt(job).AssertSucceeded()
	halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "posts", 2, func(e activitylog.Entry) bool { return e.Event == "reindexed" && e.Tenant != nil && *e.Tenant == "1" })
	as(c.Client.NewBrowser(), "editor").Get("/admin/forge/activity").AssertForbidden()
}

func TestAnActivityFilterAndPruneKeepOnlyTheMatchingEntries(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	as := halogentest.ActAsFirst[models.User](t, ctx, "role")
	chief := as(c.Client.NewBrowser(), "admin")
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

func TestPublishingRecordsOnlyTheSuccessfulMembersOfTheBatch(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(c.Client.NewBrowser(), "editor")
	halogentest.CallBulkAction(editor.WithoutRedirects(), "/admin/forge/posts", "publish-selected", []string{"1", "2", "4", "12"}, nil).AssertFound()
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
	chief := halogentest.ActAsFirst[models.User](t, c.Context(), "role")(c.Client.NewBrowser(), "admin")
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
	as := halogentest.ActAsFirst[models.User](t, c.Context(), "role")
	for _, role := range []string{"admin", "viewer"} {
		page := as(c.Client.NewBrowser(), role).Get("/admin/forge/staff/2").AssertOK()
		halogentest.AssertRecordActionURL(t, page, "", "activity", "http://example.com/admin/forge/activity?filter[user_id][]=2")
	}
	halogentest.AssertHeaderActionHidden(t, as(c.Client.NewBrowser(), "editor").Get("/admin/forge/staff/2").AssertOK(), "activity")
}

func TestARefusedSaveLeavesNoHistoryOrIndexingJob(t *testing.T) {
	c := tests.New(t)
	ctx := c.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(c.Client.NewBrowser(), "editor")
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
	chief := halogentest.ActAsFirst[models.User](t, ctx, "role")(c.Client.NewBrowser(), "admin")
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
