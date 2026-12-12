package comments

import (
	"encoding/json/v2"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/admin/widgets"
	"demo/models"
	"demo/tests"
)

// A moderator reads a comment whole in Approve's modal before showing it on
// the website, which the row cuts short, from the queue or from the
// dashboards' pending comments, whose rows offer the queue's actions.

func TestApproveShowsTheWholeCommentAndWhenItWasPosted(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "moderator")
	comment, err := model.Find[models.Comment](ctx, 1)
	if err != nil {
		t.Fatal(err)
	}

	modal := halogentest.ActionModal(t, moderator, queue, "approve", "1")
	if modal.Heading == nil || *modal.Heading != "Approve "+comment.AuthorName+"'s comment?" {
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

func TestTheDashboardsPendingCommentsOfferTheQueuesActions(t *testing.T) {
	client := tests.New(t)
	moderator := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "moderator")

	pending := halogentest.TableWidgetData[widgets.PendingComments](t, moderator.Get("/admin/forge/audience").AssertOK())
	if tab := pending.Query.Filters["tab"]; pending.Resource.Slug != "comments" || tab.Value != "pending" {
		t.Errorf("the widget lists %s on the tab %+v", pending.Resource.Slug, tab)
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
}
