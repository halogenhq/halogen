package scenes

import (
	"testing"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"

	builder "shop/docs/forms/builder/admin"
	checkbox "shop/docs/forms/checkbox/admin"
	colorpicker "shop/docs/forms/color-picker/admin"
	datetimepicker "shop/docs/forms/date-time-picker/admin"
	extrainputs "shop/docs/forms/extra-inputs/admin"
	hidden "shop/docs/forms/hidden/admin"
	phone "shop/docs/forms/one-time-code-input/admin"
	radio "shop/docs/forms/radio/admin"
	repeater "shop/docs/forms/repeater/admin"
	richeditor "shop/docs/forms/rich-editor/admin"
	selects "shop/docs/forms/select/admin"
	textarea "shop/docs/forms/textarea/admin"
	timepicker "shop/docs/forms/time-picker/admin"
	trees "shop/docs/forms/tree-selects/admin"
	validationrules "shop/docs/forms/validation-rules/admin"
	compose "shop/docs/layouts/compose/admin"
	content "shop/docs/layouts/content/admin"
	access "shop/docs/users-and-access/authorization/field-authorization/admin"
)

func TestFormSamplesWithoutPreviewsBoot(t *testing.T) {
	for id, build := range map[string]func() resource{
		"forms/builder/5":             category(builder.PickerForm),
		"forms/checkbox/3":            order(checkbox.WrappedByDefault),
		"forms/checkbox/4":            orderActions(action.NewRecordAction(checkbox.CancelOrder{})),
		"forms/color-picker/3":        category(colorpicker.ThemeAccent),
		"forms/color-picker/4":        category(colorpicker.ShelfColors),
		"forms/color-picker/5":        category(colorpicker.BlueAccent),
		"forms/date-time-picker/4":    product(datetimepicker.SaleDay),
		"forms/date-time-picker/5":    order(datetimepicker.PhoneOrder),
		"forms/date-time-picker/7":    order(datetimepicker.SinceOpening),
		"forms/date-time-picker/8":    product(datetimepicker.FutureSale),
		"forms/date-time-picker/9":    product(datetimepicker.SaleDates),
		"forms/date-time-picker/10":   order(datetimepicker.CarrierHolidays),
		"forms/date-time-picker/11":   product(datetimepicker.QuarterHours),
		"forms/date-time-picker/12":   order(datetimepicker.WorkingWeek),
		"forms/extra-inputs/1":        func() resource { return extrainputs.Orders() },
		"forms/extra-inputs/2":        func() resource { return extrainputs.Customers() },
		"forms/hidden/1":              func() resource { return hidden.Orders() },
		"forms/hidden/2":              product(hidden.ManualForm),
		"forms/hidden/3":              order(hidden.CounterForm),
		"forms/one-time-code-input/3": inputForm(phone.SubmitCode),
		"forms/radio/6":               order(radio.Counter),
		"forms/repeater/13":           customer(repeater.LongStreetsForm),
		"forms/repeater/24":           customer(repeater.ConfirmedDeletionForm),
		"forms/repeater/29":           customer(repeater.CustomerOrdersForm),
		"forms/repeater/30":           category(repeater.ManualsForm),
		"forms/repeater/31":           order(repeater.StockedItemsForm),
		"forms/rich-editor/3":         product(richeditor.ShortToolbarForm),
		"forms/rich-editor/6":         product(richeditor.TableToolsForm),
		"forms/rich-editor/7":         product(richeditor.BrandColorsForm),
		"forms/rich-editor/9":         product(richeditor.PhotographedDescriptionForm),
		"forms/rich-editor/12":        order(richeditor.MentionsForm),
		"forms/rich-editor/14":        product(richeditor.CalloutsForm),
		"forms/select/5":              customer(selects.GroupedCountriesForm),
		"forms/select/7":              order(selects.ShippingCountryForm),
		"forms/select/8":              order(selects.CarrierCountryForm),
		"forms/select/9":              customer(selects.WelcomeNewslettersForm),
		"forms/select/10":             order(selects.StatusForUserForm),
		"forms/select/12":             customer(selects.OneOrTwoNewslettersForm),
		"forms/select/14":             customer(selects.SearchableCountryForm),
		"forms/select/15":             order(selects.CustomerLookupForm),
		"forms/select/16":             customer(selects.DescribedNewslettersForm),
		"forms/select/17":             order(selects.StatusIconsForm),
		"forms/select/18":             order(selects.CarrierDeliversForm),
		"forms/select/19":             order(selects.CustomerNotFoundForm),
		"forms/select/20":             customer(selects.CountryAboveForm),
		"forms/select/preferred":      customer(selects.LeadingCountriesForm),
		"forms/select/time-zone":      member(selects.TimeZoneForm),
		"forms/textarea/4":            order(textarea.GrowingNotes),
		"forms/textarea/6":            order(textarea.PackingNotes),
		"forms/textarea/7":            order(textarea.TrimmedNotes),
		"forms/textarea/8":            order(textarea.GiftMessage),
		"forms/textarea/9":            order(textarea.CleanNotes),
		"forms/textarea/10":           order(textarea.DeliveryNotes),
		"forms/textarea/11":           order(textarea.Reception),
		"forms/textarea/12":           order(textarea.PhoneOrder),
		"forms/time-picker/3":         order(timepicker.AfterWork),
		"forms/time-picker/6":         order(timepicker.QuarterHours),
		"forms/tree-selects/1":        func() resource { return trees.Categories() },
		"forms/tree-selects/2":        func() resource { return trees.Products() },
		"forms/tree-selects/3":        product(trees.ExpandedCategories),
		"forms/validation-rules/1":    product(validationrules.SKUForm),
		"layouts/compose/6":           customer(compose.NarrowForm),
		"layouts/content/11":          order(content.DeletionForm),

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
