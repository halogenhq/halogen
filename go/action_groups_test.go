package halogen

import (
	"context"
	"testing"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestAGroupsTriggerReadsItsCatalogsWordsInTheRequestsLocale(t *testing.T) {
	tools := i18n.NewCatalog("tools", "tools", "upkeep").
		Messages("en", []byte(`{"tools": "Tools", "upkeep": "The website's upkeep"}`)).
		Messages("vi", []byte(`{"tools": "Công cụ", "upkeep": "Bảo trì trang web"}`))
	label, tooltip := tools.Label("tools"), tools.Label("upkeep")
	items := []bind.ActionItem{{Group: &bind.ActionGroup{
		Schema:      schema.ActionGroup{Label: new("Tools")},
		LabelFunc:   label.Message,
		TooltipFunc: tooltip.Message,
	}}}
	shown, err := actionSchema(i18n.WithLocale(context.Background(), "vi"), items)
	if err != nil {
		t.Fatal(err)
	}
	group := shown[0].Group
	if group == nil || group.Label == nil || *group.Label != "Công cụ" || group.Tooltip == nil || *group.Tooltip != "Bảo trì trang web" {
		t.Fatalf("the group in vi is %+v", group)
	}
}
