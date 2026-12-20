package scenes

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	entrybasics "shop/docs/infolists/entry-basics/admin"
	imageentry "shop/docs/infolists/image-entry/admin"
	progressentry "shop/docs/infolists/progress-entry/admin"
	textentry "shop/docs/infolists/text-entry/admin"
)

func TestInfolistSamplesWithoutPreviewsBoot(t *testing.T) {
	for id, build := range map[string]func() resource{
		"infolists/entry-basics/3":   orderInfolist(entrybasics.ShipmentInfolist),
		"infolists/entry-basics/7":   customerInfolist(entrybasics.EmailInfolist),
		"infolists/entry-basics/8":   order(entrybasics.CreatedForm),
		"infolists/entry-basics/10":  productInfolist(entrybasics.CostInfolist),
		"infolists/entry-basics/12":  orderInfolist(entrybasics.ShippedInfolist),
		"infolists/entry-basics/17":  productInfolist(entrybasics.SearchEnginesInfolist),
		"infolists/entry-basics/18":  productInfolist(entrybasics.PurchasingInfolist),
		"infolists/entry-basics/21":  order(entrybasics.NumberForm),
		"infolists/image-entry/1":    productInfolist(imageentry.PhotosInfolist),
		"infolists/image-entry/4":    productInfolist(imageentry.CoverInfolist),
		"infolists/image-entry/5":    productInfolist(imageentry.StoredPhotosInfolist),
		"infolists/image-entry/6":    productInfolist(imageentry.CheckedPhotosInfolist),
		"infolists/image-entry/7":    productInfolist(imageentry.FallbackPhotoInfolist),
		"infolists/image-entry/8":    productInfolist(imageentry.RingedPhotosInfolist),
		"infolists/progress-entry/3": productInfolist(progressentry.CostInfolist),
		"infolists/progress-entry/4": productInfolist(progressentry.KeptStockInfolist),
		"infolists/progress-entry/6": customerInfolist(progressentry.LoyaltyInfolist),
		"infolists/progress-entry/7": customerInfolist(progressentry.SpentInfolist),
		"infolists/text-entry/21":    orderInfolist(textentry.PlacedAgoInfolist),
		"infolists/text-entry/26":    orderInfolist(textentry.USTotalInfolist),
		"infolists/text-entry/31":    orderInfolist(textentry.MarkdownNotesInfolist),
		"infolists/text-entry/35":    productInfolist(textentry.MarginInfolist),
		"infolists/text-entry/36":    orderInfolist(textentry.LinesInfolist),
	} {
		t.Run(id, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, build())
		})
	}
}
