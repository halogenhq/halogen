package assistant_test

import (
	"encoding/json/v2"
	"net/http"
	"os"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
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

// A request that the provider takes as too large meets the same answer again, so the user hears why rather than to try again.
func TestARequestTooLargeForTheModelSaysSo(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	halogentest.FakeAssistant(t, client).Script(halogentest.RefusalReply(http.StatusRequestEntityTooLarge, "Request too large for the model"))

	// The editor reads Vietnamese, from Halogen's catalog.
	catalog, err := os.ReadFile("../../../../../packages/core/lang/vi.json")
	if err != nil {
		t.Fatal(err)
	}
	var vietnamese map[string]string
	if err := json.Unmarshal(catalog, &vietnamese); err != nil {
		t.Fatal(err)
	}

	halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("How many comments wait for review?").
		AssertFailed(vietnamese["assistant.errors.too_large"])
}

// A provider's ask to wait, as on a rate limit, shows in the stream before the answer.
func TestAWaitForTheProviderShowsInTheStream(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	halogentest.FakeAssistant(t, client).Script(halogentest.TextReply("The desk is clear.").Waited(1500 * time.Millisecond))

	halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Is the desk clear?").
		AssertWaited(2).
		AssertText("The desk is clear.")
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
	id := runningConversation(t, client, editor, provider)
	halogentest.NewAssistant(t, client, forgeAssistant, editor).InConversation(id).Stop().AssertNoContent()
	<-answered

	if over := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("And another thing"); over.HTTPStatus != http.StatusTooManyRequests {
		t.Errorf("a message past the budget that a stopped answer spent answered %d, not 429", over.HTTPStatus)
	}
}

// A provider such as OpenAI counts a step's tokens at its end alone, so a step stopped before it counts what it sent
// and wrote.
func TestAStoppedAnswerWhoseProviderCountedNothingYetCountsWhatItSentAndWrote(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	provider := halogentest.FakeAssistant(t, client)
	provider.Script(halogentest.TextReply("Let me write it all out").Held())
	t.Cleanup(provider.Release)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	answered := make(chan *halogentest.AssistantAnswer, 1)
	go func() { answered <- staff.Send("Write it all") }()
	id := runningConversation(t, client, editor, provider)
	halogentest.NewAssistant(t, client, forgeAssistant, editor).InConversation(id).Stop().AssertNoContent()
	<-answered

	spent, err := db.Table("halogen_conversation_tokens").WhereEq("user_id", editor.ID).Sum[int64](ctx, "tokens")
	if err != nil {
		t.Fatal(err)
	}
	if written := int64(len("Let me write it all out")); spent <= written {
		t.Errorf("the stopped step spent %d tokens, not what it sent beside the %d bytes that it wrote", spent, written)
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

// runningConversation is the ID of user's conversation once its answer's step reached provider. It reads the row,
// since a request waits for the app's background work, which holds the run.
func runningConversation(t *testing.T, client *laraveltest.Client, user *models.User, provider *halogentest.AssistantFake) string {
	t.Helper()
	ctx := db.Concurrent(client.Context())
	for deadline := time.Now().Add(10 * time.Second); time.Now().Before(deadline); time.Sleep(50 * time.Millisecond) {
		if len(provider.Sent()) == 0 {
			continue
		}
		running, err := db.Table("halogen_conversations").WhereEq("user_id", user.ID).WhereNotNull("running_message_id").Pluck[string](ctx, "id")
		if err != nil {
			t.Fatal(err)
		}
		if len(running) > 0 {
			return running[0]
		}
	}
	t.Fatal("the run never reached its provider")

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
	conversation := runningConversation(t, client, editor, provider)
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

func TestAReadThatPanicsFailsItsCallAlone(t *testing.T) {
	client := tests.Granting(t, func(_ *models.User, ability halogen.PolicyAbility) *bool {
		if ability.Name == "PostPolicy::view" {
			panic("no byline")
		}
		return nil
	})
	editor := tests.Hire(t, client.Context(), models.RoleEditor, "lan.pham@theforge.example")
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("get-record", map[string]any{"resource": "posts", "key": "1"}),
		halogentest.TextReply("The post didn't open."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Open the first post.").
		AssertToolError("get-record", "The tool failed.").
		AssertText("The post didn't open.")
}
