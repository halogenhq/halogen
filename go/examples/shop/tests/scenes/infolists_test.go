package scenes

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	entrybasics "shop/docs/infolists/entry-basics/admin"
	iconentry "shop/docs/infolists/icon-entry/admin"
	textentry "shop/docs/infolists/text-entry/admin"
)

func TestInfolistSamplesWithoutPreviewsBoot(t *testing.T) {
	for id, build := range map[string]func() resource{
		"infolists/entry-basics/3":              orderInfolist(entrybasics.ShipmentInfolist),
		"infolists/entry-basics/7":              customerInfolist(entrybasics.EmailInfolist),
		"infolists/entry-basics/8":              order(entrybasics.CreatedForm),
		"infolists/entry-basics/10":             productInfolist(entrybasics.CostInfolist),
		"infolists/entry-basics/12":             orderInfolist(entrybasics.ShippedInfolist),
		"infolists/entry-basics/17":             productInfolist(entrybasics.SearchEnginesInfolist),
		"infolists/entry-basics/18":             productInfolist(entrybasics.PurchasingInfolist),
		"infolists/entry-basics/21":             order(entrybasics.NumberForm),
		"infolists/icon-entry/image-entry-1":    productInfolist(iconentry.PhotosInfolist),
		"infolists/icon-entry/image-entry-4":    productInfolist(iconentry.CoverInfolist),
		"infolists/icon-entry/image-entry-5":    productInfolist(iconentry.StoredPhotosInfolist),
		"infolists/icon-entry/image-entry-6":    productInfolist(iconentry.CheckedPhotosInfolist),
		"infolists/icon-entry/image-entry-7":    productInfolist(iconentry.FallbackPhotoInfolist),
		"infolists/icon-entry/image-entry-8":    productInfolist(iconentry.RingedPhotosInfolist),
		"infolists/icon-entry/progress-entry-3": productInfolist(iconentry.CostInfolist),
		"infolists/icon-entry/progress-entry-4": productInfolist(iconentry.KeptStockInfolist),
		"infolists/icon-entry/progress-entry-6": customerInfolist(iconentry.LoyaltyInfolist),
		"infolists/icon-entry/progress-entry-7": customerInfolist(iconentry.SpentInfolist),
		"infolists/text-entry/21":               orderInfolist(textentry.PlacedAgoInfolist),
		"infolists/text-entry/26":               orderInfolist(textentry.USTotalInfolist),
		"infolists/text-entry/31":               orderInfolist(textentry.MarkdownNotesInfolist),
		"infolists/text-entry/35":               productInfolist(textentry.MarginInfolist),
		"infolists/text-entry/36":               orderInfolist(textentry.LinesInfolist),
	} {
		t.Run(id, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, build())
		})
	}
}
