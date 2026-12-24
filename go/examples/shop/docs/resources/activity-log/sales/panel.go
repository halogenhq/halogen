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

// Panel lists Activity third under Sales, for the admins who may open it.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region resources/activity-log/4
		ActivityLog(ActivityLog).
		ActivityLogPage(policies.ViewActivity).
		NavigationItems(
			navigation.NewItem("Activity").
				URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
					return halogen.ActivityURL(ctx)
				}).
				Icon(schema.IconActivity).
				Group(sales).
				Sort(3).
				VisibleFor(policies.ViewActivity),
		)
	//#endregion resources/activity-log/4
}
