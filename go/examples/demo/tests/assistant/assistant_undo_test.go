package assistant_test

import (
	"context"
	"encoding/json/v2"
	"net/http"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// loadedRuns are the summaries of the runs in the conversation, as a reload reads them.
func loadedRuns(t *testing.T, staff *halogentest.Assistant) []schema.ToolSummary {
	t.Helper()
	var shown schema.ConversationMessages
	if err := json.Unmarshal([]byte(staff.Show().AssertOK().Body), &shown); err != nil {
		t.Fatal(err)
	}
	var runs []schema.ToolSummary
	for _, message := range shown.Messages {
		for _, part := range message.Parts {
			if part.Tool != nil && part.Tool.ToolName == "run-action" && part.Tool.Output != nil && part.Tool.Output.Summary != nil {
				runs = append(runs, *part.Tool.Output.Summary)
			}
		}
	}

	return runs
}

// undoOffered is the address of the one Undo that the conversation offers.
func undoOffered(t *testing.T, staff *halogentest.Assistant) string {
	t.Helper()
	runs := loadedRuns(t, staff)
	if len(runs) != 1 || runs[0].Undo == nil || runs[0].Notification == nil {
		t.Fatalf("the conversation offers no Undo: %+v", runs)
	}
	for _, offered := range runs[0].Notification.Actions {
		if offered.Name == runs[0].Undo.Action && offered.RunURL != nil {
			return *offered.RunURL
		}
	}
	t.Fatalf("no action undoes the run: %+v", runs[0])

	return ""
}

func assertUndone(t *testing.T, staff *halogentest.Assistant, want schema.UndoneRun) {
	t.Helper()
	runs := loadedRuns(t, staff)
	if len(runs) != 1 || runs[0].Undone == nil || *runs[0].Undone != want || runs[0].Undo != nil {
		t.Errorf("the conversation holds %+v, not a run undone as %+v", runs, want)
	}
}

func approvesFirstComment(replies ...halogentest.Reply) []halogentest.Reply {
	call := halogentest.CallReply("run-action", map[string]any{"resource": "comments", "action": "approve-selected", "keys": []int{1}})

	return append([]halogentest.Reply{call}, replies...)
}

const undidNote = "The user undid these calls"

func TestTheModelReadsOfAnUndoWithTheNextMessageAndTheUserDoesnt(t *testing.T) {
	client := tests.New(t)
	moderator := tests.Staff(t, client.Context(), models.RoleModerator)
	provider := halogentest.FakeAssistant(t, client).Script(approvesFirstComment(
		halogentest.TextReply("Approved."), halogentest.TextReply("It's pending again."), halogentest.TextReply("Still pending."),
	)...)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, moderator)
	staff.Approve(staff.Send("Approve the first comment")).AssertText("Approved.")

	tests.AsUser(client, moderator).From(forgeAssistant).WithoutRedirects().PostJSON(undoOffered(t, staff), map[string]any{}).AssertFound()
	assertUndone(t, staff, schema.UndoneRun{Restored: 1})
	provider.AssertNotPrompted(undidNote)

	staff.Send("Is it approved?").AssertText("It's pending again.")
	staff.Send("And at present?").AssertText("Still pending.")

	sent := provider.Sent()
	for _, step := range sent[len(sent)-2:] {
		encoded, err := json.Marshal(step.Messages)
		if err != nil {
			t.Fatal(err)
		}
		if noted := strings.Count(string(encoded), undidNote); noted != 1 {
			t.Errorf("the model reads of the undo %d times", noted)
		}
	}
	if body := staff.Show().Body; strings.Contains(body, undidNote) {
		t.Error("the user reads the panel's note in the conversation")
	}
}

// The run that an approval resumes writes the answer's row whole, with what it knew of its calls.
func TestAnUndoTakenBeforeTheAnswerGoesOnStaysMarked(t *testing.T) {
	client := tests.New(t)
	moderator := tests.Staff(t, client.Context(), models.RoleModerator)
	halogentest.FakeAssistant(t, client).Script(approvesFirstComment(
		halogentest.CallReply("run-action", map[string]any{"resource": "comments", "action": "approve-selected", "selection": map[string]any{"all": true, "read": "pending"}}),
		halogentest.TextReply("Approved the rest."),
	)...)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, moderator)
	asked := staff.Approve(staff.Send("Approve the first comment, then the rest")).AssertStatus(schema.MessageStatusAwaitingApproval)

	tests.AsUser(client, moderator).From(forgeAssistant).WithoutRedirects().PostJSON(undoOffered(t, staff), map[string]any{}).AssertFound()
	staff.Approve(asked).AssertText("Approved the rest.")

	runs := loadedRuns(t, staff)
	if len(runs) != 2 || runs[0].Undone == nil || runs[0].Undo != nil || runs[1].Undone != nil || runs[1].Undo == nil {
		t.Errorf("the conversation holds %+v, not the first run alone as undone", runs)
	}
}

func TestAnUndoOfADeletedConversationsRunStillPutsTheRecordBack(t *testing.T) {
	client := tests.New(t)
	moderator := tests.Staff(t, client.Context(), models.RoleModerator)
	halogentest.FakeAssistant(t, client).Script(approvesFirstComment(halogentest.TextReply("Approved."))...)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, moderator)
	staff.Approve(staff.Send("Approve the first comment")).AssertText("Approved.")
	undo := undoOffered(t, staff)
	staff.RequestTo(http.MethodDelete, "/"+staff.Conversation(), nil).AssertNoContent()

	tests.AsUser(client, moderator).From(forgeAssistant).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()

	if status := client.Find[models.Comment](1).Status; status != models.CommentStatusPending {
		t.Errorf("the undo left the comment %s", status)
	}
	staff.Show().AssertNotFound()
}

type shelve struct{}

func (shelve) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d
}

func (shelve) Authorize(context.Context, *models.User, *models.Post) error { return nil }

func (shelve) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) (*action.Result, error) {
	return action.Success("Shelved.").Undo[unshelve](), model.Update(ctx, post, db.Values{"title": "Shelved"})
}

type unshelve struct{}

func (unshelve) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d
}

func (unshelve) Authorize(context.Context, *models.User, *models.Post) error { return nil }

func (unshelve) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) (*action.Result, error) {
	return action.Success("Back."), model.Update(ctx, post, db.Values{"title": "Back"})
}

// No action of The Forge names the one that reverses it, so a desk of the test's own does.
func TestTheRunOfTheActionThatReversesAnotherMarksTheAssistantsCall(t *testing.T) {
	shelves := panels.NewResource[models.Post]().Slug("shelves").
		Policy(Policy[models.Post]{
			ViewAny: policies.ViewAnyPosts, View: policies.ViewPost, Create: policies.CreatePost, Update: policies.UpdatePost, Delete: policies.DeletePost,
		}).
		AI(func(*models.Post) *ai.Access { return ai.NewReadAccess().Action[shelve]() }).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		RecordActions(action.NewRecordAction(shelve{}), action.NewRecordAction(unshelve{}))
	client := desk(t, shelves)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", map[string]any{"resource": "shelves", "action": "shelve", "keys": []int{1}}),
		halogentest.TextReply("Shelved."),
	)
	staff := halogentest.NewAssistant(t, client, "/desk", editor)
	staff.Approve(staff.Send("Shelve the first post")).AssertText("Shelved.")
	undo := undoOffered(t, staff)

	// The token marks the call for its own record alone.
	tests.AsUser(client, editor).From("/desk").WithoutRedirects().PostJSON(strings.Replace(undo, "/shelves/1/", "/shelves/2/", 1), map[string]any{}).AssertFound()
	if runs := loadedRuns(t, staff); runs[0].Undone != nil {
		t.Errorf("a run on another record marks the call: %+v", runs[0])
	}
	tests.AsUser(client, editor).From("/desk").WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	assertUndone(t, staff, schema.UndoneRun{Restored: 1})
}

func TestAConversationOffersNoUndoWhoseTimePassed(t *testing.T) {
	client := tests.New(t)
	moderator := tests.Staff(t, client.Context(), models.RoleModerator)
	halogentest.FakeAssistant(t, client).Script(approvesFirstComment(halogentest.TextReply("Approved."))...)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, moderator)
	staff.Approve(staff.Send("Approve the first comment")).AssertText("Approved.")
	undoOffered(t, staff)

	client.Travel(10*time.Minute + time.Second)

	if runs := loadedRuns(t, staff); len(runs) != 1 || runs[0].Undo != nil || runs[0].Undone != nil || runs[0].Notification != nil {
		t.Errorf("the conversation still offers the Undo: %+v", runs)
	}
}
