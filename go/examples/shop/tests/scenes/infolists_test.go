package scenes

import (
	"testing"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	entrybasics "shop/docs/infolists/entry-basics/admin"
	iconentry "shop/docs/infolists/icon-entry/admin"
	repeatableentry "shop/docs/infolists/repeatable-entry/admin"
	textentry "shop/docs/infolists/text-entry/admin"
)

// viewPage is a resource whose View page shows infolist under title's value.
func viewPage[M any](declare func() *Resource[M], title func(record *M) *string, infolist func(record *M) *entries.Infolist) func() resource {
	return func() resource {
		return declare().
			RecordTitleAttribute(title).
			Form(func(m *M) *form.Form { return form.New(form.NewTextInput(title(m)).Required()) }).
			Table(func(m *M) *table.Table { return table.New(table.NewTextColumn(title(m))) }).
			Infolist(infolist)
	}
}

func TestInfolistSamplesWithoutPreviewsBoot(t *testing.T) {
	for id, build := range map[string]func() resource{
		"infolists/entries/new-tab":          productInfolist(entrybasics.StorePageInfolist),
		"infolists/entries/tooltip":          productInfolist(entrybasics.StockTooltipInfolist),
		"infolists/entries/visible-on":       order(entrybasics.ShipmentForm),
		"infolists/entry-basics/10":          productInfolist(entrybasics.CostInfolist),
		"infolists/entry-basics/12":          orderInfolist(entrybasics.ShippedInfolist),
		"infolists/icon-entry/11":            customerInfolist(iconentry.ContactChannelsInfolist),
		"infolists/icon-entry/image-entry-6": productInfolist(iconentry.CheckedPhotosInfolist),
		"infolists/image-entry/visibility":   productInfolist(iconentry.BucketPhotosInfolist),
		"infolists/repeatable-entry/9":       orderInfolist(repeatableentry.ItemsInfolist),
		"infolists/text-entry/21":            orderInfolist(textentry.PlacedAgoTooltipInfolist),
		"infolists/text-entry/date-tooltips": orderInfolist(textentry.DateTooltipsInfolist),
	} {
		t.Run(id, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, build())
		})
	}
}
