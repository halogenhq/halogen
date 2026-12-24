package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/docs/resources/activity-log/policies"
	"shop/models"
)

// Panel gives each admin a link to the entries they wrote.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region resources/activity-log/6
		ActivityLog(ActivityLog).
		ActivityLogPage(policies.ViewActivity).
		NavigationItems(
			navigation.NewItem("My changes").
				URLFunc(func(ctx context.Context, user *models.User) (string, error) {
					return halogen.ActivityURL(ctx, user)
				}).
				Icon(schema.IconScrollText).
				VisibleFor(policies.ViewActivity),
		)
	//#endregion resources/activity-log/6
}
