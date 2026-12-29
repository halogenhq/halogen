package staff

import (
	"context"
	"math"
	"strconv"
	"testing"

	"go.laravel.com/eventtest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func staffNamed(t *testing.T, ctx context.Context, name string) models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("name", name).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return user
}

func postOf(t *testing.T, ctx context.Context, user models.User) models.Post {
	t.Helper()
	post, err := model.Query[models.Post]().WhereEq("user_id", user.ID).WhereEq("publication_id", 1).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return post
}

func TestTheNewAuthorIsOneThePostFormsAuthorSelectOffers(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	events := eventtest.New(client)
	writer := staffNamed(t, ctx, "Bao Le")
	post := postOf(t, ctx, writer)
	record := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)

	halogentest.CallAction(editor.WithoutRedirects(), record, "change-author", map[string]any{"user_id": int64(math.MaxInt64)}).
		AssertUnprocessable().
		AssertInvalidMessage("user_id", "Tác giả mới đã chọn không hợp lệ.")
	halogentest.CallAction(editor.WithoutRedirects(), record, "change-author", map[string]any{}).
		AssertUnprocessable().
		AssertInvalid("user_id")
	if changed := client.Find[models.Post](post.ID); changed.UserID != writer.ID {
		t.Fatalf("an invalid run handed the post to %d", changed.UserID)
	}
	events.AssertNotDispatched[halogen.ActionRan]()
}
