package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/activitylog"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"

	"demo/models"
)

// Activity keeps each title's history, including entries for records it deletes.
var Activity = activitylog.New[models.User]("activity_log")

func viewActivity() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin || user.Role == models.RoleViewer)
	}
}

func activityItem() *navigation.Item[models.User] {
	return navigation.NewItem[models.User]("Activity").Group(deskAdministration).Icon(schema.IconActivity).VisibleFor(viewActivity).
		URLFunc(func(ctx context.Context, _ *models.User) (string, error) { return halogen.ActivityURL(ctx) })
}

func staffActivity() *action.URLAction[models.User] {
	return action.NewURLAction[models.User]("Activity").VisibleFor(viewActivity).
		URLFunc(func(ctx context.Context, user *models.User) (string, error) { return halogen.ActivityURL(ctx, user) })
}
