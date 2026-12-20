package comments

import (
	"encoding/base64"
	"net/url"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestTheQueuePagesInBothDirectionsAndMergesByRouteKey(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	first := moderator.Get(queue + "?tab=pending").AssertOK()
	halogentest.ReadList(t, first).AssertCountTableRecords(10)
	first.AssertProp("resource.table.infiniteScroll", true)
	page := first.Prop[schema.CursorPaginator]("records")
	if page.NextCursor == nil || page.PrevCursor != nil {
		t.Fatal("expected only a next cursor")
	}
	// The order may compare a value that the list masks, so its cursor tells none.
	told, err := base64.RawURLEncoding.DecodeString(*page.NextCursor)
	if err != nil || strings.Contains(string(told), "created_at") {
		t.Errorf("the cursor tells its record's values: %s, %v", told, err)
	}
	if page.NextPageURL == nil || !strings.HasSuffix(*page.NextPageURL, "cursor="+*page.NextCursor) {
		t.Errorf("the next page's URL doesn't carry its cursor %s", *page.NextCursor)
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
	moderator := tests.As(t, client, models.RoleModerator)
	first := moderator.Get(queue + "?tab=pending").AssertOK()
	cursor := first.Prop[string]("records.next_cursor")
	moderator.Get(queue+"?row=2&row=1&cursor="+url.QueryEscape(cursor)).AssertOK().ReloadOnly("records", "recordVersions").AssertOK().AssertProp("records.data.0.id", 1).AssertPropMissing("records.data.1")
	moderator.Get("/admin/anvil/comments?row=1").AssertOK().ReloadOnly("records", "recordVersions").AssertOK().AssertPropMissing("records.data.0")
	viewer := tests.As(t, client, models.RoleViewer)
	halogentest.UpdateColumn(viewer.WithoutRedirects(), queue+"/1", "status", "approved", nil).AssertForbidden()
	halogentest.UpdateColumn(tests.As(t, client, models.RoleModerator).WithoutRedirects(), queue+"/1", "status", "unknown", nil).AssertUnprocessable().AssertInvalid("status")
}

func TestSpamShowsTintedInTheQueue(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	rows := moderator.Get("/admin/forge/comments?tab=spam").AssertOK().Prop[[]map[string]any]("records.data")
	if len(rows) == 0 {
		t.Fatal("the spam tab lists no comment")
	}
	for _, row := range rows {
		if row[schema.RecordColor] != "danger" {
			t.Errorf("the spam comment %v is tinted %v", row["id"], row[schema.RecordColor])
		}
	}
	pending := moderator.Get("/admin/forge/comments?tab=pending").AssertOK().Prop[[]map[string]any]("records.data")
	if len(pending) == 0 || pending[0][schema.RecordColor] != nil {
		t.Errorf("a pending comment is tinted %v", pending)
	}
}
