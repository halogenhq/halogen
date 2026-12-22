package comments

import (
	"encoding/json/v2"
	"fmt"
	"net/url"
	"reflect"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin/widgets"
	"demo/models"
	"demo/tests"
)

// A moderator reads a comment whole in Approve's modal before showing it on
// the website, which the row cuts short, from the queue or from the
// dashboards' pending comments, whose rows offer the queue's actions.

func TestApproveShowsTheWholeCommentAndWhenItWasPosted(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	comment := client.Find[models.Comment](1)

	modal := halogentest.ActionModal(t, moderator, queue, "approve", "1")
	if modal.Heading == nil || *modal.Heading != "Duyệt bình luận của "+comment.AuthorName+"?" {
		t.Errorf("the modal's heading is %v", modal.Heading)
	}
	if modal.Content == nil {
		t.Fatalf("the modal shows no content: %+v", modal)
	}
	var body string
	if err := json.Unmarshal(modal.Content.Values["body"], &body); err != nil || body != comment.Body {
		t.Errorf("the modal's comment is %s: %v", modal.Content.Values["body"], err)
	}
	if _, ok := modal.Content.Values["created_at"]; !ok {
		t.Errorf("the modal doesn't say when the comment was posted: %v", modal.Content.Values)
	}
}

// A post's thread badges each comment's status as the queue words it, in
// the reader's language and the status's color.
func TestAPostsCommentsBadgeTheirStatusInTheReadersLanguage(t *testing.T) {
	client := tests.New(t)
	comment := client.Find[models.Comment](1)
	page := fmt.Sprintf("/admin/forge/posts/%d/comments", comment.PostID)
	const status = "relationManager:comments.resource.table.columns.2."
	tests.As(t, client, models.RoleModerator).Get(page).AssertOK().
		AssertProp(status+"name", "status").
		AssertProp(status+"labels.0.label", "Đang chờ").
		AssertProp(status+"colors.0.color", "warning")
	tests.As(t, client, models.RoleAdmin).Get(page).AssertOK().AssertProp(status+"labels.0.label", "Pending")
}

func TestTheDashboardsPendingCommentsOfferTheQueuesActions(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)

	pending := halogentest.TableWidgetData[widgets.PendingComments](t, moderator.Get("/admin/forge/audience").AssertOK())
	if tab := pending.Query.Tab; pending.Resource.Slug != "comments" || tab == nil || *tab != "pending" {
		t.Errorf("the widget lists %s on the tab %v", pending.Resource.Slug, tab)
	}
	encoded, err := json.Marshal(pending.Records)
	if err != nil {
		t.Fatal(err)
	}
	var records struct {
		Data []struct {
			ID     int64                `json:"id"`
			Status models.CommentStatus `json:"status"`
		} `json:"data"`
	}
	if err := json.Unmarshal(encoded, &records, json.RejectUnknownMembers(false)); err != nil {
		t.Fatal(err)
	}
	rows := records.Data
	if len(rows) == 0 {
		t.Fatal("the widget lists no pending comment")
	}
	for _, row := range rows {
		if row.Status != models.CommentStatusPending {
			t.Errorf("the widget lists the %s comment %d", row.Status, row.ID)
		}
	}
	if len(pending.RecordActions) == 0 {
		t.Error("the widget's rows offer no action")
	}
	// Its footer counts the 40 pending comments that the seed holds, those past
	// its first page too, which scrolls on rather than numbering pages.
	if summaries := pending.Summaries; summaries == nil || summaries.Page != nil || summaryCount(summaries.All, "body") != 40 {
		t.Errorf("the widget sums its comments up as %+v", summaries)
	}
}

func TestTheDashboardsPendingCommentsTurnTheirPagesByCursor(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	first := halogentest.TableWidgetData[widgets.PendingComments](t, moderator.Get("/admin/forge/audience").AssertOK()).Records.Cursor
	if first == nil || first.NextCursor == nil || first.PrevCursor != nil {
		t.Fatalf("the widget's first page is %+v", first)
	}

	// The cursor is the widget's own, beside the dashboard's other tables.
	turn := func(cursor string) *schema.CursorPaginator {
		t.Helper()
		query := url.Values{"pending-comments[cursor]": {cursor}}
		page := moderator.Get("/admin/forge/audience?" + query.Encode()).AssertOK()

		return halogentest.TableWidgetData[widgets.PendingComments](t, page).Records.Cursor
	}
	second := turn(*first.NextCursor)
	if second == nil || second.PrevCursor == nil || len(second.Data) == 0 {
		t.Fatalf("the widget's second page is %+v", second)
	}
	seen := map[string]bool{}
	for _, row := range first.Data {
		seen[string(row["id"])] = true
	}
	for _, row := range second.Data {
		if seen[string(row["id"])] {
			t.Errorf("the second page repeats the comment %s", row["id"])
		}
	}
	if back := turn(*second.PrevCursor); back == nil || !reflect.DeepEqual(back.Data, first.Data) {
		t.Error("the previous cursor doesn't lead back to the first page")
	}
}

func TestApproveAndMarkAsSpamLeadEachRowOfTheQueue(t *testing.T) {
	client := tests.New(t)
	tests.As(t, client, models.RoleModerator).Get(queue).AssertOK().
		AssertProp("resource.table.recordActionsPosition", "beforeColumns").
		AssertProp("resource.table.columns.4.visibleFrom", "5xl")
}

// summaryCount is the count of column's records in all, or -1 without one.
func summaryCount(all schema.Nullable[schema.ColumnSummaries], column string) int64 {
	summaries, ok := all.Value()
	if !ok || summaries[column].Count == nil {
		return -1
	}

	return *summaries[column].Count
}
