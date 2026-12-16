package admin

import (
	"context"
	"errors"
	"strconv"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/queue"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/activitylog"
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
	publication, ok := tenancy.Key[int64](ctx)
	if !ok {
		return errors.New("a post's reindex runs under the title of the save that queued it")
	}
	return Activity.Record(ctx, activitylog.Entry{
		UserID: &j.Actor, Panel: "/admin", Resource: new("posts"), RecordKey: new(strconv.FormatInt(j.PostID, 10)),
		Event: "reindexed", Tenant: new(strconv.FormatInt(publication, 10)), Changes: db.NewJSON([]halogen.FieldChange{}),
	})
}

func reindexAfterSave(ctx context.Context, post *models.Post) error {
	if err := uniqueSlug(ctx, post); err != nil {
		return err
	}
	_, err := queue.Dispatch(ctx, ReindexPost{PostID: post.ID, Actor: auth.ID(ctx)})
	return err
}
