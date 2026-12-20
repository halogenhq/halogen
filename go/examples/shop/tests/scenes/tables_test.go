package scenes

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	iconcolumn "shop/docs/tables/icon-column/admin"
	progresscolumn "shop/docs/tables/progress-column/admin"
	textformatting "shop/docs/tables/text-formatting/admin"
)

func TestTableSamplesWithoutPreviewsBoot(t *testing.T) {
	for id, build := range map[string]func() resource{
		"tables/icon-column/11":     orderTable(iconcolumn.NotedTable),
		"tables/icon-column/12":     orderTable(iconcolumn.OverdueTable),
		"tables/icon-column/13":     orderTable(iconcolumn.StatusTooltipTable),
		"tables/progress-column/3":  productTable(progresscolumn.CostTable),
		"tables/progress-column/4":  productTable(progresscolumn.KeptStockTable),
		"tables/progress-column/6":  productTable(progresscolumn.CostWarningTable),
		"tables/progress-column/9":  customerTable(progresscolumn.SpentTable),
		"tables/text-formatting/8":  orderTable(textformatting.AgoWithDateTable),
		"tables/text-formatting/9":  orderTable(textformatting.AgoWithDateTimeTable),
		"tables/text-formatting/10": orderTable(textformatting.DateWithTimeTable),
		"tables/text-formatting/11": orderTable(textformatting.DateTimeWithAgoTable),
		"tables/text-formatting/13": productTable(textformatting.WholeUnitsTable),
		"tables/text-formatting/17": productTable(textformatting.CompactStockTable),
		"tables/text-formatting/23": orderTable(textformatting.MarkdownNotesTable),
	} {
		t.Run(id, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, build())
		})
	}
}
