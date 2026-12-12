package comments

import (
	"net/url"
	"reflect"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

const queue = "/admin/forge/comments"

func TestTheQueuePagesInBothDirectionsAndMergesByRouteKey(t *testing.T) {
	client := tests.New(t)
	moderator := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "moderator")
	first := moderator.Get(queue + "?tab=pending").AssertOK()
	halogentest.AssertCountTableRecords(t, first, 10)
	first.AssertProp("resource.table.infiniteScroll", true)
	page := first.Prop[schema.CursorPaginator]("records")
	if page.NextCursor == nil || page.PrevCursor != nil {
		t.Fatal("expected only a next cursor")
	}
	second := moderator.Get(queue+"?tab=pending&cursor="+url.QueryEscape(*page.NextCursor)).AssertOK().ReloadOnly("records", "recordVersions", "can", "groups").AssertOK()
	next := second.Prop[schema.CursorPaginator]("records")
	if next.PrevCursor == nil || next.NextCursor == nil {
		t.Fatal("expected cursors on both sides")
	}
	second.AssertJSONPath("scrollProps.records.pageName", "cursor").AssertJSONPath("scrollProps.records.nextPage", *next.NextCursor).
		AssertJSONPath("scrollProps.records.previousPage", *next.PrevCursor).AssertJSONPath("matchPropsOn.0", "records.data.id")
	seen := map[string]bool{}
	for _, record := range page.Data {
		seen[string(record["id"])] = true
	}
	for _, record := range next.Data {
		if seen[string(record["id"])] {
			t.Fatalf("second page repeats comment %s", record["id"])
		}
	}
	previous := moderator.Get(queue + "?tab=pending&cursor=" + url.QueryEscape(*next.PrevCursor)).AssertOK().Prop[schema.CursorPaginator]("records")
	if previous.PrevCursor != nil || !reflect.DeepEqual(page.Data, previous.Data) {
		t.Error("the previous cursor didn't recover the first page in order")
	}
}

func TestOnlyTheWrittenRowReloadsWithinItsTitle(t *testing.T) {
	client := tests.New(t)
	as := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	moderator := as(client.Client.NewBrowser(), "moderator")
	first := moderator.Get(queue + "?tab=pending").AssertOK()
	cursor := first.Prop[string]("records.next_cursor")
	moderator.Get(queue+"?row=2&row=1&cursor="+url.QueryEscape(cursor)).AssertOK().ReloadOnly("records", "recordVersions").AssertOK().AssertProp("records.data.0.id", 1).AssertPropMissing("records.data.1")
	moderator.Get("/admin/anvil/comments?row=1").AssertOK().ReloadOnly("records", "recordVersions").AssertOK().AssertPropMissing("records.data.0")
	viewer := as(client.Client.NewBrowser(), "viewer")
	halogentest.UpdateColumn(viewer.WithoutRedirects(), queue+"/1", "status", "approved", nil).AssertForbidden()
	halogentest.UpdateColumn(as(client.Client.NewBrowser(), "moderator").WithoutRedirects(), queue+"/1", "status", "unknown", nil).AssertUnprocessable().AssertInvalid("status")
}
