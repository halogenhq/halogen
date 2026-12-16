package admin

//#region resources/activity-log/7
import (
	"context"
	"strconv"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/activitylog"
)

// RequestProductIndex records that the storefront's search index needs a
// product, for the team member whose save queued it.
type RequestProductIndex struct {
	ProductID int64
	Actor     string
}

// Handle writes the job's own entry, since it runs outside the panel's
// requests.
func (j RequestProductIndex) Handle(ctx context.Context) error {
	return ActivityLog.Record(ctx, activitylog.Entry{
		UserID:    &j.Actor,
		Panel:     "/admin",
		Resource:  new("products"),
		RecordKey: new(strconv.FormatInt(j.ProductID, 10)),
		Event:     "index_requested",
		Changes:   db.NewJSON([]halogen.FieldChange{}),
	})
}

//#endregion resources/activity-log/7
