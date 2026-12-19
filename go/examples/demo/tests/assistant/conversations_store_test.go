package assistant_test

import (
	"encoding/json/jsontext"
	"maps"
	"slices"
	"strconv"
	"testing"
	"time"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/assistant"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func TestAConversationsMessagesAreItsLastOnesInTheirOrder(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := strconv.FormatInt(tests.Staff(t, ctx, models.RoleEditor).ID, 10)
	opened, err := admin.Conversations.Open(ctx, editor, "/admin", "Hello", jsontext.Value(`[{"type":"text","text":"Hello","state":"done"}]`))
	if err != nil {
		t.Fatal(err)
	}

	last, err := admin.Conversations.Messages(ctx, opened.ConversationID, 1)
	if err != nil || len(last) != 1 || last[0].ID != opened.AnswerID {
		t.Errorf("the last message is %+v, not the answer: %v", last, err)
	}
	both, err := admin.Conversations.Messages(ctx, opened.ConversationID, 1_000)
	if err != nil || len(both) != 2 || both[0].ID != opened.MessageID || both[1].ID != opened.AnswerID {
		t.Errorf("the messages are %+v, not the question and its answer: %v", both, err)
	}
}

func TestAPruneDeletesItsOwnPanelsOldConversationsAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := strconv.FormatInt(tests.Staff(t, ctx, models.RoleEditor).ID, 10)
	parts := jsontext.Value(`[{"type":"text","text":"Hello","state":"done"}]`)
	old := time.Now().Add(-48 * time.Hour)
	// A panel at /admin/desk keeps its conversations, and its tenants', in the table of the one at /admin.
	places := []string{"/admin", "/admin/1", "/admin/desk", "/admin/desk/1", "/desk"}
	opened := map[string]string{}
	for _, place := range places {
		conversation, err := admin.Conversations.Open(ctx, editor, place, "Hello", parts)
		if err != nil {
			t.Fatal(err)
		}
		if _, err := db.Table("halogen_conversations").WhereEq("id", conversation.ConversationID).Update(ctx, db.Values{"last_message_at": old}); err != nil {
			t.Fatal(err)
		}
		opened[conversation.ConversationID] = place
	}

	pruned, err := admin.Conversations.Prune(ctx, "/admin", true, []string{"/admin/desk"}, time.Now().Add(-24*time.Hour))
	if err != nil || pruned < 2 {
		t.Fatalf("the prune deleted %d conversations: %v", pruned, err)
	}

	left, err := db.Table("halogen_conversations").WhereIn("id", slices.Collect(maps.Keys(opened))).Pluck[string](ctx, "panel")
	slices.Sort(left)
	if want := []string{"/admin/desk", "/admin/desk/1", "/desk"}; err != nil || !slices.Equal(left, want) {
		t.Errorf("the prune left %v, not the conversations of the other panels %v: %v", left, want, err)
	}
}

func TestAnApprovalReadBeforeItsAnswerWentOnToOtherProposalsResumesNothing(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := strconv.FormatInt(tests.Staff(t, ctx, models.RoleEditor).ID, 10)
	opened, err := admin.Conversations.Open(ctx, editor, "/admin", "Hello", jsontext.Value(`[{"type":"text","text":"Hello","state":"done"}]`))
	if err != nil {
		t.Fatal(err)
	}
	waits := func(proposal string) assistant.StoredMessage {
		t.Helper()
		steps := jsontext.Value(`{"proposals":[{"id":"` + proposal + `"}]}`)
		if ended, err := admin.Conversations.End(ctx, opened.ConversationID, opened.AnswerID, "awaitingApproval", assistant.Written{Parts: jsontext.Value(`[]`), Steps: steps}); err != nil || !ended {
			t.Fatalf("the answer didn't wait: %v", err)
		}
		waiting, found, err := admin.Conversations.Message(ctx, opened.ConversationID, opened.AnswerID)
		if err != nil || !found {
			t.Fatalf("the answer is gone: %v", err)
		}
		return waiting
	}
	first := waits("first")
	if resumed, err := admin.Conversations.Resume(ctx, opened.ConversationID, first); err != nil || !resumed {
		t.Fatalf("the first approval resumed nothing: %v", err)
	}
	// Its run wrote, then the model proposed again.
	second := waits("second")

	// A second request had read the answer as it first waited.
	if resumed, err := admin.Conversations.Resume(ctx, opened.ConversationID, first); err != nil || resumed {
		t.Errorf("the delayed approval resumed the answer again: %v", err)
	}
	if resumed, err := admin.Conversations.Resume(ctx, opened.ConversationID, second); err != nil || !resumed {
		t.Errorf("the second round's approval resumed nothing: %v", err)
	}
}
