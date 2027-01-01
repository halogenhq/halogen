package scenes

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	board "shop/docs/tables/board/admin"
	calendar "shop/docs/tables/calendar/admin"
	iconcolumn "shop/docs/tables/icon-column/admin"
	progresscolumn "shop/docs/tables/icon-column/progress-column/admin"
	tablelayout "shop/docs/tables/layout/admin"
	planner "shop/docs/tables/planner/admin"
	relationshipcolumns "shop/docs/tables/relationship-columns/admin"
	tabs "shop/docs/tables/saved-views/tabs/admin"
	latetab "shop/docs/tables/saved-views/tabs/late"
	textformatting "shop/docs/tables/text-column/text-formatting/admin"
	"shop/models"
)

func TestTableSamplesWithoutPreviewsBoot(t *testing.T) {
	for id, build := range map[string]func() resource{
		"tables/icon-column/13":                   orderTable(iconcolumn.StatusTooltipTable),
		"tables/progress-column/tooltip":          productTable(progresscolumn.StockDetails),
		"tables/text-column/text-formatting-8":    orderTable(textformatting.AgoWithDateTable),
		"tables/text-column/text-formatting-9":    orderTable(textformatting.AgoWithDateTimeTable),
		"tables/text-column/text-formatting-10":   orderTable(textformatting.DateWithTimeTable),
		"tables/text-column/text-formatting-11":   orderTable(textformatting.DateTimeWithAgoTable),
		"tables/layout/record-url":                productTable(tablelayout.StoreTable),
		"tables/layout/without-record-url":        productTable(tablelayout.UnlinkedTable),
		"tables/layout/without-stacked-on-mobile": productTable(tablelayout.ScrolledTable),
		"tables/layout/record-click":              orderTable(tablelayout.PreviewedTable),
		"tables/relationship-columns/related":     productTable(relationshipcolumns.ReorderPointsTable),
		"tables/board/can-move":                   func() resource { return orders().Form(statusForm).Table(board.GuardedOrdersTable) },
		"tables/calendar/without-moves":           orderTable(calendar.PlacedOrdersTable),
		"tables/planner/options-limit":            func() resource { return products().Form(planForm).Table(planner.EveryCategoryTable) },
		"tables/planner/without-moves":            productTable(planner.FixedSalesTable),
		"tables/saved-views/tabs-3": orderTable(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number)).Tabs(latetab.LateTab(o))
		}),
		"tables/saved-views/tabs-bounds": orderTable(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number)).Tabs(tabs.MediumTab(o), tabs.LargeTab(o))
		}),
	} {
		t.Run(id, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, build())
		})
	}
}
