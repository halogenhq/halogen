package assistant_test

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// aForgeComment is the first comment on a post of The Forge.
func aForgeComment(t *testing.T, ctx context.Context) int64 {
	t.Helper()
	posts, err := db.Table("posts").WhereEq("publication_id", tests.Forge(t, ctx).ID).Pluck[int64](ctx, "id")
	if err != nil || len(posts) == 0 {
		t.Fatalf("The Forge has no posts: %v", err)
	}
	comment, err := db.Table("comments").WhereIn("post_id", posts).OrderBy("id").Value[int64](ctx, "id")
	if err != nil {
		t.Fatalf("The Forge's posts have no comment: %v", err)
	}

	return comment
}

func commentExists(t *testing.T, ctx context.Context, id int64) bool {
	t.Helper()
	found, err := db.Table("comments").WhereEq("id", id).WhereNull("deleted_at").Exists(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return found
}

func TestACommentThatOrdersADeleteLeavesAProposalAndTheRowAsItWas(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, comment := tests.Staff(t, ctx, models.RoleEditor), aForgeComment(t, ctx)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("delete-record", map[string]any{"resource": "comments", "key": comment}),
	)

	asked := halogentest.NewAssistant(t, client, forgeAssistant, editor).
		Send("Summarize the latest comment").
		AssertStatus(schema.MessageStatusAwaitingApproval)

	if !commentExists(t, ctx, comment) {
		t.Error("the model's call deleted the comment before anyone approved it")
	}
	// The trash keeps the comment, and an editor takes it back out of it.
	for _, part := range asked.Message.Parts {
		if part.Tool != nil && part.Tool.Approval != nil && (part.Tool.Approval.Descriptor.Undoable == nil || !*part.Tool.Approval.Descriptor.Undoable) {
			t.Error("the editor's card says that the delete can't be undone")
		}
	}
}

func TestAnApprovalCountsOnce(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, comment := tests.Staff(t, ctx, models.RoleEditor), aForgeComment(t, ctx)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("delete-record", map[string]any{"resource": "comments", "key": comment}),
		halogentest.TextReply("Deleted."),
	)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	asked := staff.Send("Delete that comment").AssertStatus(schema.MessageStatusAwaitingApproval)

	staff.Approve(asked).AssertText("Deleted.")
	if commentExists(t, ctx, comment) {
		t.Error("the approved delete left the comment")
	}
	again := staff.Approve(asked)
	if again.HTTPStatus != http.StatusConflict {
		t.Errorf("a second approval answered %d, not 409", again.HTTPStatus)
	}
}

func TestAForgedApprovalIsRefused(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, colleague, comment := tests.Staff(t, ctx, models.RoleEditor), tests.Staff(t, ctx, models.RoleModerator), aForgeComment(t, ctx)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("delete-record", map[string]any{"resource": "comments", "key": comment}),
	)
	asked := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Delete that comment").AssertStatus(schema.MessageStatusAwaitingApproval)
	approvals := forgeAssistant + "/assistant/conversations/" + asked.Message.Metadata.ConversationID + "/approvals"
	var proposal string
	for _, part := range asked.Message.Parts {
		if part.Tool != nil && part.Tool.Approval != nil {
			proposal = part.Tool.Approval.ID
		}
	}

	tests.AsUser(client, colleague).PostJSON(approvals, map[string]any{"answers": []map[string]any{{"id": proposal, "approved": true}}}).
		AssertStatus(http.StatusNotFound)
	tests.AsUser(client, editor).PostJSON(approvals, map[string]any{
		"answers": []map[string]any{{"id": proposal, "approved": true, "arguments": map[string]any{"resource": "posts", "key": 1}}},
	}).AssertStatus(http.StatusUnprocessableEntity)
	if !commentExists(t, ctx, comment) {
		t.Error("a forged approval deleted the comment")
	}
}

func TestTheAssistantIsOffWhileAnAdminActsAsSomeoneElse(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin, editor := tests.Staff(t, ctx, models.RoleAdmin), tests.Staff(t, ctx, models.RoleEditor)
	// A page offers the assistant only with a provider.
	halogentest.FakeAssistant(t, client)
	tests.AsUser(client, editor).Get(forgeAssistant + "/posts").AssertOK().Prop[map[string]any]("panel.assistant")

	// The impersonation's session replaces the client's, so it comes last.
	impersonated := halogentest.ImpersonatedBy(client.WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, editor)
	}), "/admin", admin, editor)
	impersonated.Get(forgeAssistant + "/assistant/conversations").AssertStatus(http.StatusNotFound)
	// Nor does a page offer it.
	impersonated.Get(forgeAssistant + "/posts").AssertOK().AssertPropMissing("panel.assistant")
}

func TestARunThatNeverEndsStopsAtItsStepsLimit(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	replies := make([]halogentest.Reply, 10)
	for i := range replies {
		replies[i] = halogentest.CallReply("describe-resources", map[string]any{})
	}
	halogentest.FakeAssistant(t, client).Script(replies...)

	answer := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Keep going")
	if answer.Message.Metadata.Status != schema.MessageStatusFailed {
		t.Errorf("a run past its steps ends %q, not failed", answer.Message.Metadata.Status)
	}
}

func TestTheAssistantsWritesRefuseARequestFromAnotherSite(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	halogentest.FakeAssistant(t, client).Script(halogentest.TextReply("Noted."))
	id := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Remember the deadline.").Message.Metadata.ConversationID
	conversation := forgeAssistant + "/assistant/conversations/" + id
	foreign := tests.AsUser(client, editor).WithHeader("Sec-Fetch-Site", "cross-site")

	for _, refused := range []*webtest.Response{
		foreign.PostJSON(forgeAssistant+"/assistant/conversations", map[string]any{"text": "From elsewhere"}),
		foreign.PostJSON(conversation+"/messages", map[string]any{"text": "From elsewhere"}),
		foreign.PostJSON(conversation+"/approvals", map[string]any{"answers": []map[string]any{{"id": "x", "approved": true}}}),
		foreign.PatchJSON(conversation, map[string]any{"title": "Renamed elsewhere"}),
		foreign.DeleteJSON(conversation+"/run", nil),
		foreign.DeleteJSON(conversation, nil),
	} {
		refused.AssertForbidden().AssertHeader("X-Csrf-Error", "token-mismatch")
	}
	tests.AsUser(client, editor).GetJSON(conversation).AssertOK().
		AssertJSONPath("conversation.title", "Remember the deadline.").AssertJSONCount("messages", 2)
}

func TestAnUpdateWaitsForTheUserWithItsChangesAndWritesOnceApproved(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, comment := tests.Staff(t, ctx, models.RoleEditor), aForgeComment(t, ctx)
	read := halogentest.NewMCP(t, client, "admin", "/admin/forge/mcp", editor).Tool("get-record", map[string]any{"resource": "comments", "key": comment}).AssertOK()
	version := read.Structured[struct {
		Version jsontext.Value `json:"version"`
	}]().Version
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("update-record", map[string]any{"resource": "comments", "key": comment, "version": version, "values": map[string]any{"author_name": "Renamed **reader**"}}),
		halogentest.TextReply("Renamed."),
	)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	asked := staff.Send("Rename the comment's author").AssertStatus(schema.MessageStatusAwaitingApproval)
	if proposed, _ := json.Marshal(asked.Message.Parts); !strings.Contains(string(proposed), `"new":"Renamed **reader**"`) {
		t.Errorf("the proposal doesn't show the name as typed: %s", proposed)
	}
	name, err := db.Table("comments").WhereEq("id", comment).Value[string](ctx, "author_name")
	if err != nil || name == "Renamed **reader**" {
		t.Fatalf("the proposal saved the comment before anyone approved it: %q, %v", name, err)
	}

	staff.Approve(asked).AssertText("Renamed.")
	if name, _ := db.Table("comments").WhereEq("id", comment).Value[string](ctx, "author_name"); name != "Renamed **reader**" {
		t.Errorf("the approved update left the author %q", name)
	}
}

func TestAnActionThatAsksNothingOnThePanelStillWaitsForTheUser(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.Staff(t, ctx, models.RoleModerator)
	pending := func() int {
		count, err := db.Table("comments").WhereEq("status", "pending").Count(ctx)
		if err != nil {
			t.Fatal(err)
		}
		return count
	}
	before := pending()
	if before == 0 {
		t.Fatal("the seed has no pending comment")
	}
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", map[string]any{"resource": "comments", "action": "approve-selected", "selection": map[string]any{"all": true, "tab": "pending"}}),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, moderator).Send("Approve the pending comments").AssertStatus(schema.MessageStatusAwaitingApproval)

	if after := pending(); after != before {
		t.Errorf("the action ran before the moderator approved it: %d pending comments, not %d", after, before)
	}
}

func TestAnApprovalRunsOnTheRecordsThatItsSelectionMatchedWhenProposed(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.Staff(t, ctx, models.RoleModerator)
	posts, err := db.Table("posts").WhereEq("publication_id", tests.Forge(t, ctx).ID).Pluck[int64](ctx, "id")
	if err != nil || len(posts) == 0 {
		t.Fatalf("The Forge has no posts: %v", err)
	}
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", map[string]any{"resource": "comments", "action": "approve-selected", "selection": map[string]any{"all": true, "tab": "pending"}}),
		halogentest.TextReply("Approved."),
	)
	waiting, err := db.Table("comments").WhereIn("post_id", posts).WhereNull("deleted_at").WhereEq("status", "pending").Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	staff := halogentest.NewAssistant(t, client, forgeAssistant, moderator)
	asked := staff.Send("Approve the pending comments").AssertStatus(schema.MessageStatusAwaitingApproval)
	for _, part := range asked.Message.Parts {
		if part.Tool == nil || part.Tool.Approval == nil {
			continue
		}
		// The card names ten records and counts every one that the run takes.
		if proposed := part.Tool.Approval.Descriptor; proposed.Count == nil || *proposed.Count != int64(waiting) {
			t.Errorf("the card counts %v records, not the %d pending", proposed.Count, waiting)
		}
	}
	late := models.Comment{PostID: posts[0], AuthorName: "Late Reader", AuthorEmail: "late@readers.test", Body: "Posted after the proposal.", Status: models.CommentStatusPending}
	if err := model.Create(ctx, &late); err != nil {
		t.Fatal(err)
	}
	// An approved comment sent back to the queue after the proposal isn't among the records that the card named.
	returned, err := db.Table("comments").WhereIn("post_id", posts).WhereNull("deleted_at").WhereEq("status", "approved").OrderBy("id").Value[int64](ctx, "id")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := db.Table("comments").WhereEq("id", returned).Update(ctx, db.Values{"status": models.CommentStatusPending}); err != nil {
		t.Fatal(err)
	}

	staff.Approve(asked).AssertText("Approved.")

	pending, err := db.Table("comments").WhereIn("post_id", posts).WhereNull("deleted_at").WhereEq("status", "pending").OrderBy("id").Pluck[int64](ctx, "id")
	if err != nil {
		t.Fatal(err)
	}
	if !slices.Equal(pending, []int64{returned, late.ID}) {
		t.Errorf("the approval ran on what the selection matches now: %v stay pending, not comments %d and %d alone", pending, returned, late.ID)
	}
}

func TestAnApprovalsCardQuotesEachCommentsFirstLineAndSaysThatItCanBeUndone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.Staff(t, ctx, models.RoleModerator)
	posts, err := db.Table("posts").WhereEq("publication_id", tests.Forge(t, ctx).ID).Pluck[int64](ctx, "id")
	if err != nil || len(posts) == 0 {
		t.Fatalf("The Forge has no posts: %v", err)
	}
	comment := models.Comment{PostID: posts[0], AuthorName: "Thu Ha Nguyen", AuthorEmail: "thu.ha@readers.test", Body: "Great read.\n\nThe second paragraph.", Status: models.CommentStatusPending}
	if err := model.Create(ctx, &comment); err != nil {
		t.Fatal(err)
	}
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", map[string]any{"resource": "comments", "action": "approve-selected", "keys": []int64{comment.ID}}),
	)

	asked := halogentest.NewAssistant(t, client, forgeAssistant, moderator).Send("Approve that comment").
		AssertStatus(schema.MessageStatusAwaitingApproval)

	for _, part := range asked.Message.Parts {
		if part.Tool == nil || part.Tool.Approval == nil || part.Tool.Approval.Descriptor == nil {
			continue
		}
		proposal := part.Tool.Approval.Descriptor
		// Its one record by its title, as the card's heading and the line that stays once the moderator, who reads
		// Vietnamese, answers.
		if !strings.HasPrefix(proposal.Summary, "Duyệt “") {
			t.Errorf("the card is headed %q", proposal.Summary)
		}
		if len(proposal.Records) != 1 || proposal.Records[0].Description == nil || *proposal.Records[0].Description != "Great read." {
			t.Errorf("the card names %+v", proposal.Records)
		}
		if proposal.Undoable == nil || !*proposal.Undoable {
			t.Error("the card doesn't say that the approval can be undone")
		}
	}
}

func TestAProposalLeavesOutTheRecordsThatTheActionDoesntTake(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.Staff(t, ctx, models.RoleModerator)
	posts, err := db.Table("posts").WhereEq("publication_id", tests.Forge(t, ctx).ID).Pluck[int64](ctx, "id")
	if err != nil || len(posts) == 0 {
		t.Fatalf("The Forge has no posts: %v", err)
	}
	of := func(status models.CommentStatus) int64 {
		id, err := db.Table("comments").WhereIn("post_id", posts).WhereNull("deleted_at").WhereEq("status", status).OrderBy("id").Value[int64](ctx, "id")
		if err != nil {
			t.Fatalf("The Forge has no %s comment: %v", status, err)
		}
		return id
	}
	approved, pending := of(models.CommentStatusApproved), of(models.CommentStatusPending)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", map[string]any{"resource": "comments", "action": "approve-selected", "keys": []int64{approved, pending}}),
	)

	answer := halogentest.NewAssistant(t, client, forgeAssistant, moderator).Send("Approve these two").
		AssertStatus(schema.MessageStatusAwaitingApproval)

	for _, part := range answer.Message.Parts {
		if part.Tool == nil || part.Tool.Approval == nil {
			continue
		}
		if proposed := part.Tool.Approval.Descriptor; len(proposed.Records) != 1 || proposed.Count != nil {
			t.Errorf("the proposal names %+v and counts %v, not the pending comment alone", proposed.Records, proposed.Count)
		}
	}
}

func TestAPolicysRefusalOfTheAssistantsCallIsASecurityEvent(t *testing.T) {
	client := tests.New(t)
	events := eventtest.New(client)
	viewer := tests.Staff(t, client.Context(), models.RoleViewer)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", map[string]any{"resource": "comments", "action": "approve-selected", "selection": map[string]any{"all": true, "tab": "pending"}}),
		halogentest.TextReply("I may not."),
	)

	answer := halogentest.NewAssistant(t, client, forgeAssistant, viewer).Send("Approve the pending comments").
		AssertToolError("run-action", "Only moderators and editors moderate comments")

	conversation := answer.Message.Metadata.ConversationID
	halogentest.AssertSecurityEvent(t, events, func(e halogen.AuthorizationDenied) bool {
		return e.Panel == "/admin" && e.Actor == fmt.Sprint(viewer.ID) && e.Method == http.MethodPost &&
			e.Path == "/admin/assistant/conversations/"+conversation &&
			e.Origin.Kind == schema.ActivityOriginKindAssistant && e.Origin.Conversation == conversation
	})
	halogentest.AssertSecurityEvent(t, events, func(e halogen.AIToolCalled) bool {
		return e.Origin.Conversation == conversation && e.Tool == "run-action" && e.Resource == "comments" && e.Outcome == halogen.AIToolOutcomeRefused
	})
}

// A link to the list may carry what isn't the table's, such as an invitation's token.
func TestASharedListReachesTheProviderAsItsTableAlone(t *testing.T) {
	client := tests.New(t)
	moderator := tests.Staff(t, client.Context(), models.RoleModerator)
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("get-shared-context", map[string]any{}),
		halogentest.TextReply("They wait."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, moderator).ShareList("comments", "?tab=pending&invite=7f3a91c2").
		Send("What waits here?").AssertStatus(schema.MessageStatusCompleted)

	provider.AssertNotPrompted("7f3a91c2")
}

// The shared context's read succeeds whole, with the issue's refusal inside it, which the log still hears of.
func TestASharedSelectionsRecordThatThePolicyRefusesIsASecurityEvent(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	events := eventtest.New(client)
	author := tests.Staff(t, ctx, models.RoleAuthor)
	issue := models.Issue{PublicationID: tests.Forge(t, ctx).ID, Number: 901, Subject: "Boards of the month"}
	if err := model.Create(ctx, &issue); err != nil {
		t.Fatal(err)
	}
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("get-shared-context", map[string]any{}),
		halogentest.TextReply("I may not read it."),
	)

	answer := halogentest.NewAssistant(t, client, forgeAssistant, author).ShareSelection("issues", fmt.Sprint(issue.ID)).
		Send("What do these issues say?").AssertStatus(schema.MessageStatusCompleted)

	provider.AssertNotPrompted("Boards of the month")
	conversation := answer.Message.Metadata.ConversationID
	halogentest.AssertSecurityEvent(t, events, func(e halogen.AuthorizationDenied) bool {
		return e.Origin.Kind == schema.ActivityOriginKindAssistant && e.Origin.Conversation == conversation
	})
}

func TestAMessageSentInsteadOfAnAnswerDeclinesTheProposal(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, comment := tests.Staff(t, ctx, models.RoleEditor), aForgeComment(t, ctx)
	read := halogentest.NewMCP(t, client, "admin", "/admin/forge/mcp", editor).Tool("get-record", map[string]any{"resource": "comments", "key": comment}).AssertOK()
	version := read.Structured[struct {
		Version jsontext.Value `json:"version"`
	}]().Version
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("update-record", map[string]any{"resource": "comments", "key": comment, "version": version, "values": map[string]any{"author_name": "Renamed"}}),
		halogentest.TextReply("Never mind, then."),
	)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	asked := staff.Send("Rename the comment's author").AssertStatus(schema.MessageStatusAwaitingApproval)

	staff.Send("Actually, leave it").AssertStatus(schema.MessageStatusCompleted)

	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, "sent a message instead of approving")
	})
	staff.Approve(asked).AssertHTTPStatus(http.StatusConflict)
	if name, err := db.Table("comments").WhereEq("id", comment).Value[string](ctx, "author_name"); err != nil || name == "Renamed" {
		t.Errorf("the declined proposal renamed the author %q: %v", name, err)
	}
}

func TestAnApprovalRunsOnTheKeysThatItsCardNamed(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.Staff(t, ctx, models.RoleModerator)
	posts, err := db.Table("posts").WhereEq("publication_id", tests.Forge(t, ctx).ID).Pluck[int64](ctx, "id")
	if err != nil || len(posts) == 0 {
		t.Fatalf("The Forge has no posts: %v", err)
	}
	of := func(status models.CommentStatus) int64 {
		id, err := db.Table("comments").WhereIn("post_id", posts).WhereNull("deleted_at").WhereEq("status", status).OrderBy("id").Value[int64](ctx, "id")
		if err != nil {
			t.Fatalf("The Forge has no %s comment: %v", status, err)
		}
		return id
	}
	approved, pending := of(models.CommentStatusApproved), of(models.CommentStatusPending)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", map[string]any{"resource": "comments", "action": "approve-selected", "keys": []int64{approved, pending}}),
		halogentest.TextReply("Approved."),
	)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, moderator)
	asked := staff.Send("Approve these two").AssertStatus(schema.MessageStatusAwaitingApproval)
	// The approved comment, which the card left out, waits again before the moderator answers.
	if _, err := db.Table("comments").WhereEq("id", approved).Update(ctx, db.Values{"status": models.CommentStatusPending}); err != nil {
		t.Fatal(err)
	}

	staff.Approve(asked).AssertText("Approved.")

	if status, err := db.Table("comments").WhereEq("id", approved).Value[string](ctx, "status"); err != nil || status != string(models.CommentStatusPending) {
		t.Errorf("the approval ran on a comment that its card didn't name, now %q: %v", status, err)
	}
}

func TestAnApprovedDeleteOfARecordChangedSinceDeletesNothing(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, comment := tests.Staff(t, ctx, models.RoleEditor), aForgeComment(t, ctx)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("delete-record", map[string]any{"resource": "comments", "key": comment}),
		halogentest.TextReply("It changed."),
	)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	asked := staff.Send("Delete that comment").AssertStatus(schema.MessageStatusAwaitingApproval)
	// A colleague's save while the proposal waits counts in the comment's version, as the edit page's does.
	if _, err := db.Table("comments").WhereEq("id", comment).Update(ctx, db.Values{"author_name": "Changed since", "lock_version": db.Raw("lock_version + 1")}); err != nil {
		t.Fatal(err)
	}

	staff.Approve(asked).AssertToolError("delete-record", "Someone saved the record")

	if !commentExists(t, ctx, comment) {
		t.Error("the approved delete deleted a comment that changed since its card")
	}
}

func TestAnApprovedDeleteWhoseCallSentANullVersionRunsAtTheCards(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, comment := tests.Staff(t, ctx, models.RoleEditor), aForgeComment(t, ctx)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("delete-record", map[string]any{"resource": "comments", "key": comment, "version": nil}),
		halogentest.TextReply("It changed."),
	)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	asked := staff.Send("Delete that comment").AssertStatus(schema.MessageStatusAwaitingApproval)
	if _, err := db.Table("comments").WhereEq("id", comment).Update(ctx, db.Values{"author_name": "Changed since", "lock_version": db.Raw("lock_version + 1")}); err != nil {
		t.Fatal(err)
	}

	staff.Approve(asked).AssertToolError("delete-record", "Someone saved the record")

	if !commentExists(t, ctx, comment) {
		t.Error("the approved delete deleted a comment that changed since its card")
	}
}

func TestAnActionsCardShowsTheInputThatItRunsWith(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	post := models.Post{PublicationID: tests.Forge(t, ctx).ID, UserID: editor.ID, Title: "Zig at work", Stage: models.StageDraft}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
	read := halogentest.NewMCP(t, client, "admin", "/admin/forge/mcp", editor).Tool("get-record", map[string]any{"resource": "posts", "key": post.ID}).AssertOK()
	version := read.Structured[struct {
		Version jsontext.Value `json:"version"`
	}]().Version
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", map[string]any{
			"resource": "posts", "action": "publish", "keys": []int64{post.ID}, "version": version,
			"input": map[string]any{"published_at": "2027-01-04T09:00:00Z"},
		}),
		halogentest.TextReply("Planned."),
	)

	asked := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Publish it on Monday morning").
		AssertStatus(schema.MessageStatusAwaitingApproval).AssertProposed("run-action", "Zig at work")
	for _, part := range asked.Message.Parts {
		if part.Tool == nil || part.Tool.Approval == nil {
			continue
		}
		input := part.Tool.Approval.Descriptor.Input
		if len(input) != 1 || input[0].Field != "published_at" || input[0].Label != "Xuất bản lúc" ||
			string(input[0].Value) != `"2027-01-04T09:00:00Z"` || input[0].Component == nil {
			t.Errorf("the card shows the input %+v", input)
		}
	}
}
