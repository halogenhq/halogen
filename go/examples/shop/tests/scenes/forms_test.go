package scenes

import (
	"testing"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"

	radio "shop/docs/forms/checkbox-list/radio/admin"
	datetimepicker "shop/docs/forms/date-time-picker/admin"
	timepicker "shop/docs/forms/date-time-picker/time-picker/admin"
	extrainputs "shop/docs/forms/field-basics/extra-inputs/admin"
	hidden "shop/docs/forms/field-basics/hidden/admin"
	compose "shop/docs/forms/layout/compose/admin"
	content "shop/docs/forms/layout/content/admin"
	trees "shop/docs/forms/relationship-select/tree-selects/admin"
	repeater "shop/docs/forms/repeater/admin"
	builder "shop/docs/forms/repeater/builder/admin"
	richeditor "shop/docs/forms/rich-editor/admin"
	selects "shop/docs/forms/select/admin"
	colorpicker "shop/docs/forms/slider/color-picker/admin"
	phone "shop/docs/forms/text-input/one-time-code-input/admin"
	textarea "shop/docs/forms/text-input/textarea/admin"
	checkbox "shop/docs/forms/toggle/checkbox/admin"
	validationrules "shop/docs/forms/validation/validation-rules/admin"
	access "shop/docs/users-and-access/authorization/field-authorization/admin"
)

func TestFormSamplesWithoutPreviewsBoot(t *testing.T) {
	for id, build := range map[string]func() resource{
		"forms/repeater/builder-5":                             category(builder.PickerForm),
		"forms/toggle/checkbox-3":                              order(checkbox.WrappedByDefault),
		"forms/toggle/checkbox-4":                              orderActions(action.NewRecordAction(checkbox.CancelOrder{})),
		"forms/slider/color-picker-3":                          category(colorpicker.ThemeAccent),
		"forms/slider/color-picker-4":                          category(colorpicker.ShelfColors),
		"forms/slider/color-picker-5":                          category(colorpicker.BlueAccent),
		"forms/date-time-picker/4":                             product(datetimepicker.SaleDay),
		"forms/date-time-picker/5":                             order(datetimepicker.PhoneOrder),
		"forms/date-time-picker/7":                             order(datetimepicker.SinceOpening),
		"forms/date-time-picker/8":                             product(datetimepicker.FutureSale),
		"forms/date-time-picker/9":                             product(datetimepicker.SaleDates),
		"forms/date-time-picker/10":                            order(datetimepicker.CarrierHolidays),
		"forms/date-time-picker/11":                            product(datetimepicker.QuarterHours),
		"forms/date-time-picker/12":                            order(datetimepicker.WorkingWeek),
		"forms/field-basics/extra-inputs-1":                    func() resource { return extrainputs.Orders() },
		"forms/field-basics/extra-inputs-2":                    func() resource { return extrainputs.Customers() },
		"forms/field-basics/hidden-1":                          func() resource { return hidden.Orders() },
		"forms/field-basics/hidden-2":                          product(hidden.ManualForm),
		"forms/field-basics/hidden-3":                          order(hidden.CounterForm),
		"forms/text-input/one-time-code-input-3":               inputForm(phone.SubmitCode),
		"forms/checkbox-list/radio-6":                          order(radio.Counter),
		"forms/repeater/13":                                    customer(repeater.LongStreetsForm),
		"forms/repeater/24":                                    customer(repeater.ConfirmedDeletionForm),
		"forms/repeater/29":                                    customer(repeater.CustomerOrdersForm),
		"forms/repeater/30":                                    category(repeater.ManualsForm),
		"forms/repeater/31":                                    order(repeater.StockedItemsForm),
		"forms/rich-editor/3":                                  product(richeditor.ShortToolbarForm),
		"forms/rich-editor/6":                                  product(richeditor.TableToolsForm),
		"forms/rich-editor/7":                                  product(richeditor.BrandColorsForm),
		"forms/rich-editor/9":                                  product(richeditor.PhotographedDescriptionForm),
		"forms/rich-editor/12":                                 order(richeditor.MentionsForm),
		"forms/rich-editor/14":                                 product(richeditor.CalloutsForm),
		"forms/select/5":                                       customer(selects.GroupedCountriesForm),
		"forms/select/7":                                       order(selects.ShippingCountryForm),
		"forms/select/8":                                       order(selects.CarrierCountryForm),
		"forms/select/9":                                       customer(selects.WelcomeNewslettersForm),
		"forms/select/10":                                      order(selects.StatusForUserForm),
		"forms/select/12":                                      customer(selects.OneOrTwoNewslettersForm),
		"forms/select/14":                                      customer(selects.SearchableCountryForm),
		"forms/select/15":                                      order(selects.CustomerLookupForm),
		"forms/select/16":                                      customer(selects.DescribedNewslettersForm),
		"forms/select/17":                                      order(selects.StatusIconsForm),
		"forms/select/18":                                      order(selects.CarrierDeliversForm),
		"forms/select/19":                                      order(selects.CustomerNotFoundForm),
		"forms/select/20":                                      customer(selects.CountryAboveForm),
		"forms/select/preferred":                               customer(selects.LeadingCountriesForm),
		"forms/select/time-zone":                               member(selects.TimeZoneForm),
		"forms/text-input/textarea-4":                          order(textarea.GrowingNotes),
		"forms/text-input/textarea-6":                          order(textarea.PackingNotes),
		"forms/text-input/textarea-7":                          order(textarea.TrimmedNotes),
		"forms/text-input/textarea-8":                          order(textarea.GiftMessage),
		"forms/text-input/textarea-9":                          order(textarea.CleanNotes),
		"forms/text-input/textarea-10":                         order(textarea.DeliveryNotes),
		"forms/text-input/textarea-11":                         order(textarea.Reception),
		"forms/text-input/textarea-12":                         order(textarea.PhoneOrder),
		"forms/date-time-picker/time-picker-3":                 order(timepicker.AfterWork),
		"forms/date-time-picker/time-picker-6":                 order(timepicker.QuarterHours),
		"forms/relationship-select/tree-selects-1":             func() resource { return trees.Categories() },
		"forms/relationship-select/tree-selects-2":             func() resource { return trees.Products() },
		"forms/relationship-select/tree-selects-3":             product(trees.ExpandedCategories),
		"forms/validation/validation-rules-1":                  product(validationrules.SKUForm),
		"forms/layout/compose-6":                               customer(compose.NarrowForm),
		"forms/layout/content-11":                              order(content.DeletionForm),
		"users-and-access/authorization/field-authorization-1": func() resource { return access.Orders() },
		"users-and-access/authorization/field-authorization-2": order(access.Shipment),
		"users-and-access/authorization/field-authorization-3": order(access.StatusSection),
		"users-and-access/authorization/field-authorization-4": order(access.Placement),
		"users-and-access/authorization/field-authorization-5": func() resource { return access.LockDeliveredOrders() },
	} {
		t.Run(id, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, build())
		})
	}
}
