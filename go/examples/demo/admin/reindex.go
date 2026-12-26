package admin

import (
	"context"
	"errors"
	"strconv"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/queue"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/tenancy"

	"demo/models"
)

// ReindexPost records the website's indexing of a saved post under the
// staff member of the original save. It carries the post alone: the title
// comes with the context of the request that queued it, which the job reads
// with tenancy.Key, and so does the client that saved, which the log keeps.
type ReindexPost struct {
	PostID int64
	Actor  string
}

// Handle writes the job's own history because it runs outside a panel request.
func (j ReindexPost) Handle(ctx context.Context) error {
	return reindex(ctx, j.PostID, j.Actor)
}

// reindex updates the website's search index of the title that the work runs under with the post id, and notes it
// in the activity log for the staff member actor.
func reindex(ctx context.Context, id int64, actor string) error {
	publication, ok := tenancy.Key[int64](ctx)
	if !ok {
		return errors.New("a post's reindex runs under the title of the work that asked for it")
	}
	title, err := model.Query[models.Post]().WhereEq("id", id).Value[string](ctx, "title")
	if err != nil && !db.IsNotFound(err) {
		return err
	}

	return Activity.Record(ctx, halogen.Activity{
		Actor: actor, Panel: "/admin", Resource: "posts", RecordKey: strconv.FormatInt(id, 10), RecordTitle: title,
		Event: "reindexed", Tenant: strconv.FormatInt(publication, 10),
	})
}

func reindexAfterSave(ctx context.Context, post *models.Post) error {
	if err := uniqueSlug(ctx, post); err != nil {
		return err
	}
	_, err := queue.Dispatch(ctx, ReindexPost{PostID: post.ID, Actor: auth.ID(ctx)})
	return err
}
