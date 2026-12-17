package staff_test

import (
	"net/http"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestAnApprovedWriteWhoseRecordChangedSinceFailsAndChangesNothing(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, comment := tests.Staff(t, ctx, models.RoleEditor), aForgeComment(t, ctx)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("delete-record", map[string]any{"resource": "comments", "key": comment}),
		halogentest.TextReply("I couldn't."),
	)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	asked := staff.Send("Delete that comment").AssertStatus(schema.MessageStatusAwaitingApproval)
	if _, err := db.Table("comments").WhereEq("id", comment).Update(ctx, db.Values{"deleted_at": time.Now()}); err != nil {
		t.Fatal(err)
	}

	staff.Approve(asked).AssertToolError("delete-record", "")
}

func TestAConversationIsItsPlacesAlone(t *testing.T) {
	client := tests.New(t)
	admin := tests.Staff(t, client.Context(), models.RoleAdmin)
	halogentest.FakeAssistant(t, client).Script(halogentest.TextReply("Noted."))
	answer := halogentest.NewAssistant(t, client, forgeAssistant, admin).Send("Remember the deadline.")
	id := answer.Message.Metadata.ConversationID

	tests.AsUser(client, admin).Get("/admin/anvil/assistant/conversations/" + id).AssertStatus(http.StatusNotFound)
	tests.AsUser(client, admin).Get("/admin/anvil/assistant/conversations").AssertOK().AssertJSONMissing("data.0")
	tests.AsUser(client, admin).Get(forgeAssistant + "/assistant/conversations/" + id).AssertOK()
}

func TestAUserSendsTenMessagesAMinuteAtMost(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	replies := make([]halogentest.Reply, 10)
	for i := range replies {
		replies[i] = halogentest.TextReply("Noted.")
	}
	provider := halogentest.FakeAssistant(t, client).Script(replies...)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	for range 10 {
		staff.Send("Once more").AssertText("Noted.")
	}

	if over := staff.Send("Once more"); over.HTTPStatus != http.StatusTooManyRequests {
		t.Errorf("the eleventh message answered %d, not 429", over.HTTPStatus)
	}
	provider.AssertSent(func(assistant.StepRequest) bool { return true })
}

func TestASpentBudgetRefusesTheNextMessageUntilTomorrow(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	halogentest.FakeAssistant(t, client).Script(halogentest.TextReply("Noted."))
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	answer := staff.Send("Remember the deadline.")
	if _, err := db.Table("halogen_conversation_messages").WhereEq("conversation_id", answer.Message.Metadata.ConversationID).
		Update(ctx, db.Values{"input_tokens": 1_000_000}); err != nil {
		t.Fatal(err)
	}

	if over := staff.Send("And another thing"); over.HTTPStatus != http.StatusTooManyRequests {
		t.Errorf("a message past the day's budget answered %d, not 429", over.HTTPStatus)
	}
}

func TestSuggestionsWithoutASharedFormAreAToolErrorAndTheRunEnds(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("suggest-edits", map[string]any{"suggestions": []any{map[string]any{"field": "title", "value": "Better"}}}),
		halogentest.TextReply("There's no form."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Improve the title").
		AssertToolError("suggest-edits", "The message shares no form").
		AssertText("There's no form.").
		AssertStatus(schema.MessageStatusCompleted)
}

func TestAStepMakesEightCallsAndTheModelReadsThatTheNinthIsTooMany(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	calls := make([]halogentest.Call, 9)
	for i := range calls {
		calls[i] = halogentest.Call{Tool: "list-records", Input: map[string]any{"resource": "posts"}}
	}
	provider := halogentest.FakeAssistant(t, client).Script(halogentest.CallsReply(calls...), halogentest.TextReply("Enough."))

	answer := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Look everywhere").
		AssertStatus(schema.MessageStatusCompleted)

	shown := 0
	for _, part := range answer.Message.Parts {
		if part.Tool != nil {
			shown++
		}
	}
	if shown != 8 {
		t.Errorf("the user sees %d calls, not the 8 that ran", shown)
	}
	provider.AssertSent(func(step assistant.StepRequest) bool { return halogentest.StepContains(step, "8 calls at most") })
}

// The fake provider numbers each step's calls from 0 again: the panel names each call itself, and gives the provider
// its own IDs back.
func TestAProvidersRepeatedIDsNameNoCallOfThePanel(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, comment := tests.Staff(t, ctx, models.RoleEditor), aForgeComment(t, ctx)
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallsReply(
			halogentest.Call{Tool: "list-records", Input: map[string]any{"resource": "comments"}},
			halogentest.Call{Tool: "get-record", Input: map[string]any{"resource": "comments", "key": comment}},
		),
		halogentest.CallReply("delete-record", map[string]any{"resource": "comments", "key": comment}),
		halogentest.CallReply("drop-tables", map[string]any{}),
		halogentest.CallReply("list-records", "comments"),
		halogentest.TextReply("Done."),
	)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	asked := staff.Send("Clear out that comment").AssertStatus(schema.MessageStatusAwaitingApproval)

	done := staff.Approve(asked).
		AssertStatus(schema.MessageStatusCompleted).
		AssertToolCalled("delete-record").
		AssertToolError("list-records", "must be a JSON object").
		AssertText("Done.")

	var named []string
	for _, part := range done.Message.Parts {
		if part.Tool != nil {
			named = append(named, part.Tool.ToolCallID)
		}
	}
	if want := []string{"call-1-0", "call-1-1", "call-1-2", "call-1-3", "call-1-4"}; !slices.Equal(named, want) {
		t.Errorf("the panel named the calls %q, not %q", named, want)
	}
	for _, call := range named {
		staff.RequestTo(http.MethodGet, "/"+staff.Conversation()+"/calls/"+call, nil).AssertOK()
	}
	staff.RequestTo(http.MethodGet, "/"+staff.Conversation()+"/calls/call_0", nil).AssertStatus(http.StatusNotFound)

	sent := provider.Sent()
	var ids []string
	var last, refused string
	for _, message := range sent[len(sent)-1].Messages {
		for _, part := range message.Content {
			switch part := part.(type) {
			case assistant.ToolCall:
				ids, last = append(ids, part.ID), string(part.Arguments)
			case assistant.ToolResult:
				if part.Name == "drop-tables" {
					refused = part.Output
				}
			}
		}
	}
	if want := []string{"call_0", "call_1", "call_0", "call_0", "call_0"}; !slices.Equal(ids, want) {
		t.Errorf("the provider read its calls as %q, not its own %q", ids, want)
	}
	if last != "{}" {
		t.Errorf("arguments that aren't an object went back as %s, not {}", last)
	}
	if !strings.Contains(refused, "not_found") {
		t.Errorf("an unknown tool answered %s, not not_found", refused)
	}
}

// An approval goes on from the answer's steps, so that approving doesn't give the model ten more.
func TestAnApprovalKeepsTheStepsThatTheAnswerTook(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, comment := tests.Staff(t, ctx, models.RoleEditor), aForgeComment(t, ctx)
	replies := make([]halogentest.Reply, 0, 10)
	for range 9 {
		replies = append(replies, halogentest.CallReply("describe-resources", map[string]any{}))
	}
	replies = append(replies, halogentest.CallReply("delete-record", map[string]any{"resource": "comments", "key": comment}))
	provider := halogentest.FakeAssistant(t, client).Script(replies...)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	asked := staff.Send("Look around, then delete that comment").AssertStatus(schema.MessageStatusAwaitingApproval)

	staff.Approve(asked).AssertToolCalled("delete-record").AssertStatus(schema.MessageStatusFailed)

	if sent := provider.Sent(); len(sent) != 10 {
		t.Errorf("the approved answer called the model %d times, past its ten steps", len(sent))
	}
}
