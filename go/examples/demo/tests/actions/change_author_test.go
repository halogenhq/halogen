package actions

import (
	"context"
	"math"
	"strconv"
	"testing"

	"go.laravel.com/eventtest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// staffNamed returns the seeded staff member named name.
func staffNamed(t *testing.T, ctx context.Context, name string) models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("name", name).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return user
}

// postOf returns a post of The Forge's that user writes.
func postOf(t *testing.T, ctx context.Context, user models.User) models.Post {
	t.Helper()
	post, err := model.Query[models.Post]().WhereEq("user_id", user.ID).WhereEq("publication_id", 1).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return post
}

func TestChangingTheAuthorWritesItAndDispatchesActionRan(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	events := eventtest.New(client)
	author := staffNamed(t, ctx, "An Pham")
	post := postOf(t, ctx, staffNamed(t, ctx, "Bao Le"))
	record := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)

	page := halogentest.CallAction(editor.From("/admin/forge/posts"), record, "change-author", map[string]any{"user_id": author.ID})
	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Author changed.")
	if changed := postWithID(t, ctx, post.ID); changed.UserID != author.ID {
		t.Fatalf("the post's author is %d, not %d", changed.UserID, author.ID)
	}
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool {
		return e.Action == "change-author" && e.Key == strconv.FormatInt(post.ID, 10)
	})
}

func TestHandingAPostToTheWriterWhoHasItHalts(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	events := eventtest.New(client)
	author := staffNamed(t, ctx, "An Pham")
	post := postOf(t, ctx, author)

	page := halogentest.CallAction(editor.From("/admin/forge/posts"), "/admin/forge/posts/"+strconv.FormatInt(post.ID, 10), "change-author", map[string]any{"user_id": author.ID})
	halogentest.AssertActionHalted(t, page)
	halogentest.AssertNotified(t, page, schema.StatusDanger, "An Pham already writes this post.")
	events.AssertNotDispatched[halogen.ActionRan]()
}

func TestTheSelectSendsTheUsersKeyAsText(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	author := staffNamed(t, ctx, "An Pham")
	post := postOf(t, ctx, staffNamed(t, ctx, "Bao Le"))

	halogentest.CallAction(editor.WithoutRedirects(), "/admin/forge/posts/"+strconv.FormatInt(post.ID, 10), "change-author", map[string]any{"user_id": strconv.FormatInt(author.ID, 10)}).
		AssertFound()
	if changed := postWithID(t, ctx, post.ID); changed.UserID != author.ID {
		t.Fatalf("the post's author is %d, not %d", changed.UserID, author.ID)
	}
}

func TestTheNewAuthorIsOneThePostFormsAuthorSelectOffers(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	events := eventtest.New(client)
	writer := staffNamed(t, ctx, "Bao Le")
	post := postOf(t, ctx, writer)
	record := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)

	halogentest.CallAction(editor.WithoutRedirects(), record, "change-author", map[string]any{"user_id": int64(math.MaxInt64)}).
		AssertUnprocessable().
		AssertInvalidMessage("user_id", "The selected new author is invalid.")
	halogentest.CallAction(editor.WithoutRedirects(), record, "change-author", map[string]any{}).
		AssertUnprocessable().
		AssertInvalid("user_id")
	if changed := postWithID(t, ctx, post.ID); changed.UserID != writer.ID {
		t.Fatalf("an invalid run handed the post to %d", changed.UserID)
	}
	events.AssertNotDispatched[halogen.ActionRan]()
}

func TestOnlyAnEditorHandsAPostOver(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := staffNamed(t, ctx, "An Pham")
	mine := postOf(t, ctx, author)
	browser := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author")

	halogentest.CallAction(browser.WithoutRedirects(), "/admin/forge/posts/"+strconv.FormatInt(mine.ID, 10), "change-author", map[string]any{"user_id": staffNamed(t, ctx, "Bao Le").ID}).
		AssertForbidden()
	if changed := postWithID(t, ctx, mine.ID); changed.UserID != author.ID {
		t.Fatalf("an author handed their post to %d", changed.UserID)
	}
}

func TestChangeAuthorOpensOnThePostsCurrentAuthor(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	author := staffNamed(t, ctx, "An Pham")
	post := postOf(t, ctx, author)

	modal := halogentest.ActionModal(t, editor, "/admin/forge/posts", "change-author", strconv.FormatInt(post.ID, 10))
	if got := string(modal.Fill["user_id"]); got != strconv.FormatInt(author.ID, 10) {
		t.Fatalf("the modal opens on the author %s, not %d", got, author.ID)
	}
	if got := string(modal.OptionLabels["user_id"]); got != `"An Pham"` {
		t.Fatalf("the modal labels the author %s, not An Pham", got)
	}
}
