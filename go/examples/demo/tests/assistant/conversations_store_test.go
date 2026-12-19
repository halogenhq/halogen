package assistant_test

import (
	"encoding/json/jsontext"
	"strconv"
	"testing"
	"time"

	"go.laravel.com/db"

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
	opened := map[string]string{}
	for _, place := range []string{"/admin", "/admin/1", "/desk"} {
		conversation, err := admin.Conversations.Open(ctx, editor, place, "Hello", parts)
		if err != nil {
			t.Fatal(err)
		}
		if _, err := db.Table("halogen_conversations").WhereEq("id", conversation.ConversationID).Update(ctx, db.Values{"last_message_at": old}); err != nil {
			t.Fatal(err)
		}
		opened[place] = conversation.ConversationID
	}

	pruned, err := admin.Conversations.Prune(ctx, "/admin", true, time.Now().Add(-24*time.Hour))
	if err != nil || pruned < 2 {
		t.Fatalf("the prune deleted %d conversations: %v", pruned, err)
	}

	left, err := db.Table("halogen_conversations").WhereIn("id", []string{opened["/admin"], opened["/admin/1"], opened["/desk"]}).Pluck[string](ctx, "id")
	if err != nil || len(left) != 1 || left[0] != opened["/desk"] {
		t.Errorf("the prune left %v of another panel's and its own: %v", left, err)
	}
}
