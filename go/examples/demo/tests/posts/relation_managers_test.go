package posts

import (
	"fmt"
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

func TestATagTypedOnAPostThatTheTitleHasIsTheOneItTakes(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "admin")
	editor.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{"title": "Retagged", "stage": "draft"}).AssertFound()
	post := stored(t, ctx, "Retagged")
	key := tagKeys(t, ctx)
	before, err := model.Query[models.Tag]().Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	tags := halogentest.NewRelationManager("/admin/forge/posts/"+strconv.FormatInt(post.ID, 10), "tags")
	events := eventtest.New(client)

	// The manager's CreateFunc finds the tag by its handle, and the post
	// takes it.
	tags.Store(editor.WithoutRedirects(), map[string]any{"name": "Rust lang", "handle": "Rust"}).AssertFound()
	halogentest.AssertNotified(t, tags.Page(editor), schema.StatusSuccess, "Created.")
	assertTags(t, ctx, &post, "Rust")
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordCreated) bool {
		return e.Resource == "tags" && fmt.Sprint(e.Key) == key["Rust"]
	})
	// Typed again by its name, the tag that the post has stays one link.
	tags.Store(editor.WithoutRedirects(), map[string]any{"name": "Rust", "handle": "rustlang"}).AssertFound()
	assertTags(t, ctx, &post, "Rust")
	// A tag that the title hasn't is created and attached.
	tags.Store(editor.WithoutRedirects(), map[string]any{"name": "Zig", "handle": "zig"}).AssertFound()
	assertTags(t, ctx, &post, "Rust", "Zig")
	if after, err := model.Query[models.Tag]().Count(ctx); err != nil || after != before+1 {
		t.Errorf("the tags went from %d to %d, %v", before, after, err)
	}

	// The Tags list's own create keeps the model's insert, which refuses a
	// taken handle.
	editor.PostJSON("/admin/forge/tags", map[string]any{"name": "Rust again", "handle": "rust"}).
		AssertUnprocessable().
		AssertInvalid("handle")
}
