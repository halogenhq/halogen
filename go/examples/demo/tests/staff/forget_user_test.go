package staff

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"slices"
	"testing"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"

	"demo/models"
	"demo/tests"
)

const (
	messages = "halogen_discussion_messages"
	views    = "saved_views"
	entries  = "activity_log"
)

func keepOfEach(t *testing.T, ctx context.Context, user *models.User, mentions string) string {
	t.Helper()
	now := date.Now(ctx)
	message := str.ULID()
	rows := map[string]db.Values{
		messages: {
			"id": message, "panel": "/admin", "context_type": "posts", "context_key": "2", "user_id": user.ID,
			"body": "Call me on 555-0142.", "mentions": db.NewJSON(jsontext.Value(mentions)), "created_at": now,
		},
		views: {
			"id": str.ULID(), "panel": "/admin", "resource": "posts", "user_id": user.ID, "name": "Mine",
			"state": db.NewJSON(jsontext.Value(`{"query":""}`)), "shared": false, "is_default": false, "created_at": now, "updated_at": now,
		},
		entries: {
			"id": str.ULID(), "panel": "/admin", "resource": "posts", "record_key": "2", "user_id": user.ID,
			"event": "updated", "changes": db.NewJSON(jsontext.Value(`[]`)), "created_at": now,
		},
	}
	for table, row := range rows {
		if err := db.Table(table).Insert(ctx, row); err != nil {
			t.Fatal(table, err)
		}
	}

	return message
}

func TestAColleagueIsErasedFromWhatThePanelKeepsAndTheOthersStay(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	leaver, colleague := tests.Staff(t, ctx, models.RoleEditor), tests.Staff(t, ctx, models.RoleAuthor)
	theirs := keepOfEach(t, ctx, leaver, fmt.Sprintf("[%d]", colleague.ID))
	others := keepOfEach(t, ctx, colleague, fmt.Sprintf("[%d,%d]", colleague.ID, leaver.ID))

	client.Command(fmt.Sprintf("halogen:forget-user %d", leaver.ID)).AssertSuccessful()

	client.AssertDatabaseHas(messages, db.Values{"id": theirs, "user_id": nil, "body": ""})
	client.AssertDatabaseHas(messages, db.Values{"id": others, "user_id": colleague.ID, "body": "Call me on 555-0142."})
	kept, err := db.Table(messages).WhereEq("id", others).Pluck[db.JSON[[]int64]](ctx, "mentions")
	if err != nil || len(kept) != 1 || !slices.Equal(kept[0].V, []int64{colleague.ID}) {
		t.Fatalf("the message still mentions %v: %v", kept, err)
	}
	for _, table := range []string{views, entries} {
		client.AssertDatabaseMissing(table, db.Values{"user_id": leaver.ID})
		client.AssertDatabaseHas(table, db.Values{"user_id": colleague.ID})
	}
	client.AssertDatabaseHas("users", db.Values{"id": leaver.ID})

	forgotten, err := halogen.ForgetUser[models.User](ctx, leaver.AuthIdentifier())
	if err != nil {
		t.Fatal(err)
	}
	for _, store := range forgotten {
		if store.Rows != 0 || store.IsSkipped {
			t.Errorf("a second call still finds %+v", store)
		}
	}
}

func TestAnIDThatIsNoUsersKeyErasesNothing(t *testing.T) {
	client := tests.New(t)
	client.Command("halogen:forget-user leaver@example.com").AssertFailed()
}
