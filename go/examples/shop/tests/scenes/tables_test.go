package scenes

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	iconcolumn "shop/docs/tables/icon-column/admin"
	progresscolumn "shop/docs/tables/icon-column/progress-column/admin"
	textformatting "shop/docs/tables/text-column/text-formatting/admin"
)

func TestTableSamplesWithoutPreviewsBoot(t *testing.T) {
	for id, build := range map[string]func() resource{
		"tables/icon-column/13":                 orderTable(iconcolumn.StatusTooltipTable),
		"tables/progress-column/tooltip":        productTable(progresscolumn.StockDetails),
		"tables/text-column/text-formatting-8":  orderTable(textformatting.AgoWithDateTable),
		"tables/text-column/text-formatting-9":  orderTable(textformatting.AgoWithDateTimeTable),
		"tables/text-column/text-formatting-10": orderTable(textformatting.DateWithTimeTable),
		"tables/text-column/text-formatting-11": orderTable(textformatting.DateTimeWithAgoTable),
	} {
		t.Run(id, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, build())
		})
	}
}
