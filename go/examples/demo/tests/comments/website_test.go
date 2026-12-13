package comments

import (
	"context"
	"fmt"
	"testing"
	"time"

	"go.laravel.com/broadcasttest"
	"go.laravel.com/date"
	"go.laravel.com/model"

	"demo/events"
	"demo/models"
	"demo/tests"
)

// A reader's comment, which the website saves outside the panel: it waits
// in the title's queue with the address it came from, and the website
// announces it on the title's comments channel, which the queue follows.

// publicPost creates a published post of The Forge's that anyone reads,
// changed by change.
func publicPost(t *testing.T, ctx context.Context, title string, change func(p *models.Post)) *models.Post {
	t.Helper()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	author, err := model.Query[models.User]().WhereEq("role", models.RoleAuthor).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	published := date.Now(ctx).Add(-time.Hour)
	post := models.Post{PublicationID: forge.ID, UserID: author.ID, Title: title, Slug: models.Slug(title), Published: true, PublishedAt: &published, Visibility: models.VisibilityPublic}
	if change != nil {
		change(&post)
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}

	return &post
}

func TestAReadersCommentWaitsForAModeratorAndTellsTheQueue(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	post := publicPost(t, ctx, "Async closures", nil)
	broadcasts := broadcasttest.New(client)

	client.Client.NewBrowser().WithIP("203.0.113.7").
		PostJSON(fmt.Sprintf("/posts/%d/comments", post.ID), map[string]any{"author_name": "Mai", "author_email": "Mai@Example.com", "body": "Does this hold on 1.85?"}).
		AssertCreated().
		AssertExactJSON(map[string]any{"status": "pending"})

	comment, err := model.Query[models.Comment]().WhereEq("post_id", post.ID).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if comment.Status != models.CommentStatusPending || comment.AuthorEmail != "mai@example.com" || comment.IPAddress == nil || *comment.IPAddress != "203.0.113.7" {
		t.Errorf("the comment is %+v", comment)
	}
	// The title's channel, by the comment's ID alone, which every member of
	// its staff may hear.
	broadcasts.AssertBroadcasted(func(event events.CommentPosted, b broadcasttest.Broadcast) bool {
		return event.Publication == "forge" && event.Comment == comment.ID
	})
}

func TestTheWebsiteTakesCommentsOnAPublicPostThatTakesThem(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	post := publicPost(t, ctx, "Async closures", nil)
	closed := publicPost(t, ctx, "Closed to comments", func(p *models.Post) { p.CommentsEnabled = new(false) })
	members := publicPost(t, ctx, "For members", func(p *models.Post) { p.Visibility = models.VisibilityMembers })
	draft := publicPost(t, ctx, "Unfinished", func(p *models.Post) { p.Published, p.PublishedAt = false, nil })
	broadcasts := broadcasttest.New(client)
	count := func() int {
		n, err := model.Query[models.Comment]().Count(ctx)
		if err != nil {
			t.Fatal(err)
		}
		return int(n)
	}
	before := count()
	comment := map[string]any{"author_name": "Mai", "author_email": "mai@example.com", "body": "First!"}

	for _, refused := range []*models.Post{closed, members, draft} {
		client.Client.NewBrowser().PostJSON(fmt.Sprintf("/posts/%d/comments", refused.ID), comment).AssertNotFound()
	}
	client.Client.NewBrowser().WithHeader("Accept", "application/json").
		PostJSON(fmt.Sprintf("/posts/%d/comments", post.ID), map[string]any{"author_name": "", "author_email": "mai", "body": ""}).
		AssertInvalid("author_name", "author_email", "body")
	if now := count(); now != before {
		t.Errorf("a refused comment saved: %d comments, then %d", before, now)
	}
	broadcasts.AssertNothingBroadcasted()
}
