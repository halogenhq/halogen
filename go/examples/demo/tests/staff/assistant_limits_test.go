package staff_test

import (
	"net/http"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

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
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	halogentest.FakeAssistant(t, client).Script(halogentest.TextReply("Noted.").Usage(600_000, 400_000))
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	staff.Send("Remember the deadline.").AssertStatus(schema.MessageStatusCompleted)
	// A deleted conversation keeps what its steps spent.
	staff.RequestTo(http.MethodDelete, "/"+staff.Conversation(), nil).AssertNoContent()

	if over := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("And another thing"); over.HTTPStatus != http.StatusTooManyRequests {
		t.Errorf("a message past the day's budget answered %d, not 429", over.HTTPStatus)
	}
}

func TestAStoppedAnswerStillCountsAgainstTheBudget(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	provider := halogentest.FakeAssistant(t, client)
	provider.Script(halogentest.TextReply("Still thinking.").Usage(600_000, 400_000).Held())
	t.Cleanup(provider.Release)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	answered := make(chan *halogentest.AssistantAnswer, 1)
	go func() { answered <- staff.Send("Read every post") }()
	id := runningConversation(t, client, editor)
	halogentest.NewAssistant(t, client, forgeAssistant, editor).InConversation(id).Stop().AssertNoContent()
	<-answered

	if over := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("And another thing"); over.HTTPStatus != http.StatusTooManyRequests {
		t.Errorf("a message past the budget that a stopped answer spent answered %d, not 429", over.HTTPStatus)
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

// runningConversation is the ID of user's conversation once its answer runs. It reads the row, since a request waits
// for the app's background work, which holds the run.
func runningConversation(t *testing.T, client *laraveltest.Client, user *models.User) string {
	t.Helper()
	ctx := db.Concurrent(client.Context())
	for deadline := time.Now().Add(10 * time.Second); time.Now().Before(deadline); time.Sleep(50 * time.Millisecond) {
		running, err := db.Table("halogen_conversations").WhereEq("user_id", user.ID).WhereNotNull("running_message_id").Pluck[string](ctx, "id")
		if err != nil {
			t.Fatal(err)
		}
		if len(running) > 0 {
			return running[0]
		}
	}
	t.Fatal("the run never started")

	return ""
}

// A run that waits for its provider learns of a stop from its row each second, not from the provider's next word.
func TestAStopEndsARunThatWaitsForItsProvider(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	provider := halogentest.FakeAssistant(t, client).Script(halogentest.TextReply("Still thinking.").Held())
	t.Cleanup(provider.Release)
	answered := make(chan *halogentest.AssistantAnswer, 1)
	go func() { answered <- halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Think it over") }()
	conversation := runningConversation(t, client, editor)
	halogentest.NewAssistant(t, client, forgeAssistant, editor).InConversation(conversation).Stop().AssertNoContent()

	select {
	case answer := <-answered:
		if answer.HTTPStatus != http.StatusOK {
			t.Errorf("the stopped run's stream answered %d", answer.HTTPStatus)
		}
	case <-time.After(10 * time.Second):
		t.Fatal("the run kept waiting for its provider after the stop")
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
