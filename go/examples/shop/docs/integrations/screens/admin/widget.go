package admin

import (
	"halogenhq.dev/halogen/assistant"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	reports "shop/docs/widgets/index/policies"
)

//#region integrations/screens/widget-with

// AssistantWithRevenue shows the weekly revenue on a screen to the admins alone.
func AssistantWithRevenue() *assistant.Assistant {
	return assistant.New().Widgets(
		halogenwidgets.New(widgets.RevenuePerWeek{}).VisibleFor(reports.ViewRevenue),
	)
}

//#endregion integrations/screens/widget-with
