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
		"tables/icon-column/11":                 orderTable(iconcolumn.NotedTable),
		"tables/icon-column/12":                 orderTable(iconcolumn.OverdueTable),
		"tables/icon-column/13":                 orderTable(iconcolumn.StatusTooltipTable),
		"tables/icon-column/progress-column-3":  productTable(progresscolumn.CostTable),
		"tables/icon-column/progress-column-4":  productTable(progresscolumn.KeptStockTable),
		"tables/icon-column/progress-column-6":  productTable(progresscolumn.CostWarningTable),
		"tables/icon-column/progress-column-9":  customerTable(progresscolumn.SpentTable),
		"tables/text-column/text-formatting-8":  orderTable(textformatting.AgoWithDateTable),
		"tables/text-column/text-formatting-9":  orderTable(textformatting.AgoWithDateTimeTable),
		"tables/text-column/text-formatting-10": orderTable(textformatting.DateWithTimeTable),
		"tables/text-column/text-formatting-11": orderTable(textformatting.DateTimeWithAgoTable),
		"tables/text-column/text-formatting-13": productTable(textformatting.WholeUnitsTable),
		"tables/text-column/text-formatting-17": productTable(textformatting.CompactStockTable),
		"tables/text-column/text-formatting-23": orderTable(textformatting.MarkdownNotesTable),
	} {
		t.Run(id, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, build())
		})
	}
}
