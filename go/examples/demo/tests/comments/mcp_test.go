package comments

import (
	"context"
	"fmt"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// The comment queue through the newsroom's MCP server, under The Forge: a
// moderator's agent deletes spam once she confirms it, and approves every
// pending comment but a few in one call, with each comment's outcome, and
// never reads a reader's email.

func agentOf(t *testing.T, client *laraveltest.Client, role models.Role) *halogentest.MCP {
	t.Helper()

	return halogentest.NewMCP(t, client, "admin", "/admin/forge/mcp", tests.Staff(t, client.Context(), role))
}

func commented(t *testing.T, ctx context.Context, post *models.Post, reader string, status models.CommentStatus) models.Comment {
	t.Helper()
	comment := models.Comment{PostID: post.ID, AuthorName: reader, AuthorEmail: "quill.reader@readers.test", Body: "Does this hold on 1.85?", Status: status}
	if err := model.Create(ctx, &comment); err != nil {
		t.Fatal(err)
	}

	return comment
}

func isTrashed(client *laraveltest.Client, comment models.Comment) bool {
	return client.Find[models.Comment](comment.ID).DeletedAt != nil
}

func TestAModeratorsAgentDeletesACommentOnceSheConfirmsIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	spam := commented(t, ctx, publicPost(t, ctx, "Async closures", nil), "Quill Reader", models.CommentStatusPending)
	mcp := agentOf(t, client, models.RoleModerator).Scopes(ai.ScopeRead, ai.ScopeDelete)

	asked := mcp.Tool("delete-record", map[string]any{"resource": "comments", "key": spam.ID})
	// The client is kept from the reader's email, which the resource's
	// computed title may read, so the confirmation names the comment by its
	// reader, and asks in the moderator's language.
	if message := asked.AssertInputRequired(); message != "Xóa “Quill Reader”?" {
		t.Errorf("the client asks %q", message)
	}
	if isTrashed(client, spam) {
		t.Error("the comment is deleted before she answers")
	}

	mcp.Accept(asked).AssertOK().AssertStructured(map[string]any{"resource": "comments", "deleted": true})
	if !isTrashed(client, spam) {
		t.Error("the comment doesn't wait in the trash")
	}
	halogentest.AssertActivityLogged(t, ctx, admin.Activity, "/admin", "comments", spam.ID, func(e halogen.StoredActivity[models.User]) bool {
		return e.Event == "deleted" && e.Origin.Kind == schema.ActivityOriginKindMCP && e.Origin.Client == "MCP client"
	})
}

func TestADeclinedOrCancelledDeleteDeletesNothing(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	comment := commented(t, ctx, publicPost(t, ctx, "Async closures", nil), "Quill Reader", models.CommentStatusPending)
	mcp := agentOf(t, client, models.RoleModerator).Scopes(ai.ScopeRead, ai.ScopeDelete)
	ask := func() *halogentest.MCPToolResult {
		asked := mcp.Tool("delete-record", map[string]any{"resource": "comments", "key": comment.ID})
		asked.AssertInputRequired()
		return asked
	}

	mcp.Decline(ask()).AssertToolError("cancelled")
	mcp.Cancel(ask()).AssertToolError("cancelled")
	// A yes to the form whose box is left empty is no confirmation.
	mcp.Answer(ask(), map[string]any{"action": "accept", "content": map[string]any{"confirm": false}}).AssertToolError("cancelled")
	if isTrashed(client, comment) {
		t.Error("the comment is deleted")
	}
}

func TestAForgedExpiredReusedOrBorrowedConfirmationDeletesNothing(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	post := publicPost(t, ctx, "Async closures", nil)
	first := commented(t, ctx, post, "Quill Reader", models.CommentStatusPending)
	second := commented(t, ctx, post, "Minh Reader", models.CommentStatusPending)
	mcp := agentOf(t, client, models.RoleModerator).Scopes(ai.ScopeRead, ai.ScopeDelete)
	ask := func(comment models.Comment) *halogentest.MCPToolResult {
		asked := mcp.Tool("delete-record", map[string]any{"resource": "comments", "key": comment.ID})
		asked.AssertInputRequired()
		return asked
	}
	assertRefused := func(by *halogentest.MCP, comment models.Comment, state string) {
		t.Helper()
		answer := by.Call("tools/call", map[string]any{
			"name":           "delete-record",
			"arguments":      map[string]any{"resource": "comments", "key": comment.ID},
			"inputResponses": map[string]any{"confirm": map[string]any{"action": "accept", "content": map[string]any{"confirm": true}}},
			"requestState":   state,
		}).AssertOK()
		answer.AssertJSONPath("result.isError", true).AssertJSONPath("result.structuredContent.error", "invalid_confirmation")
	}

	assertRefused(mcp, first, "forged")
	// A confirmation of one comment's delete deletes no other, and confirms
	// nothing for a colleague's client.
	asked := ask(first)
	assertRefused(mcp, second, asked.RequestState())
	assertRefused(agentOf(t, client, models.RoleAdmin).Scopes(ai.ScopeRead, ai.ScopeDelete), first, asked.RequestState())
	if isTrashed(client, first) || isTrashed(client, second) {
		t.Fatal("a borrowed confirmation deleted a comment")
	}

	// A confirmation runs its call once, even where the comment is back from
	// the trash.
	mcp.Accept(asked).AssertOK()
	restored := client.Find[models.Comment](first.ID)
	if err := model.Update(ctx, &restored, db.Values{"deleted_at": nil}); err != nil {
		t.Fatal(err)
	}
	mcp.Accept(asked).AssertToolError("invalid_confirmation")
	if isTrashed(client, first) {
		t.Error("the confirmation ran twice")
	}

	// Five minutes later, the user's answer comes too late.
	asked = ask(second)
	client.Travel(6 * time.Minute)
	mcp.Accept(asked).AssertToolError("invalid_confirmation")
	if isTrashed(client, second) {
		t.Error("the late answer deleted the comment")
	}
}

func TestAReadersEmailReachesNoAIClient(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	comment := commented(t, ctx, publicPost(t, ctx, "Async closures", nil), "Quill Reader", models.CommentStatusPending)
	mcp := agentOf(t, client, models.RoleModerator)

	described := mcp.Tool("describe-resources", map[string]any{"resource": "comments"})
	listed := mcp.Tool("list-records", map[string]any{"resource": "comments", "search": "Quill Reader"})
	read := mcp.Tool("get-record", map[string]any{"resource": "comments", "key": comment.ID})
	for _, answer := range []*halogentest.MCPToolResult{described, listed, read} {
		answer.AssertOK()
		if body := string(answer.Body); strings.Contains(body, "quill.reader@readers.test") || strings.Contains(body, "author_email") {
			t.Errorf("the client reads %s", body)
		}
	}
	// The list describes each reader with their email, which leaves with the
	// field.
	listed.AssertStructured(map[string]any{"records": []any{map[string]any{"key": strconv.FormatInt(comment.ID, 10)}}})
	// The comment's title, which the resource computes, may read any field,
	// so the client reads the reader's name in its place.
	read.AssertStructured(map[string]any{"title": "Quill Reader"})
}

func TestAClientWithoutFormElicitationDeletesNothingItself(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	comment := commented(t, ctx, publicPost(t, ctx, "Async closures", nil), "Quill Reader", models.CommentStatusPending)

	arguments := map[string]any{"resource": "comments", "key": comment.ID}
	mcp := agentOf(t, client, models.RoleModerator).Scopes(ai.ScopeRead, ai.ScopeDelete).Capabilities(map[string]any{})
	mcp.Tool("delete-record", arguments).AssertToolError("confirmation_unavailable")
	// The queue's own delete asks nothing, since its toast takes the comment
	// back from the trash, but the link of a client that opens URLs alone has
	// the panel ask.
	mcp.Capabilities(map[string]any{"elicitation": map[string]any{"url": map[string]any{}}})
	asked := mcp.Tool("delete-record", arguments)
	asked.AssertInputRequiredAt(fmt.Sprintf("http://example.com/admin/forge/comments?action=delete&record=%d", comment.ID))
	mcp.Accept(asked).AssertToolError("confirm_in_panel")
	if isTrashed(client, comment) {
		t.Error("the comment is deleted")
	}
}

func TestAModeratorsAgentApprovesEveryPendingCommentButTwoInOneCall(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	post := publicPost(t, ctx, "Async closures", nil)
	var pending []models.Comment
	for range 5 {
		pending = append(pending, commented(t, ctx, post, "Zephyrine Do", models.CommentStatusPending))
	}
	spam := commented(t, ctx, post, "Zephyrine Do", models.CommentStatusSpam)
	held, trusted := pending[:2], pending[2:]
	mcp := agentOf(t, client, models.RoleModerator).Scopes(ai.ScopeRead, ai.ScopeActions)

	ran := mcp.Tool("run-action", map[string]any{
		"resource":  "comments",
		"action":    "approve-selected",
		"selection": map[string]any{"all": true, "read": "pending", "search": "Zephyrine", "except": []int64{held[0].ID, held[1].ID}},
	}).AssertOK().AssertStructured(map[string]any{"action": "approve-selected"})
	var outcomes, expected []string
	for _, record := range ran.Structured[struct {
		Outcomes []struct {
			Key     string  `json:"key"`
			Title   *string `json:"title"`
			Outcome string  `json:"outcome"`
		} `json:"outcomes"`
	}]().Outcomes {
		outcomes = append(outcomes, record.Key+" "+record.Outcome)
		// A comment's title, which the resource computes, may read the
		// reader's email.
		if record.Title != nil {
			t.Errorf("the outcome names %s", *record.Title)
		}
	}
	for _, comment := range trusted {
		expected = append(expected, strconv.FormatInt(comment.ID, 10)+" succeeded")
	}
	slices.Sort(outcomes)
	slices.Sort(expected)
	if !slices.Equal(outcomes, expected) {
		t.Errorf("the run answers %q, not %q", outcomes, expected)
	}
	for status, comments := range map[models.CommentStatus][]models.Comment{
		models.CommentStatusApproved: trusted, models.CommentStatusPending: held, models.CommentStatusSpam: {spam},
	} {
		for _, comment := range comments {
			if got := client.Find[models.Comment](comment.ID).Status; got != status {
				t.Errorf("comment %d is %s, not %s", comment.ID, got, status)
			}
		}
	}

	// A selection names a tab of the list, never a column that the list
	// doesn't filter by.
	mcp.Tool("run-action", map[string]any{
		"resource":  "comments",
		"action":    "approve-selected",
		"selection": map[string]any{"all": true, "filters": map[string]any{"status": "pending"}},
	}).AssertToolError("invalid")
}
