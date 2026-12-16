package posts

import (
	"context"
	"fmt"
	"strconv"
	"testing"
	"time"

	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/bootstrap"
	"demo/models"
	"demo/tests"
)

func TestATagTypedOnAPostThatTheTitleHasIsTheOneItTakes(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleAdmin)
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

func TestAnAttachThatLosesARaceFindsTheTagAttached(t *testing.T) {
	// The other editor's link is committed, so it goes once the client has
	// rolled back what it holds.
	cleanup := func() {}
	t.Cleanup(func() { cleanup() })
	client := tests.New(t)
	ctx := client.Context()
	if db.From(ctx).Dialect() == db.SQLite {
		t.Skip("each client's SQLite database is in memory, on one connection")
	}
	conn, err := db.Open(db.Config{URL: config.From(ctx).Database.URL}, bootstrap.Options().Drivers...)
	if err != nil {
		t.Fatal(err)
	}
	other := conn.Context(context.Background())
	post := client.Find[models.Post](5)
	rust, err := strconv.ParseInt(tagKeys(t, ctx)["Rust"], 10, 64)
	if err != nil {
		t.Fatal(err)
	}
	link := func() *db.Query { return db.Table("post_tag").WhereEq("post_id", post.ID).WhereEq("tag_id", rust) }
	if linked, err := link().Exists(ctx); err != nil || linked {
		t.Fatalf("the seed links the tag already: %v, %v", linked, err)
	}
	cleanup = func() {
		if _, err := link().Delete(other); err != nil {
			t.Error(err)
		}
		_ = conn.Close()
	}

	holds, theirs := make(chan struct{}), make(chan error, 1)
	go func() {
		theirs <- db.Transaction(other, func(ctx context.Context) error {
			defer close(holds)
			if _, err := model.Query[models.Tag]().WhereEq("id", rust).LockForUpdate().First(ctx); err != nil {
				return err
			}
			if err := db.Table("post_tag").Insert(ctx, db.Values{"post_id": post.ID, "tag_id": rust}); err != nil {
				return err
			}
			holds <- struct{}{}
			time.Sleep(500 * time.Millisecond)
			return nil
		})
	}()
	<-holds
	mine := halogentest.NewRelationManager("/admin/forge/posts/5", "tags").
		Link(tests.As(t, client, models.RoleEditor).WithHeader("Accept", "application/json"), "attach", rust)

	if err := <-theirs; err != nil {
		t.Fatal(err)
	}
	mine.AssertUnprocessable().AssertInvalidMessage("records", "The selected record is invalid.")
}
