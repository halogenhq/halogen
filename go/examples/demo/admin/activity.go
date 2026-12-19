package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/activitylog"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// Activity keeps each title's history, including entries for records it deletes.
var Activity = activitylog.New[models.User]("activity_log")

func activityItem() *navigation.Item {
	return navigation.NewItem(newsroom.Words.Label("activity.title")).Group(deskAdministration).Icon(schema.IconActivity).VisibleFor(policies.ViewActivity).
		URLFunc(func(ctx context.Context, _ *models.User) (string, error) { return halogen.ActivityURL(ctx) })
}

func staffActivity() *action.URLAction[models.User] {
	return action.NewURLAction[models.User]("Activity").Label(newsroom.Words.Label("activity.title")).VisibleFor(policies.ViewActivity).
		URLFunc(func(ctx context.Context, user *models.User) (string, error) { return halogen.ActivityURL(ctx, user) })
}
