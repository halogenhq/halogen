package halogen

import (
	"testing"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/schema"
)

func TestAGroupsTriggerReadsItsCatalogsWordsInTheRequestsLocale(t *testing.T) {
	tools := langtest.Words{"Tools": "Công cụ", "The website's upkeep": "Bảo trì trang web"}
	label, tooltip := i18n.LabelOf("Tools"), i18n.LabelOf("The website's upkeep")
	items := []bind.ActionItem{{Group: &bind.ActionGroup{
		Schema:      schema.ActionGroup{Label: new("Tools")},
		LabelFunc:   label.Message,
		TooltipFunc: tooltip.Message,
	}}}
	shown, err := actionSchema(tools.In(t, "vi"), items)
	if err != nil {
		t.Fatal(err)
	}
	group := shown[0].Group
	if group == nil || group.Label == nil || *group.Label != "Công cụ" || group.Tooltip == nil || *group.Tooltip != "Bảo trì trang web" {
		t.Fatalf("the group in vi is %+v", group)
	}
}
