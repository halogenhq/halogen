package scenes

import (
	"testing"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"

	checkboxlist "shop/docs/forms/checkbox-list/admin"
	radio "shop/docs/forms/checkbox-list/radio/admin"
	togglebuttons "shop/docs/forms/checkbox-list/toggle-buttons/admin"
	datetimepicker "shop/docs/forms/date-time-picker/admin"
	daterangepicker "shop/docs/forms/date-time-picker/date-range-picker/admin"
	timepicker "shop/docs/forms/date-time-picker/time-picker/admin"
	expressions "shop/docs/forms/expressions/admin"
	livefields "shop/docs/forms/expressions/live-fields/admin"
	transforms "shop/docs/forms/expressions/transforming-values/admin"
	extrainputs "shop/docs/forms/field-basics/extra-inputs/admin"
	hidden "shop/docs/forms/field-basics/hidden/admin"
	fileupload "shop/docs/forms/file-upload/admin"
	compose "shop/docs/forms/layout/compose/admin"
	content "shop/docs/forms/layout/content/admin"
	relationshipselect "shop/docs/forms/relationship-select/admin"
	repeater "shop/docs/forms/repeater/admin"
	builder "shop/docs/forms/repeater/builder/admin"
	richeditor "shop/docs/forms/rich-editor/admin"
	markdowneditor "shop/docs/forms/rich-editor/markdown-editor/admin"
	sectionandfieldset "shop/docs/forms/sections/admin"
	layouttabs "shop/docs/forms/sections/tabs/admin"
	selects "shop/docs/forms/select/admin"
	slider "shop/docs/forms/slider/admin"
	tagsinput "shop/docs/forms/tags-input/admin"
	phone "shop/docs/forms/text-input/one-time-code-input/admin"
	textarea "shop/docs/forms/text-input/textarea/admin"
	toggle "shop/docs/forms/toggle/admin"
	checkbox "shop/docs/forms/toggle/checkbox/admin"
	validation "shop/docs/forms/validation/admin"
	access "shop/docs/users-and-access/authorization/field-authorization/admin"
)

func TestFormSamplesWithoutPreviewsBoot(t *testing.T) {
	for id, build := range map[string]func() resource{
		"forms/repeater/processing":                            customer(repeater.ManyAddressesForm),
		"forms/repeater/distinct":                              customer(repeater.DistinctAddressesForm),
		"forms/repeater/31":                                    order(repeater.StockedItemsForm),
		"forms/repeater/item-hooks":                            order(repeater.CheckedItemsForm),
		"forms/repeater/builder-processing":                    category(builder.LongPageForm),
		"forms/rich-editor/without-sticky-toolbar":             product(richeditor.ScrollingToolbarForm),
		"forms/rich-editor/link-protocols":                     product(richeditor.TextMessageLinksForm),
		"forms/rich-editor/9":                                  product(richeditor.StoredImagesForm),
		"forms/rich-editor/attachment-limits":                  product(richeditor.SmallImagesForm),
		"forms/rich-editor/resizable-images":                   product(richeditor.ResizableImagesForm),
		"forms/rich-editor/without-deleting-files":             product(richeditor.KeptImagesForm),
		"forms/rich-editor/12":                                 order(richeditor.MentionsForm),
		"forms/rich-editor/14":                                 product(richeditor.CalloutsForm),
		"forms/rich-editor/markdown-editor-length":             order(markdowneditor.ShortNotesForm),
		"forms/rich-editor/markdown-editor-images":             order(markdowneditor.StoredPhotosForm),
		"forms/rich-editor/markdown-editor-7":                  order(markdowneditor.TakenByNotesForm),
		"forms/toggle/checkbox-4":                              orderActions(action.NewRecordAction(checkbox.CancelOrder{})),
		"forms/toggle/checkbox-default-with":                   order(checkbox.OwnersGiftForm),
		"forms/toggle/4":                                       product(toggle.AdminsFeatureForm),
		"forms/toggle/accepted":                                order(toggle.GiftDeskForm),
		"forms/toggle/declined":                                product(toggle.UnpicturedForm),
		"forms/checkbox-list/default-with":                     customer(checkboxlist.CounterSignUpForm),
		"forms/checkbox-list/min-items":                        customer(checkboxlist.PairOfNewslettersForm),
		"forms/checkbox-list/max-items-for-processing":         customer(checkboxlist.LongNewslettersForm),
		"forms/checkbox-list/without-max-items-for-processing": customer(checkboxlist.UncappedNewslettersForm),
		"forms/checkbox-list/toggle-buttons-default-with":      product(togglebuttons.PublishedByOwner),
		"forms/relationship-select/6":                          order(relationshipselect.PhoneOrderForm),
		"forms/relationship-select/7":                          order(relationshipselect.CustomerByEmailForm),
		"forms/relationship-select/preload":                    order(relationshipselect.PreloadedCustomerForm),
		"forms/relationship-select/options-limit":              order(relationshipselect.ShortCustomerForm),
		"forms/relationship-select/max-items":                  product(relationshipselect.LimitedTagsForm),
		"forms/relationship-select/11":                         category(relationshipselect.ParentForm),
		"forms/relationship-select/12":                         product(relationshipselect.TagsForm),
		"forms/relationship-select/13":                         order(relationshipselect.NewCallerForm),
		"forms/date-time-picker/without-time":                  product(datetimepicker.SaleDayForm),
		"forms/date-time-picker/4":                             product(datetimepicker.NextSaleForm),
		"forms/date-time-picker/seconds":                       order(datetimepicker.SecondsForm),
		"forms/date-time-picker/8":                             product(datetimepicker.FutureSaleForm),
		"forms/date-time-picker/before-date":                   order(datetimepicker.PastOrderForm),
		"forms/date-time-picker/9":                             product(datetimepicker.SaleDatesForm),
		"forms/date-time-picker/before":                        product(datetimepicker.SaleBeforeForm),
		"forms/date-time-picker/hours-step":                    order(datetimepicker.CollectionTimesForm),
		"forms/date-time-picker/seconds-step":                  order(datetimepicker.QuarterMinutesForm),
		"forms/date-time-picker/without-closing":               order(datetimepicker.OpenCalendarForm),
		"forms/date-time-picker/5":                             order(datetimepicker.PhoneOrderForm),
		"forms/date-time-picker/time-picker-5":                 order(timepicker.SecondsForm),
		"forms/date-time-picker/time-picker-6":                 order(timepicker.QuarterHoursForm),
		"forms/date-time-picker/date-range-picker-8":           product(daterangepicker.SaleSecondsForm),
		"forms/date-time-picker/date-range-picker-10":          product(daterangepicker.UpcomingSaleForm),
		"forms/date-time-picker/date-range-picker-11":          product(daterangepicker.SteppedSaleForm),
		"forms/slider/step":                                    customer(slider.DiscountStepForm),
		"forms/tags-input/4":                                   customer(tagsinput.SplitTagsForm),
		"forms/tags-input/limits":                              customer(tagsinput.LimitedTagsForm),
		"forms/tags-input/8":                                   customer(tagsinput.OneWordTagsForm),
		"forms/tags-input/processing":                          customer(tagsinput.ManyTagsForm),
		"forms/tags-input/11":                                  customer(tagsinput.PlainTagsForm),
		"forms/file-upload/disk":                               product(fileupload.StoredPhotosForm),
		"forms/file-upload/types":                              product(fileupload.ManualTypeForm),
		"forms/file-upload/image":                              product(fileupload.PhotoForm),
		"forms/file-upload/image-editor":                       category(fileupload.CroppedBannerForm),
		"forms/file-upload/editor-ratios":                      category(fileupload.BannerRatiosForm),
		"forms/file-upload/circle-cropper":                     category(fileupload.CircleForm),
		"forms/file-upload/crop-and-resize":                    category(fileupload.PreparedBannerForm),
		"forms/file-upload/reorderable":                        product(fileupload.OrderedPhotosForm),
		"forms/file-upload/append-files":                       product(fileupload.AppendedPhotosForm),
		"forms/file-upload/parallel":                           product(fileupload.PairedUploadsForm),
		"forms/file-upload/without-previews":                   product(fileupload.NamedPhotosForm),
		"forms/file-upload/links":                              product(fileupload.LinkedManualForm),
		"forms/file-upload/without-pasting":                    product(fileupload.UnpastedManualForm),
		"forms/file-upload/6":                                  product(fileupload.RenamedManualForm),
		"forms/file-upload/8":                                  product(fileupload.ArchivedManualForm),
		"forms/field-basics/extra-inputs-1":                    func() resource { return extrainputs.Orders() },
		"forms/field-basics/extra-inputs-2":                    func() resource { return extrainputs.Customers() },
		"forms/field-basics/hidden-1":                          func() resource { return hidden.Orders() },
		"forms/field-basics/hidden-2":                          product(hidden.ManualForm),
		"forms/field-basics/hidden-3":                          order(hidden.CounterForm),
		"forms/text-input/one-time-code-input-3":               inputForm(phone.SubmitCode),
		"forms/checkbox-list/radio-6":                          order(radio.Counter),
		"forms/select/7":                                       order(selects.ShippingCountryForm),
		"forms/select/9":                                       customer(selects.WelcomeNewslettersForm),
		"forms/select/10":                                      order(selects.StatusForUserForm),
		"forms/select/12":                                      customer(selects.OneOrTwoNewslettersForm),
		"forms/select/15":                                      order(selects.CustomerLookupForm),
		"forms/select/19":                                      order(selects.CustomerNotFoundForm),
		"forms/select/20":                                      customer(selects.CountryAboveForm),
		"forms/select/max-items-for-processing":                customer(selects.CappedNewslettersForm),
		"forms/select/wrapping":                                customer(selects.OneLineNewslettersForm),
		"forms/select/dependent-fields":                        order(selects.ShippingMethodForm),
		"forms/select/time-zone":                               member(selects.TimeZoneForm),
		"forms/text-input/textarea-6":                          order(textarea.PackingNotes),
		"forms/text-input/textarea-7":                          order(textarea.TrimmedNotes),
		"forms/text-input/textarea-8":                          order(textarea.GiftMessage),
		"forms/text-input/textarea-9":                          order(textarea.CleanNotes),
		"forms/text-input/textarea-12":                         order(textarea.PhoneOrder),
		"forms/expressions/text":                               product(expressions.ManualForm),
		"forms/expressions/or-not":                             order(expressions.NotesForm),
		"forms/expressions/6":                                  product(expressions.KeptFeaturedForm),
		"forms/expressions/hidden-when":                        product(expressions.PricedSaleForm),
		"forms/expressions/7":                                  order(expressions.PagesForm),
		"forms/expressions/live-fields-2":                      order(livefields.NumberForm),
		"forms/expressions/live-state":                         order(livefields.ShippingForm),
		"forms/expressions/transforming-values-4":              customer(transforms.EmailForm),
		"forms/expressions/transforming-values-5":              customer(transforms.NameForm),
		"forms/validation/required-unless":                     product(validation.CostForm),
		"forms/validation/required-without":                    product(validation.FindableForm),
		"forms/validation/prohibited-if":                       order(validation.PendingForm),
		"forms/validation/prohibited-unless":                   product(validation.ActiveSaleForm),
		"forms/validation/prohibits":                           category(validation.CoverForm),
		"forms/validation/different":                           product(validation.KeywordsForm),
		"forms/validation/lengths":                             customer(validation.LengthsForm),
		"forms/validation/pattern":                             product(validation.PatternSKUForm),
		"forms/validation/slug":                                product(validation.SlugForm),
		"forms/validation/affixes":                             product(validation.DepartmentSKUForm),
		"forms/validation/3":                                   category(validation.ReservedSlugForm),
		"forms/validation/unique":                              product(validation.UniqueSKUForm),
		"forms/validation/unique-in":                           customer(validation.NotStaffForm),
		"forms/validation/unique-in-where":                     category(validation.DistinctSlugForm),
		"forms/validation/exists-in":                           order(validation.CustomerNumberForm),
		"forms/validation/exists-in-where":                     order(validation.DomesticCustomerForm),
		"forms/validation/5":                                   product(validation.UppercaseSKUForm),
		"forms/validation/length-message":                      product(validation.StockCodeForm),
		"forms/layout/compose-6":                               customer(compose.NarrowForm),
		"forms/sections/14":                                    order(sectionandfieldset.StatusForm),
		"forms/expressions/9":                                  order(expressions.ClosedOrderForm),
		"forms/sections/4":                                     customer(sectionandfieldset.AsideForm),
		"forms/sections/tabs-persist":                          product(layouttabs.RememberedTabForm),
		"forms/layout/image":                                   product(content.SizeChartForm),
		"forms/layout/visibility":                              product(compose.CostForm),
		"users-and-access/authorization/field-authorization-3": order(access.ShipmentForm),
		"users-and-access/authorization/field-authorization-4": order(access.PlacementForm),
	} {
		t.Run(id, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, build())
		})
	}
}
