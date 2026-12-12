package admin

import (
	"context"
	"strconv"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/queue"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/activitylog"

	"demo/models"
)

// ReindexPost records the website's indexing of a saved post under the
// staff member and publication of the original save.
type ReindexPost struct {
	PostID        int64
	PublicationID int64
	Actor         string
}

// Handle writes the job's own history because it runs outside a panel request.
func (j ReindexPost) Handle(ctx context.Context) error {
	return Activity.Record(ctx, activitylog.Entry{
		UserID: &j.Actor, Panel: "/admin", Resource: new("posts"), RecordKey: new(strconv.FormatInt(j.PostID, 10)),
		Event: "reindexed", Tenant: new(strconv.FormatInt(j.PublicationID, 10)), Changes: db.NewJSON([]halogen.FieldChange{}),
	})
}

func reindexAfterSave(ctx context.Context, post *models.Post) error {
	if err := uniqueSlug(ctx, post); err != nil {
		return err
	}
	_, err := queue.Dispatch(ctx, ReindexPost{PostID: post.ID, PublicationID: post.PublicationID, Actor: auth.ID(ctx)})
	return err
}
