// Package scenes holds the Go samples of the docs to their frozen previews in
// conformance/previews, which every implementation compares with and Rust's writes:
// what each previewed sample builds with Go's builders, a form, the fields of
// an input struct, a table, an infolist, a record action, a resource's page,
// a widget's content or a notification's toast, is that part of the preview
// of its region's ID.
package scenes

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"maps"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/database/factories"
	bulkactions "shop/docs/actions/bulk-actions/admin"
	writeanaction "shop/docs/actions/index/admin"
	triggers "shop/docs/actions/index/triggers"
	modals "shop/docs/actions/modals/admin"
	modalsappearance "shop/docs/actions/modals/appearance"
	confirmation "shop/docs/actions/modals/confirmation"
	modalsfixed "shop/docs/actions/modals/fixed"
	modalsfooter "shop/docs/actions/modals/footer"
	placingactions "shop/docs/actions/placing-actions/admin"
	urlactions "shop/docs/actions/placing-actions/urlactions"
	ratelimits "shop/docs/actions/queued-actions/ratelimits"
	builtinactions "shop/docs/actions/reference/builtinactions"
	resultsactions "shop/docs/actions/results/admin"
	checkboxlist "shop/docs/forms/checkbox-list/admin"
	radio "shop/docs/forms/checkbox-list/radio/admin"
	togglebuttons "shop/docs/forms/checkbox-list/toggle-buttons/admin"
	datetimepicker "shop/docs/forms/date-time-picker/admin"
	daterangepicker "shop/docs/forms/date-time-picker/date-range-picker/admin"
	timepicker "shop/docs/forms/date-time-picker/time-picker/admin"
	expressions "shop/docs/forms/expressions/admin"
	livefields "shop/docs/forms/expressions/live-fields/admin"
	fieldbasics "shop/docs/forms/field-basics/admin"
	formactions "shop/docs/forms/field-basics/form-actions/admin"
	fileupload "shop/docs/forms/file-upload/admin"
	formsindex "shop/docs/forms/index/admin"
	formstate "shop/docs/forms/index/form-state/admin"
	compose "shop/docs/forms/layout/compose/admin"
	content "shop/docs/forms/layout/content/admin"
	fusedgroup "shop/docs/forms/layout/fused-group/admin"
	gridandflex "shop/docs/forms/layout/grid-and-flex/admin"
	relationshipselect "shop/docs/forms/relationship-select/admin"
	morphtoselect "shop/docs/forms/relationship-select/morph-to-select/admin"
	morphmodels "shop/docs/forms/relationship-select/morph-to-select/models"
	treeselects "shop/docs/forms/relationship-select/tree-selects/admin"
	repeater "shop/docs/forms/repeater/admin"
	builder "shop/docs/forms/repeater/builder/admin"
	"shop/docs/forms/repeater/guides"
	"shop/docs/forms/repeater/suppliers"
	richeditor "shop/docs/forms/rich-editor/admin"
	codeeditor "shop/docs/forms/rich-editor/code-editor/admin"
	markdowneditor "shop/docs/forms/rich-editor/markdown-editor/admin"
	sectionandfieldset "shop/docs/forms/sections/admin"
	layouttabs "shop/docs/forms/sections/tabs/admin"
	wizard "shop/docs/forms/sections/wizard/admin"
	selects "shop/docs/forms/select/admin"
	slider "shop/docs/forms/slider/admin"
	colorpicker "shop/docs/forms/slider/color-picker/admin"
	iconpicker "shop/docs/forms/slider/icon-picker/admin"
	phoneinput "shop/docs/forms/slider/phone-input/admin"
	tagsinput "shop/docs/forms/tags-input/admin"
	keyvalue "shop/docs/forms/tags-input/key-value/admin"
	textinput "shop/docs/forms/text-input/admin"
	phone "shop/docs/forms/text-input/one-time-code-input/admin"
	textarea "shop/docs/forms/text-input/textarea/admin"
	toggle "shop/docs/forms/toggle/admin"
	checkbox "shop/docs/forms/toggle/checkbox/admin"
	validation "shop/docs/forms/validation/admin"
	entrybasics "shop/docs/infolists/entry-basics/admin"
	fileentry "shop/docs/infolists/file-entry/admin"
	iconentry "shop/docs/infolists/icon-entry/admin"
	colorentry "shop/docs/infolists/icon-entry/colors/admin"
	imageentry "shop/docs/infolists/icon-entry/photos/admin"
	infolistsindex "shop/docs/infolists/index/admin"
	repeatableentry "shop/docs/infolists/repeatable-entry/admin"
	textentry "shop/docs/infolists/text-entry/admin"
	placedcolumn "shop/docs/panels/languages/time-zones/column"
	databasenotifications "shop/docs/panels/notifications/database/admin"
	notificationoptions "shop/docs/panels/notifications/reference/notifications"
	livedata "shop/docs/panels/realtime/live-data/admin"
	definition "shop/docs/resources/definition/admin"
	drafts "shop/docs/resources/drafts-and-publishing/admin"
	resources "shop/docs/resources/index/admin"
	teamresource "shop/docs/resources/labels-and-urls/admin"
	ordertitle "shop/docs/resources/labels-and-urls/title"
	filledorder "shop/docs/resources/lifecycle-hooks/filled"
	listpageactions "shop/docs/resources/pages/actions"
	createpage "shop/docs/resources/pages/create-page/admin"
	editpage "shop/docs/resources/pages/edit-page/admin"
	emptyorders "shop/docs/resources/pages/emptystate"
	simpleresources "shop/docs/resources/pages/simple-resources/admin"
	listpagetabs "shop/docs/resources/pages/tabs"
	viewpage "shop/docs/resources/pages/view-page/admin"
	viewpageheader "shop/docs/resources/pages/view-page/header"
	viewpagereading "shop/docs/resources/pages/view-page/reading"
	wideorders "shop/docs/resources/pages/width"
	softdeletes "shop/docs/resources/soft-deletes/admin"
	deletedproducts "shop/docs/resources/soft-deletes/trashed-filter/admin"
	board "shop/docs/tables/board/admin"
	calendar "shop/docs/tables/calendar/admin"
	columnbasics "shop/docs/tables/column-basics/admin"
	columncounts "shop/docs/tables/column-basics/counts/admin"
	clientside "shop/docs/tables/custom-data/client-side/admin"
	editablecells "shop/docs/tables/editable-cells/admin"
	checkboxcolumn "shop/docs/tables/editable-cells/checkbox-column/admin"
	selectcolumn "shop/docs/tables/editable-cells/select-column/admin"
	textinputcolumn "shop/docs/tables/editable-cells/text-input-column/admin"
	togglecolumn "shop/docs/tables/editable-cells/toggle-column/admin"
	filterbasics "shop/docs/tables/filters/admin"
	datefilter "shop/docs/tables/filters/date-filter/admin"
	filterlayout "shop/docs/tables/filters/filter-layout/admin"
	querybuilder "shop/docs/tables/filters/query-builder/admin"
	queryfilter "shop/docs/tables/filters/query-filter/admin"
	pricefilter "shop/docs/tables/filters/query-filter/price"
	relatedfilter "shop/docs/tables/filters/query-filter/related"
	selectfilter "shop/docs/tables/filters/select-filter/admin"
	ternaryfilter "shop/docs/tables/filters/ternary-filter/admin"
	grouping "shop/docs/tables/grouping/admin"
	summaries "shop/docs/tables/grouping/summaries/admin"
	iconcolumn "shop/docs/tables/icon-column/admin"
	colorcolumn "shop/docs/tables/icon-column/color-column/admin"
	imagecolumn "shop/docs/tables/icon-column/image-column/admin"
	imagephotos "shop/docs/tables/icon-column/image-column/photos/admin"
	progresscolumn "shop/docs/tables/icon-column/progress-column/admin"
	tablesindex "shop/docs/tables/index/admin"
	tablelayout "shop/docs/tables/layout/admin"
	productcards "shop/docs/tables/layout/cards"
	emptyaction "shop/docs/tables/layout/empty-state/action"
	emptystate "shop/docs/tables/layout/empty-state/admin"
	planner "shop/docs/tables/planner/admin"
	relationshipcolumns "shop/docs/tables/relationship-columns/admin"
	reordering "shop/docs/tables/reordering/admin"
	savedviews "shop/docs/tables/saved-views/admin"
	tabs "shop/docs/tables/saved-views/tabs/admin"
	tablesearch "shop/docs/tables/search/admin"
	pagination "shop/docs/tables/search/pagination/admin"
	sorts "shop/docs/tables/search/sort/admin"
	textcolumn "shop/docs/tables/text-column/admin"
	textformatting "shop/docs/tables/text-column/text-formatting/admin"
	tree "shop/docs/tables/tree/admin"
	ordersaccess "shop/docs/users-and-access/authorization/admin"
	fieldaccess "shop/docs/users-and-access/authorization/field-authorization/admin"
	impersonation "shop/docs/users-and-access/impersonation/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)

// The previewed samples' frozen schemas, by their regions' IDs, read where they live.
var previews = filepath.Join("..", "..", "..", "..", "..", "conformance", "previews")

// Each previewed Go sample by its ID: the resource whose form, table or infolist it declares, or that lists its action.
var scenes = map[string]func() resource{
	"forms/layout/grid-and-flex-1":  func() resource { return gridandflex.Customers() },
	"forms/layout/grid-and-flex-2":  product(gridandflex.NameAndSKUForm),
	"forms/layout/grid-and-flex-4":  product(gridandflex.SidebarForm),
	"forms/layout/fused-group-1":    customer(fusedgroup.LocationForm),
	"forms/layout/compose-2":        order(compose.ThreeColumns),
	"forms/layout/compose-3":        customer(compose.ResponsiveContact),
	"forms/layout/compose-5":        customer(compose.Contact),
	"forms/layout/compose-7":        product(compose.Contents),
	"forms/layout/content-4":        order(content.AddressWarningForm),
	"forms/layout/content-5":        order(content.GiftForm),
	"forms/layout/content-7":        order(content.CopyBelowForm),
	"forms/layout/content-8":        order(content.CopyBesideForm),
	"forms/layout/content-9":        customer(content.AddressesForm),
	"forms/layout/content-10":       order(content.RefundPolicyForm),
	"forms/layout/content-11":       order(content.DeletionForm),
	"forms/layout/content-12":       order(content.PackingStepsForm),
	"forms/sections/1":              func() resource { return sectionandfieldset.Customers() },
	"forms/sections/5":              customer(sectionandfieldset.CompactForm),
	"forms/sections/6":              customer(sectionandfieldset.SecondaryForm),
	"forms/sections/7":              customer(sectionandfieldset.CollapsibleForm),
	"forms/sections/8":              customer(sectionandfieldset.CollapsedForm),
	"forms/sections/9":              customer(sectionandfieldset.FieldsetForm),
	"forms/sections/10":             customer(sectionandfieldset.BorderlessForm),
	"forms/sections/header-actions": order(sectionandfieldset.NumberForm),
	"forms/sections/15":             order(sectionandfieldset.OrderCustomerForm),
	"forms/sections/tabs-1":         product(layouttabs.TabbedForm),
	"forms/sections/tabs-3":         product(layouttabs.PricingFirstForm),
	"forms/sections/tabs-4":         product(layouttabs.UnboxedTabsForm),
	"forms/sections/tabs-7":         product(layouttabs.PublicDetailsForm),
	"forms/sections/tabs-8":         order(layouttabs.ItemsTabForm),
	"forms/sections/wizard-1":       order(wizard.OrderForm),
	"forms/sections/wizard-2":       order(wizard.ReviewFirstForm),

	"forms/checkbox-list/radio-3":                func() resource { return radio.Orders() },
	"forms/checkbox-list/radio-4":                order(radio.Shipping),
	"forms/checkbox-list/radio-5":                order(radio.Wrapping),
	"forms/checkbox-list/radio-default":          order(radio.StandardFirst),
	"forms/checkbox-list/radio-7":                order(radio.DeliveryTimes),
	"forms/checkbox-list/radio-cards":            order(radio.MethodCards),
	"forms/checkbox-list/radio-8":                order(radio.DeliveryOnly),
	"forms/checkbox-list/radio-9":                order(radio.SingleRow),
	"forms/checkbox-list/radio-10":               order(radio.StatusColumns),
	"forms/checkbox-list/radio-11":               order(radio.DownColumns),
	"forms/checkbox-list/toggle-buttons-3":       func() resource { return togglebuttons.Orders() },
	"forms/checkbox-list/toggle-buttons-default": product(togglebuttons.DraftFirst),
	"forms/checkbox-list/toggle-buttons-4":       order(togglebuttons.GiftWrap),
	"forms/checkbox-list/toggle-buttons-5":       customer(togglebuttons.Newsletters),
	"forms/checkbox-list/toggle-buttons-6":       product(togglebuttons.ColoredButtons),
	"forms/checkbox-list/toggle-buttons-7":       product(togglebuttons.StatusIcons),
	"forms/checkbox-list/toggle-buttons-8":       customer(togglebuttons.CompactChoices),
	"forms/checkbox-list/toggle-buttons-9":       order(togglebuttons.CarrierUpdates),
	"forms/checkbox-list/toggle-buttons-10":      product(togglebuttons.GroupedStatus),
	"forms/checkbox-list/toggle-buttons-11":      order(togglebuttons.StatusColumns),
	"forms/checkbox-list/toggle-buttons-12":      order(togglebuttons.DownColumns),
	"forms/checkbox-list/toggle-buttons-13":      product(togglebuttons.LargeChoices),
	"forms/checkbox-list/toggle-buttons-14":      product(togglebuttons.WideChoices),

	"forms/repeater/1":                  func() resource { return repeater.Customers() },
	"forms/repeater/columns":            customer(repeater.TwoColumnAddressesForm),
	"forms/repeater/8":                  customer(repeater.AddressGridForm),
	"forms/repeater/7":                  guide(guides.LinksForm),
	"forms/repeater/table-columns":      guide(guides.LinkColumnsForm),
	"forms/repeater/10":                 customer(repeater.CompactAddressesForm),
	"forms/repeater/11":                 customer(repeater.LabelledAddressesForm),
	"forms/repeater/12":                 customer(repeater.NumberedAddressesForm),
	"forms/repeater/14":                 customer(repeater.AddAddressForm),
	"forms/repeater/16":                 customer(repeater.InsertAddressForm),
	"forms/repeater/17":                 customer(repeater.OneOrTwoAddressesForm),
	"forms/repeater/default-items":      customer(repeater.TwoEmptyAddressesForm),
	"forms/repeater/19":                 customer(repeater.CopyAddressForm),
	"forms/repeater/20":                 customer(repeater.CollapsibleAddressesForm),
	"forms/repeater/21":                 customer(repeater.CollapsedAddressesForm),
	"forms/repeater/22":                 customer(repeater.KnownAddressesForm),
	"forms/repeater/24":                 customer(repeater.ConfirmedDeletionForm),
	"forms/repeater/25":                 customer(repeater.CopyStreetForm),
	"forms/repeater/26":                 customer(repeater.SettledOrderForm),
	"forms/repeater/27":                 customer(repeater.DraggedAddressesForm),
	"forms/repeater/29":                 customer(repeater.CustomerOrdersForm),
	"forms/repeater/9":                  guide(guides.TipsForm),
	"forms/repeater/28":                 order(repeater.ItemsForm),
	"forms/repeater/30":                 category(repeater.ManualsForm),
	"forms/repeater/join-rows":          supplier(suppliers.ProductsForm),
	"forms/repeater/builder-1":          func() resource { return builder.Categories() },
	"forms/repeater/builder-columns":    category(builder.TwoColumnProductForm),
	"forms/repeater/builder-labels":     category(builder.LabelledBlocksForm),
	"forms/repeater/builder-previews":   category(builder.PreviewedBlocksForm),
	"forms/repeater/builder-groups":     category(builder.GroupedBlocksForm),
	"forms/repeater/builder-searchable": category(builder.SearchableBlocksForm),
	"forms/repeater/builder-counts":     category(builder.CountedBlocksForm),
	"forms/repeater/builder-adding":     category(builder.AddBlockForm),
	"forms/repeater/builder-actions":    category(builder.CopiedBlocksForm),
	"forms/repeater/builder-collapsed":  category(builder.CollapsedBlocksForm),
	"forms/repeater/builder-fixed":      category(builder.FixedBlocksForm),

	"forms/toggle/checkbox-1":                               func() resource { return checkbox.Orders() },
	"forms/toggle/checkbox-3":                               order(checkbox.WrappedByDefault),
	"forms/date-time-picker/1":                              func() resource { return datetimepicker.Orders() },
	"forms/date-time-picker/3":                              customer(datetimepicker.BirthdayForm),
	"forms/date-time-picker/6":                              order(datetimepicker.WarehouseForm),
	"forms/date-time-picker/without-seconds":                order(datetimepicker.WholeMinutesForm),
	"forms/date-time-picker/7":                              product(datetimepicker.NovemberSaleForm),
	"forms/date-time-picker/10":                             order(datetimepicker.CarrierHolidaysForm),
	"forms/date-time-picker/11":                             product(datetimepicker.QuarterHoursForm),
	"forms/date-time-picker/12":                             order(datetimepicker.WorkingWeekForm),
	"forms/date-time-picker/prefix-icon":                    order(datetimepicker.ShippedIconForm),
	"forms/date-time-picker/suffix-icon":                    order(datetimepicker.ShippedSuffixForm),
	"forms/date-time-picker/native":                         order(datetimepicker.NativeForm),
	"forms/date-time-picker/time-picker-1":                  order(timepicker.DeliveryTimeForm),
	"forms/date-time-picker/time-picker-4":                  order(timepicker.WholeMinutesForm),
	"forms/date-time-picker/time-picker-bounds":             order(timepicker.CourierHoursForm),
	"forms/date-time-picker/time-picker-7":                  order(timepicker.NativeTimeForm),
	"forms/date-time-picker/time-picker-3":                  order(timepicker.AfterWorkForm),
	"forms/date-time-picker/date-range-picker-1":            func() resource { return daterangepicker.Products() },
	"forms/date-time-picker/date-range-picker-3":            product(daterangepicker.SaleWindowForm),
	"forms/date-time-picker/date-range-picker-end-labels":   product(daterangepicker.SaleEndsForm),
	"forms/date-time-picker/date-range-picker-4":            product(daterangepicker.SaleHelpForm),
	"forms/date-time-picker/date-range-picker-5":            product(daterangepicker.RequiredSaleForm),
	"forms/date-time-picker/date-range-picker-6":            product(daterangepicker.SaleDaysForm),
	"forms/date-time-picker/date-range-picker-7":            product(daterangepicker.SaleMinutesForm),
	"forms/date-time-picker/date-range-picker-9":            product(daterangepicker.NewYorkSaleForm),
	"forms/date-time-picker/date-range-picker-limits":       product(daterangepicker.NovemberSaleForm),
	"forms/date-time-picker/date-range-picker-minutes-step": product(daterangepicker.QuarterHourSaleForm),
	"forms/date-time-picker/date-range-picker-calendar":     product(daterangepicker.SaleCalendarForm),
	"forms/date-time-picker/date-range-picker-12":           product(daterangepicker.PricedSaleForm),
	"forms/slider/1":                                        func() resource { return slider.Customers() },
	"forms/slider/3":                                        customer(slider.DiscountRangeForm),
	"forms/slider/4":                                        product(slider.StockLevelsForm),
	"forms/icon-picker/1":                                   func() resource { return iconpicker.Categories() },
	"forms/icon-picker/only":                                category(iconpicker.GadgetIconForm),
	"forms/icon-picker/default":                             category(iconpicker.PackageIconForm),
	"forms/phone-input/1":                                   func() resource { return phoneinput.Customers() },
	"forms/phone-input/only":                                customer(phoneinput.DeliveryPhoneForm),
	"forms/phone-input/national":                            customer(phoneinput.NationalPhoneForm),
	"forms/slider/color-picker-1":                           func() resource { return colorpicker.Categories() },
	"forms/slider/color-picker-3":                           category(colorpicker.OklchAccentForm),
	"forms/slider/color-picker-alpha":                       category(colorpicker.TranslucentAccentForm),
	"forms/slider/color-picker-4":                           category(colorpicker.ShelfColorsForm),
	"forms/slider/color-picker-5":                           category(colorpicker.BlueAccentForm),
	"forms/tags-input/1":                                    func() resource { return tagsinput.Customers() },
	"forms/tags-input/3":                                    product(tagsinput.KeywordsForm),
	"forms/tags-input/suggestions":                          customer(tagsinput.SuggestedTagsForm),
	"forms/tags-input/default":                              customer(tagsinput.WholesaleTagsForm),
	"forms/tags-input/5":                                    customer(tagsinput.HashTagsForm),
	"forms/tags-input/6":                                    customer(tagsinput.CustomerTagsForm),
	"forms/tags-input/7":                                    customer(tagsinput.ColoredTagsForm),
	"forms/tags-input/9":                                    customer(tagsinput.OrderedTagsForm),
	"forms/tags-input/10":                                   customer(tagsinput.DraggedTagsForm),
	"forms/tags-input/key-value-1":                          func() resource { return keyvalue.Products() },
	"forms/tags-input/key-value-labels":                     product(keyvalue.NamedSpecificationsForm),
	"forms/tags-input/key-value-3":                          product(keyvalue.FixedSpecificationsForm),
	"forms/tags-input/key-value-fixed-values":               product(keyvalue.LockedValuesForm),
	"forms/tags-input/key-value-support-hours":              setting(keyvalue.SupportHoursForm),
	"forms/file-upload/1":                                   func() resource { return fileupload.Products() },
	"forms/file-upload/list":                                product(fileupload.PhotosForm),
	"forms/file-upload/sizes":                               product(fileupload.ManualSizeForm),
	"forms/file-upload/count":                               product(fileupload.PhotoCountForm),
	"forms/file-upload/avatar":                              category(fileupload.RoundImageForm),
	"forms/file-upload/4":                                   category(fileupload.BannerShapeForm),
	"forms/file-upload/image-dimensions":                    category(fileupload.SizedImageForm),
	"forms/file-upload/reorderable":                         product(fileupload.OrderedPhotosForm),
	"forms/file-upload/5":                                   product(fileupload.DraggedPhotosForm),
	"forms/file-upload/grid":                                product(fileupload.PhotoGridForm),
	"forms/file-upload/links":                               product(fileupload.LinkedManualForm),
	"forms/file-upload/without-deleting":                    product(fileupload.KeptManualForm),
	"forms/file-upload/file-names":                          product(fileupload.OriginalNameForm),
	"forms/text-input/textarea-1":                           func() resource { return textarea.Orders() },
	"forms/text-input/textarea-3":                           order(textarea.FiveLines),
	"forms/text-input/textarea-5":                           order(textarea.NarrowNotes),

	"actions/index/write-an-action-3":                           func() resource { return writeanaction.Orders() },
	"actions/index/resource-headers":                            orderActions(placingactions.EditHeader()...),
	"actions/built-in-actions/customize":                        orderActions(builtinactions.DiscardOrder()),
	"actions/index/trigger-label":                               orderActions(triggers.Ship()),
	"actions/index/trigger-size":                                orderActions(triggers.CompactShip()),
	"actions/index/labeled-from":                                func() resource { return triggers.NarrowOrders() },
	"actions/index/count-badge":                                 orderActions(triggers.BetaShip()),
	"actions/index/group-trigger":                               func() resource { return shippable(triggers.OrderDocuments()) },
	"actions/index/button-group":                                func() resource { return triggers.JoinedOrders() },
	"actions/placing-actions/1":                                 func() resource { return placingactions.Orders(shop.Customers()) },
	"actions/placing-actions/url-actions-1":                     func() resource { return urlactions.Customers(shop.Orders()) },
	"actions/reference/built-in-actions-1":                      func() resource { return shippable(builtinactions.OrderActions(shop.Orders())) },
	"actions/reference/built-in-actions-2":                      func() resource { return builtinactions.ProductActions(shop.Products()) },
	"actions/index/trigger-styles":                              orderActions(triggers.HeaderActions()...),
	"actions/modals/appearance":                                 orderActions(action.NewRecordAction(modalsappearance.MarkAsShipped{})),
	"actions/modals/slide-over":                                 productActions(modals.RestockFromTheSide()),
	"actions/bulk-actions/2":                                    func() resource { return readable(bulkactions.Orders().RecordActions()) },
	"actions/bulk-actions/3":                                    productToolbar(action.NewBulkAction(bulkactions.PutOnSale{})),
	"actions/modals/1":                                          productActions(action.NewRecordAction(modals.Restock{})),
	"actions/modals/3":                                          orderActions(action.NewRecordAction(modalsfixed.ChangeCustomer{})),
	"actions/modals/4":                                          productActions(action.NewRecordAction(modals.AddPhotos{})),
	"actions/modals/5":                                          customerActions(action.NewRecordAction(modals.TakePhoneOrder{})),
	"actions/modals/6":                                          productActions(modalsfooter.RestockOrActivate()),
	"actions/placing-actions/2":                                 orderToolbar(action.NewResourceAction(placingactions.CancelStaleOrders{})),
	"forms/checkbox-list/3":                                     func() resource { return checkboxlist.Customers() },
	"forms/checkbox-list/4":                                     customer(checkboxlist.EnumNewslettersForm),
	"forms/checkbox-list/5":                                     customer(checkboxlist.SignedUpForm),
	"forms/checkbox-list/6":                                     customer(checkboxlist.DescribedNewslettersForm),
	"forms/checkbox-list/7":                                     customer(checkboxlist.WishlistNewslettersForm),
	"forms/checkbox-list/8":                                     customer(checkboxlist.TwoNewslettersForm),
	"forms/checkbox-list/9":                                     customer(checkboxlist.NewsletterColumnsForm),
	"forms/checkbox-list/10":                                    product(checkboxlist.TagsForm),
	"forms/checkbox-list/option-groups":                         customer(checkboxlist.GroupedNewslettersForm),
	"forms/checkbox-list/bulk-toggleable":                       customer(checkboxlist.AllNewslettersForm),
	"forms/checkbox-list/cards":                                 customer(checkboxlist.NewsletterCardsForm),
	"forms/checkbox-list/columns":                               customer(checkboxlist.TwoColumnsForm),
	"forms/checkbox-list/grid-direction":                        customer(checkboxlist.DownColumnsForm),
	"forms/expressions/1":                                       func() resource { return expressions.Orders() },
	"forms/expressions/filled":                                  product(expressions.SaleForm),
	"forms/expressions/compare-fields":                          product(expressions.SalePriceForm),
	"forms/expressions/count-gt":                                customer(expressions.NewslettersForm),
	"forms/expressions/2":                                       product(expressions.FeaturedForm),
	"forms/expressions/3":                                       order(expressions.CancelledNotesForm),
	"forms/expressions/disabled-when":                           order(expressions.LockedMethodForm),
	"forms/expressions/5":                                       product(expressions.StockForm),
	"forms/expressions/live-fields-1":                           func() resource { return livefields.Orders() },
	"forms/expressions/running-total":                           order(livefields.TotalForm),
	"forms/fields/guidance":                                     product(fieldbasics.ShelfLabel),
	"forms/fields/live-validation":                              customer(fieldbasics.ValidationTiming),
	"forms/fields/gifts":                                        order(fieldbasics.GiftMessage),
	"forms/field-basics/10":                                     order(fieldbasics.ExplainedNumberForm),
	"forms/field-basics/17":                                     product(fieldbasics.DraftStatusForm),
	"forms/field-basics/24":                                     product(fieldbasics.FocusedNameForm),
	"forms/field-basics/29":                                     order(fieldbasics.CustomerCountryForm),
	"forms/field-basics/form-actions-2":                         order(formactions.CountryAction),
	"forms/field-basics/form-actions-3":                         order(formactions.OrderActionsForm),
	"forms/text-input/21":                                       customer(textinput.CopyablePhoneForm),
	"forms/text-input/22":                                       product(textinput.NormalizedSKUForm),
	"forms/text-input/26":                                       customer(textinput.SuggestedCountryForm),
	"forms/text-input/pattern":                                  product(textinput.SKUFormat),
	"forms/text-input/32":                                       product(textinput.SlugForm),
	"forms/text-input/34":                                       customer(textinput.CountryDefaultForm),
	"forms/text-input/textarea-4":                               order(textarea.GrowingNotes),
	"forms/text-input/textarea-11":                              order(textarea.Reception),
	"forms/field-basics/1":                                      func() resource { return fieldbasics.Products() },
	"forms/field-basics/2":                                      order(fieldbasics.OrderNumberForm),
	"forms/field-basics/3":                                      product(fieldbasics.NameSectionForm),
	"forms/field-basics/4":                                      customer(fieldbasics.InlinePhoneForm),
	"forms/field-basics/5":                                      customer(fieldbasics.PhonePlaceholderForm),
	"forms/field-basics/6":                                      product(fieldbasics.StockHelpForm),
	"forms/field-basics/7":                                      order(fieldbasics.ShippingCountryHintForm),
	"forms/field-basics/8":                                      order(fieldbasics.StoreNumberForm),
	"forms/field-basics/9":                                      product(fieldbasics.PriceHintForm),
	"forms/field-basics/11":                                     product(fieldbasics.PublicNameForm),
	"forms/field-basics/12":                                     product(fieldbasics.SKUCountForm),
	"forms/field-basics/13":                                     customer(fieldbasics.NameForm),
	"forms/field-basics/14":                                     order(fieldbasics.NumberOnCreateForm),
	"forms/field-basics/15":                                     category(fieldbasics.UnmarkedNameForm),
	"forms/field-basics/21":                                     product(fieldbasics.DisabledSKUForm),
	"forms/field-basics/22":                                     order(fieldbasics.CustomerOnCreateForm),
	"forms/field-basics/23":                                     order(fieldbasics.PaidTotalForm),
	"forms/field-basics/25":                                     order(fieldbasics.SpannedForm),
	"forms/field-basics/26":                                     order(fieldbasics.FullRowNotesForm),
	"forms/field-basics/27":                                     order(fieldbasics.TotalOnTheRightForm),
	"forms/field-basics/28":                                     order(fieldbasics.TotalFirstForm),
	"forms/field-basics/30":                                     product(fieldbasics.CopyCode),
	"forms/index/2":                                             func() resource { return formsindex.Customers() },
	"forms/index/form-state-1":                                  product(formstate.ProductCode),
	"forms/form-actions/columns":                                order(formactions.NumberAndCopy),
	"forms/rich-editor/1":                                       func() resource { return richeditor.Products() },
	"forms/rich-editor/3":                                       product(richeditor.ShortToolbarForm),
	"forms/rich-editor/4":                                       product(richeditor.MenusForm),
	"forms/rich-editor/5":                                       product(richeditor.PlainScriptForm),
	"forms/rich-editor/6":                                       product(richeditor.TableToolsForm),
	"forms/rich-editor/7":                                       product(richeditor.BrandColorsForm),
	"forms/rich-editor/8":                                       product(richeditor.SizedDescriptionForm),
	"forms/rich-editor/11":                                      product(richeditor.CardsForm),
	"forms/rich-editor/code-editor-1":                           func() resource { return codeeditor.Products() },
	"forms/rich-editor/code-editor-language":                    product(codeeditor.JSONForm),
	"forms/rich-editor/code-editor-3":                           product(codeeditor.StructuredDataForm),
	"forms/rich-editor/markdown-editor-1":                       func() resource { return markdowneditor.Orders() },
	"forms/rich-editor/markdown-editor-toolbar":                 order(markdowneditor.ShortToolbarForm),
	"forms/rich-editor/markdown-editor-3":                       order(markdowneditor.NotesWithoutTablesForm),
	"forms/rich-editor/markdown-editor-4":                       order(markdowneditor.SizedNotesForm),
	"forms/rich-editor/markdown-editor-5":                       order(markdowneditor.PhotographedNotesForm),
	"forms/rich-editor/markdown-editor-6":                       order(markdowneditor.GiftWrapNotesForm),
	"forms/relationship-select/1":                               func() resource { return relationshipselect.Orders() },
	"forms/relationship-select/default":                         product(relationshipselect.AudioFirstForm),
	"forms/relationship-select/4":                               product(relationshipselect.LinkedTagsForm),
	"forms/relationship-select/5":                               product(relationshipselect.CategoryForm),
	"forms/relationship-select/8":                               order(relationshipselect.LabelledCustomerForm),
	"forms/relationship-select/9":                               order(relationshipselect.DescribedCustomerForm),
	"forms/relationship-select/10":                              product(relationshipselect.PicturedCategoryForm),
	"forms/relationship-select/tree-selects-3":                  product(treeselects.ExpandedCategories),
	"forms/relationship-select/morph-to-select-banner-form":     banner(morphtoselect.BannerForm),
	"forms/relationship-select/morph-to-select-active-products": banner(morphtoselect.ActiveProductsForm),
	"forms/select/3":                                            func() resource { return selects.Orders() },
	"forms/select/4":                                            order(selects.StatusForm),
	"forms/select/6":                                            product(selects.FeaturedForm),
	"forms/select/11":                                           customer(selects.NewslettersForm),
	"forms/select/country":                                      customer(selects.CountryCodeForm),
	"forms/select/only":                                         member(selects.LanguageForm),
	"forms/select/13":                                           customer(selects.OrderedNewslettersForm),
	"forms/select/5":                                            customer(selects.GroupedCountriesForm),
	"forms/select/preferred":                                    customer(selects.LeadingCountriesForm),
	"forms/select/14":                                           customer(selects.SearchableCountryForm),
	"forms/select/16":                                           customer(selects.DescribedNewslettersForm),
	"forms/select/17":                                           order(selects.StatusIconsForm),
	"forms/select/18":                                           order(selects.CarrierDeliversForm),
	"forms/select/placeholder":                                  customer(selects.StateForm),
	"forms/select/empty-message":                                customer(selects.RegionMessagesForm),
	"forms/select/distinct-sibling-options":                     customer(selects.AddressLabelsForm),
	"forms/select/dependent":                                    customer(selects.AddressForm),
	"forms/select/22":                                           customer(selects.DiscountSuffixForm),
	"forms/select/23":                                           order(selects.TruckBeforeStatusForm),
	"forms/text-input/1":                                        func() resource { return textinput.Customers() },
	"forms/text-input/17":                                       order(textinput.NumberForm),
	"forms/text-input/18":                                       product(textinput.UnitsForm),
	"forms/text-input/19":                                       customer(textinput.EmailIconForm),
	"forms/text-input/20":                                       customer(textinput.CountryIconForm),
	"forms/text-input/23":                                       product(textinput.GeneratedSlugForm),
	"forms/text-input/24":                                       product(textinput.DollarsForm),
	"forms/toggle/1":                                            func() resource { return toggle.Products() },
	"forms/toggle/3":                                            product(toggle.FeaturedForm),
	"forms/toggle/5":                                            product(toggle.StarredForm),
	"forms/toggle/6":                                            product(toggle.ColoredForm),
	"forms/toggle/7":                                            product(toggle.LabelAboveForm),
	"forms/validation/1":                                        func() resource { return validation.Products() },
	"forms/validation/2":                                        order(validation.ShippedAtForm),
	"forms/validation/required-with":                            product(validation.SaleForm),
	"forms/validation/required-if-accepted":                     order(validation.GiftForm),
	"forms/validation/characters":                               product(validation.PlainSKUForm),
	"forms/validation/4":                                        category(validation.TopLevelNameForm),
	"forms/validation/7":                                        order(validation.ShipDateForm),
	"infolists/index/2":                                         func() resource { return infolistsindex.Products() },
	"infolists/entry-basics/1":                                  productInfolist(entrybasics.ProductInfolist),
	"infolists/entry-basics/2":                                  productInfolist(entrybasics.SKUInfolist),
	"infolists/entry-basics/3":                                  orderInfolist(entrybasics.ShipmentInfolist),
	"infolists/entry-basics/4":                                  productInfolist(entrybasics.NameBesidePriceInfolist),
	"infolists/entry-basics/5":                                  productInfolist(entrybasics.NameInSecondColumnInfolist),
	"infolists/entry-basics/6":                                  productInfolist(entrybasics.NameFirstInfolist),
	"infolists/entry-basics/7":                                  customerInfolist(entrybasics.EmailInfolist),
	"infolists/entry-basics/16":                                 productInfolist(entrybasics.ThreeColumnsInfolist),
	"infolists/entry-basics/17":                                 productInfolist(entrybasics.SearchEnginesInfolist),
	"infolists/entry-basics/18":                                 productInfolist(entrybasics.PurchasingInfolist),
	"infolists/entries/alignment":                               orderInfolist(entrybasics.TotalAtTheEndInfolist),
	"infolists/entries/column-span-full":                        orderInfolist(entrybasics.FullWidthNotesInfolist),
	"infolists/entries/helper-text":                             productInfolist(entrybasics.StockHelpInfolist),
	"infolists/entries/hidden-label":                            productInfolist(entrybasics.HeadingInfolist),
	"infolists/entries/inline-label":                            productInfolist(entrybasics.InlineLabelsInfolist),
	"infolists/entries/responsive":                              productInfolist(entrybasics.ResponsiveInfolist),
	"infolists/icon-entry/1":                                    productInfolist(iconentry.FeaturedLabelsInfolist),
	"infolists/icon-entry/4":                                    productInfolist(iconentry.FeaturedInfolist),
	"infolists/icon-entry/5":                                    productInfolist(iconentry.StarredInfolist),
	"infolists/icon-entry/6":                                    productInfolist(iconentry.InfoFeaturedInfolist),
	"infolists/icon-entry/7":                                    productInfolist(iconentry.RedCrossInfolist),
	"infolists/icon-entry/8":                                    func() resource { return iconentry.Orders() },
	"infolists/icon-entry/9":                                    productInfolist(iconentry.FeaturedIconInfolist),
	"infolists/icon-entry/10":                                   productInfolist(iconentry.MediumFeaturedInfolist),
	"infolists/icon-entry/11":                                   customerInfolist(iconentry.ContactChannelsInfolist),
	"infolists/icon-entry/image-entry-1":                        productInfolist(iconentry.PhotosInfolist),
	"infolists/icon-entry/image-entry-4":                        productInfolist(iconentry.CoverInfolist),
	"infolists/icon-entry/image-entry-5":                        func() resource { return imageentry.Products() },
	"infolists/icon-entry/image-entry-7":                        productInfolist(iconentry.FallbackPhotoInfolist),
	"infolists/icon-entry/image-entry-8":                        productInfolist(iconentry.RingedPhotosInfolist),
	"infolists/image-entry/circular":                            productInfolist(iconentry.RoundPhotosInfolist),
	"infolists/image-entry/size":                                productInfolist(iconentry.SmallPhotosInfolist),
	"infolists/image-entry/square":                              productInfolist(iconentry.SquarePhotosInfolist),
	"infolists/image-entry/width":                               productInfolist(iconentry.WidePhotosInfolist),
	"infolists/image-entry/wrap":                                productInfolist(iconentry.WrappedPhotosInfolist),
	"infolists/icon-entry/color-entry-1":                        func() resource { return colorentry.Products() },
	"infolists/color-and-progress-entries/copyable":             productInfolist(iconentry.CopyableColorsInfolist),
	"infolists/icon-entry/stored":                               categoryInfolist(iconentry.ShelfIconInfolist),
	"infolists/image-entry/openable":                            productInfolist(iconentry.OpenablePhotosInfolist),
	"infolists/file-entry/manual":                               func() resource { return fileentry.Products() },
	"infolists/file-entry/list":                                 productInfolist(fileentry.PhotosInfolist),
	"infolists/file-entry/file-names":                           productInfolist(fileentry.NamedManualInfolist),
	"infolists/sparkline-entry/1":                               func() resource { return iconentry.Customers() },
	"infolists/sparkline-entry/days":                            customerInfolist(iconentry.OrdersPerDayInfolist),
	"infolists/sparkline-entry/sum":                             customerInfolist(iconentry.SpentPerMonthInfolist),
	"infolists/sparkline-entry/color":                           customerInfolist(iconentry.GreenOrdersInfolist),
	"infolists/sparkline-entry/loaded":                          productInfolist(iconentry.VisitsInfolist),
	"infolists/icon-entry/progress-entry-1":                     productInfolist(iconentry.StockInfolist),
	"infolists/icon-entry/progress-entry-3":                     productInfolist(iconentry.CostInfolist),
	"infolists/icon-entry/progress-entry-4":                     productInfolist(iconentry.KeptStockInfolist),
	"infolists/icon-entry/progress-entry-5":                     productInfolist(iconentry.StockColorsInfolist),
	"infolists/icon-entry/progress-entry-6":                     customerInfolist(iconentry.LoyaltyInfolist),
	"infolists/icon-entry/progress-entry-7":                     customerInfolist(iconentry.SpentInfolist),
	"infolists/color-and-progress-entries/lower-is-better":      productInfolist(iconentry.MarginWarningInfolist),
	"infolists/icon-entry/code-entry-1":                         func() resource { return iconentry.Products() },
	"infolists/code-and-key-value-entries/copyable":             productInfolist(iconentry.CopyableStructuredDataInfolist),
	"infolists/icon-entry/key-value-entry-1":                    productInfolist(iconentry.SpecificationsInfolist),
	"infolists/icon-entry/key-value-entry-4":                    productInfolist(iconentry.DetailedSpecificationsInfolist),
	"infolists/repeatable-entry/1":                              customerInfolist(repeatableentry.OrdersInfolist),
	"infolists/repeatable-entry/headings":                       customerInfolist(repeatableentry.AddressTableInfolist),
	"infolists/text-entry/4":                                    orderInfolist(textentry.NumberInfolist),
	"infolists/text-entry/5":                                    productInfolist(textentry.StockInfolist),
	"infolists/text-entry/6":                                    productInfolist(textentry.ShortNameInfolist),
	"infolists/text-entry/7":                                    productInfolist(textentry.TwoWordsInfolist),
	"infolists/text-entry/8":                                    orderInfolist(textentry.NotesLineInfolist),
	"infolists/text-entry/9":                                    productInfolist(textentry.HeadlineInfolist),
	"infolists/text-entry/10":                                   productInfolist(textentry.SKUInfolist),
	"infolists/text-entry/11":                                   orderInfolist(textentry.ShipsToInfolist),
	"infolists/text-entry/12":                                   orderInfolist(textentry.GreenPinInfolist),
	"infolists/text-entry/13":                                   orderInfolist(textentry.PinAfterInfolist),
	"infolists/text-entry/14":                                   orderInfolist(textentry.StatusInfolist),
	"infolists/text-entry/badge-icon":                           orderInfolist(textentry.StatusIconInfolist),
	"infolists/text-entry/15":                                   productInfolist(textentry.GreenNameInfolist),
	"infolists/text-entry/16":                                   orderInfolist(textentry.PlacedDayInfolist),
	"infolists/text-entry/17":                                   orderInfolist(textentry.ShippedInfolist),
	"infolists/text-entry/18":                                   orderInfolist(textentry.PlacedTimeInfolist),
	"infolists/text-entry/19":                                   orderInfolist(textentry.LongDateInfolist),
	"infolists/text-entry/20":                                   orderInfolist(textentry.SecondsInfolist),
	"infolists/text-entry/22":                                   orderInfolist(textentry.WarehouseTimeInfolist),
	"infolists/text-entry/24":                                   productInfolist(textentry.PriceInfolist),
	"infolists/text-entry/money-with":                           orderInfolist(textentry.OwnCurrencyInfolist),
	"infolists/text-entry/25":                                   orderInfolist(textentry.TotalInfolist),
	"infolists/text-entry/phone":                                customerInfolist(textentry.PhoneInfolist),
	"infolists/text-entry/country-name":                         customerInfolist(textentry.CountryNameInfolist),
	"infolists/text-entry/avatar":                               customerInfolist(textentry.PersonInfolist),
	"infolists/text-entry/27":                                   customerInfolist(textentry.TagLinesInfolist),
	"infolists/text-entry/28":                                   customerInfolist(textentry.TagBulletsInfolist),
	"infolists/text-entry/29":                                   customerInfolist(textentry.OrderNumbersInfolist),
	"infolists/text-entry/30":                                   productInfolist(textentry.KeywordsInfolist),
	"infolists/text-entry/32":                                   productInfolist(textentry.DescriptionInfolist),
	"infolists/text-entry/attachments":                          productInfolist(textentry.IllustratedDescriptionInfolist),
	"infolists/text-entry/33":                                   productInfolist(textentry.CategoryInfolist),
	"infolists/text-entry/1":                                    func() resource { return textentry.Customers() },
	"infolists/text-entry/without-wrap":                         orderInfolist(textentry.OneLineNotesInfolist),
	"infolists/text-entry/clock-time":                           orderInfolist(textentry.DeliverAfterInfolist),
	"infolists/text-entry/since":                                orderInfolist(textentry.PlacedAgoInfolist),
	"infolists/text-entry/26":                                   orderInfolist(textentry.EuroTotalInfolist),
	"infolists/text-entry/whole-money":                          orderInfolist(textentry.WholeDollarsInfolist),
	"infolists/text-entry/currency-name":                        orderInfolist(textentry.CurrencyInfolist),
	"infolists/text-entry/limit-list":                           customerInfolist(textentry.ShortTagsInfolist),
	"infolists/text-entry/31":                                   orderInfolist(textentry.MarkdownNotesInfolist),
	"infolists/text-entry/translated":                           productInfolist(textentry.TranslatedSummaryInfolist),
	"infolists/text-entry/35":                                   productInfolist(textentry.MarginInfolist),
	"infolists/text-entry/peek":                                 orderInfolist(textentry.CustomerCardInfolist),
	"infolists/text-entry/peek-with":                            orderInfolist(textentry.CustomerContactInfolist),
	"infolists/text-entry/36":                                   orderInfolist(textentry.LinesInfolist),
	"infolists/text-entry/delivery":                             orderInfolist(textentry.DeliveryInfolist),
	"infolists/text-entry/language-and-time-zone":               func() resource { return teamresource.Team().Infolist(textentry.PreferencesInfolist) },
	"tables/column-basics/7":                                    customerTable(columnbasics.SignupTable),
	"tables/column-basics/8":                                    customerTable(columnbasics.PhoneTable),
	"tables/column-basics/11":                                   customerTable(columnbasics.CountryTable),
	"tables/column-basics/13":                                   orderTable(columnbasics.TopTable),
	"tables/column-basics/14":                                   orderTable(columnbasics.NumberTable),
	"tables/column-basics/15":                                   orderTable(columnbasics.NotesTable),
	"tables/column-basics/16":                                   orderTable(columnbasics.WaitingFirst),
	"tables/column-basics/17":                                   orderTable(columnbasics.CardTable),
	"tables/column-basics/18":                                   customerTable(columnbasics.WriteToTable),
	"tables/column-basics/19":                                   orderTable(columnbasics.CustomerTable),
	"tables/icon-column/labels":                                 productTable(iconcolumn.LabelledTable),
	"tables/icon-column/icon-only":                              productTable(iconcolumn.IconsOnlyTable),
	"tables/icon-column/11":                                     orderTable(iconcolumn.NotedTable),
	"tables/icon-column/12":                                     orderTable(iconcolumn.OverdueTable),
	"tables/sparkline-column/1":                                 func() resource { return progresscolumn.Customers() },
	"tables/sparkline-column/weeks":                             customerTable(progresscolumn.OrdersPerWeekTable),
	"tables/sparkline-column/sum":                               customerTable(progresscolumn.SpentPerMonthTable),
	"tables/sparkline-column/color":                             customerTable(progresscolumn.GreenOrdersTable),
	"tables/sparkline-column/loaded":                            productTable(progresscolumn.ViewsTable),
	"tables/board/1":                                            func() resource { return board.Orders() },
	"tables/board/columns":                                      func() resource { return orders().Form(statusForm).Table(board.OpenOrdersTable) },
	"tables/board/colors":                                       func() resource { return orders().Form(statusForm).Table(board.ColoredOrdersTable) },
	"tables/board/icons":                                        func() resource { return orders().Form(statusForm).Table(board.PicturedOrdersTable) },
	"tables/board/relationship":                                 func() resource { return products().Form(boardForm).Table(board.ProductsTable) },
	"tables/calendar/1":                                         func() resource { return calendar.Products() },
	"tables/calendar/end":                                       func() resource { return products().Form(saleForm).Table(calendar.SalesTable) },
	"tables/calendar/title":                                     func() resource { return products().Form(saleForm).Table(calendar.SalesBySKUTable) },
	"tables/calendar/color":                                     func() resource { return products().Form(saleForm).Table(calendar.GreenSalesTable) },
	"tables/calendar/color-with":                                func() resource { return products().Form(saleForm).Table(calendar.SalesByKindTable) },
	"tables/calendar/default-view":                              func() resource { return orders().Form(placedForm).Table(calendar.OrdersByWeekTable) },
	"tables/planner/1":                                          func() resource { return planner.Products() },
	"tables/planner/default-view":                               func() resource { return products().Form(planForm).Table(planner.SalesByMonthTable) },
	"tables/planner/hours":                                      func() resource { return products().Form(planForm).Table(planner.OpeningHoursTable) },
	"tables/planner/unavailable":                                func() resource { return products().Form(planForm).Table(planner.SalesAndRestTable) },
	"tables/icon-column/progress-column-3":                      productTable(progresscolumn.SaleTable),
	"tables/icon-column/progress-column-4":                      productTable(progresscolumn.KeptStockTable),
	"tables/icon-column/progress-column-6":                      productTable(progresscolumn.CostWarningTable),
	"tables/icon-column/progress-column-9":                      customerTable(progresscolumn.SpentTable),
	"tables/color-column/swatches":                              func() resource { return colorcolumn.Products() },
	"tables/icon-column/image-column-1":                         func() resource { return imagecolumn.Products() },
	"tables/icon-column/image-column-3":                         func() resource { return imagephotos.Products() },
	"tables/icon-column/image-column-7":                         productTable(func(p *models.Product) *table.Table { return table.New(imagecolumn.PhotosOrPlaceholder(p)) }),
	"tables/icon-column/image-column-8":                         productTable(func(p *models.Product) *table.Table { return table.New(imagecolumn.SmallCover(p)) }),
	"tables/icon-column/image-column-9":                         productTable(func(p *models.Product) *table.Table { return table.New(imagecolumn.RoundStack(p)) }),
	"tables/image-column/dimensions":                            productTable(imagecolumn.Thumbnails),
	"tables/image-column/wrap":                                  productTable(imagecolumn.WrappedPhotos),
	"tables/image-column/card":                                  productTable(imagecolumn.ProductCards),
	"tables/text-column/14":                                     orderTable(textcolumn.ShortNote),
	"tables/text-column/15":                                     orderTable(textcolumn.FirstWords),
	"tables/text-column/28":                                     orderTable(textcolumn.ShippedTo),
	"tables/text-column/30":                                     productTable(textcolumn.LowStock),
	"tables/text-column/translated":                             productTable(textcolumn.TranslatedSummary),
	"tables/text-column/31":                                     orderTable(textcolumn.StatusIcon),
	"tables/text-column/icon-of-record":                         orderTable(textcolumn.NoteIcon),
	"tables/text-column/text-formatting-13":                     productTable(textformatting.WholeUnitsTable),
	"tables/text-column/text-formatting-17":                     productTable(textformatting.CompactStockTable),
	"tables/text-column/text-formatting-23":                     orderTable(textformatting.MarkdownNotesTable),
	"tables/text-column/text-formatting-currency":               orderTable(textformatting.OrderCurrency),
	"tables/text-column/text-formatting-team":                   func() resource { return teamresource.Team().Table(textformatting.TeamPreferences) },
	"tables/column-basics/1":                                    func() resource { return columnbasics.Customers() },
	"tables/column-basics/2":                                    func() resource { return columncounts.Customers() },
	"tables/column-basics/3":                                    orderTable(columnbasics.TotalTable),
	"tables/column-basics/4":                                    customerTable(columnbasics.YearTable),
	"tables/column-basics/5":                                    orderTable(columnbasics.PlacedTable),
	"tables/column-basics/6":                                    customerTable(columnbasics.EmailTable),
	"tables/column-basics/12":                                   customerTable(columnbasics.AlignedCountryTable),
	"tables/icon-column/1":                                      func() resource { return iconcolumn.StatusIcons() },
	"tables/icon-column/3":                                      func() resource { return iconcolumn.Orders() },
	"tables/icon-column/4":                                      orderTable(iconcolumn.PendingInAmberTable),
	"tables/icon-column/5":                                      orderTable(iconcolumn.SmallIconsTable),
	"tables/icon-column/6":                                      productTable(iconcolumn.FeaturedTable),
	"tables/icon-column/7":                                      productTable(iconcolumn.StarredTable),
	"tables/icon-column/8":                                      productTable(iconcolumn.MinusTable),
	"tables/icon-column/9":                                      productTable(iconcolumn.AmberCheckTable),
	"tables/icon-column/10":                                     productTable(iconcolumn.RedCrossTable),
	"tables/icon-column/14":                                     orderTable(iconcolumn.SortableStatusTable),
	"tables/icon-column/stored":                                 categoryTable(iconcolumn.ShelfIconsTable),
	"tables/icon-column/15":                                     func() resource { return iconcolumn.Customers() },
	"tables/icon-column/16":                                     customerTable(iconcolumn.ViaTable),
	"tables/icon-column/17":                                     customerTable(iconcolumn.OrderedTable),
	"tables/index/stock":                                        productTable(tablesindex.StockTable),
	"tables/index/2":                                            productTable(tablesindex.ProductsTable),
	"tables/relationship-columns/1":                             func() resource { return relationshipcolumns.Orders() },
	"tables/layout/3":                                           orderTable(tablelayout.FulfilmentTable),
	"tables/layout/4":                                           orderTable(tablelayout.ArrangedTable),
	"tables/custom-data/client-side-1":                          func() resource { return reordering.Categories().Table(clientside.CategoriesTable) },
	"tables/reordering/1":                                       func() resource { return reordering.Categories() },
	"tables/tree/1":                                             func() resource { return tree.Categories() },
	"tables/tree/reorder":                                       func() resource { return tree.Categories().Table(tree.MenuTable) },
	"tables/layout/5":                                           productTable(tablelayout.StockTable),
	"tables/layout/heading":                                     func() resource { return tablelayout.Products() },
	"tables/layout/striped":                                     productTable(tablelayout.StripedTable),
	"tables/layout/column-borders":                              productTable(tablelayout.BorderedTable),
	"tables/layout/density":                                     productTable(tablelayout.ComfortableTable),
	"tables/layout/record-actions-position":                     productTable(tablelayout.ActionsFirstTable),
	"tables/layout/split":                                       productTable(productcards.PricedCards),
	"tables/layout/stack":                                       productTable(productcards.StackedCards),
	"tables/layout/panel":                                       productTable(productcards.DetailCards),
	"tables/layout/content-grid":                                productTable(productcards.CatalogGrid),
	"tables/layout/responsive-content-grid":                     productTable(productcards.ResponsiveCatalog),
	"tables/layout/record-click-select":                         orderTable(tablelayout.PickedTable),
	"tables/layout/column-group-alignment":                      orderTable(tablelayout.DeliveryTable),
	"tables/layout/expand":                                      orderTable(tablelayout.NotedTable),
	"tables/relationship-columns/2":                             orderTable(relationshipcolumns.CustomerTable),
	"tables/relationship-columns/peek":                          orderTable(relationshipcolumns.PeekedCustomerTable),
	"tables/relationship-columns/peek-with":                     orderTable(relationshipcolumns.ContactCardTable),
	"tables/relationship-columns/list":                          customerTable(relationshipcolumns.OrderNumbersTable),
	"tables/relationship-columns/7":                             customerTable(relationshipcolumns.ContactTable),
	"tables/relationship-columns/8":                             orderTable(relationshipcolumns.FraudRiskTable),
	"tables/relationship-columns/10":                            orderTable(relationshipcolumns.DeliveryTable),
	"tables/relationship-columns/3":                             customerTable(relationshipcolumns.OrdersTable),
	"tables/relationship-columns/4":                             productTable(relationshipcolumns.EverSoldTable),
	"tables/relationship-columns/5":                             customerTable(relationshipcolumns.SpentTable),
	"tables/relationship-columns/6":                             customerTable(relationshipcolumns.AverageOrderTable),
	"tables/relationship-columns/max":                           customerTable(relationshipcolumns.OrderDatesTable),
	"tables/text-column/1":                                      func() resource { return textcolumn.Orders() },
	"tables/text-column/5":                                      customerTable(textcolumn.FindNames),
	"tables/text-column/avatar":                                 customerTable(textcolumn.People),
	"tables/text-column/7":                                      customerTable(textcolumn.FindEmails),
	"tables/text-column/8":                                      customerTable(textcolumn.FindPhones),
	"tables/text-column/9":                                      orderTable(textcolumn.Destination),
	"tables/text-column/10":                                     orderTable(textcolumn.OrderNumber),
	"tables/text-column/11":                                     productTable(textcolumn.Units),
	"tables/text-column/12":                                     orderTable(textcolumn.Shipment),
	"tables/text-column/13":                                     customerTable(textcolumn.Contact),
	"tables/text-column/16":                                     orderTable(textcolumn.FullNote),
	"tables/text-column/17":                                     orderTable(textcolumn.TwoLines),
	"tables/text-column/18":                                     productTable(textcolumn.SmallCode),
	"tables/text-column/19":                                     productTable(textcolumn.ProductName),
	"tables/text-column/20":                                     productTable(textcolumn.FixedWidth),
	"tables/text-column/21":                                     orderTable(textcolumn.Country),
	"tables/text-column/22":                                     productTable(textcolumn.CopyCode),
	"tables/text-column/24":                                     productTable(textcolumn.Status),
	"tables/text-column/25":                                     customerTable(textcolumn.Market),
	"tables/text-column/26":                                     orderTable(textcolumn.Stages),
	"tables/text-column/27":                                     productTable(textcolumn.Featured),
	"actions/modals/confirmation-1":                             orderActions(action.NewRecordAction(confirmation.CancelOrder{})),
	"actions/modals/confirmation-3":                             orderActions(action.NewRecordAction(confirmation.ConfirmCancellation{})),
	"actions/modals/confirmation-4":                             orderActions(action.NewRecordAction(confirmation.RefundOrder{})),
	"actions/index/write-an-action-2":                           orderActions(action.NewRecordAction(writeanaction.CancelOrder{})),
	"forms/field-basics/form-actions-4":                         product(formactions.SlugForm),
	"forms/form-actions/input":                                  product(formactions.ComposedSKUForm),
	"forms/field-basics/form-actions-5":                         func() resource { return formactions.Products() },
	"tables/editable-cells/checkbox-column-1":                   func() resource { return checkboxcolumn.Products() },
	"tables/icon-column/color-column-1":                         func() resource { return colorcolumn.CopyableColors() },
	"tables/icon-column/progress-column-1":                      func() resource { return progresscolumn.Products() },
	"tables/icon-column/progress-column-5":                      productTable(progresscolumn.StockColorsTable),
	"tables/icon-column/progress-column-7":                      productTable(progresscolumn.RunningLowTable),
	"tables/icon-column/progress-column-8":                      customerTable(progresscolumn.LoyaltyTable),
	"tables/layout/empty-state-1":                               func() resource { return emptystate.Products() },
	"tables/saved-views/tabs-1":                                 func() resource { return tabs.Orders() },
	"tables/saved-views/tabs-badge": orderTable(func(o *models.Order) *table.Table {
		return table.New(table.NewTextColumn(&o.Number)).Tabs(table.NewTab("all"), tabs.PendingTab(o))
	}),
	"tables/saved-views/tabs-2": orderTable(func(o *models.Order) *table.Table {
		return table.New(table.NewTextColumn(&o.Number)).Tabs(tabs.ToShipTab(o))
	}),
	"tables/saved-views/views":                        orderTable(savedviews.OrdersTable),
	"tables/saved-views/tabs-4":                       orderTable(tabs.AllFirstTable),
	"tables/text-column/text-formatting-1":            productTable(textformatting.PriceTable),
	"tables/text-column/text-formatting-2":            customerTable(textformatting.CustomerSinceTable),
	"tables/text-column/text-formatting-3":            orderTable(textformatting.PlacedTable),
	"tables/text-column/text-formatting-4":            orderTable(textformatting.PlacedTimeTable),
	"tables/text-column/text-formatting-5":            orderTable(textformatting.PlacedAgoTable),
	"tables/text-column/text-formatting-6":            orderTable(textformatting.PlacedLongTable),
	"tables/text-column/text-formatting-7":            orderTable(textformatting.PlacedSecondsTable),
	"panels/languages/time-zones-4":                   orderTable(func(o *models.Order) *table.Table { return table.New(placedcolumn.Placed(o)) }),
	"panels/realtime/live-data-5":                     productTable(livedata.ProductsTable),
	"tables/text-column/text-formatting-12":           orderTable(textformatting.ShippedInBerlinTable),
	"tables/text-column/text-formatting-phone":        customerTable(textformatting.PhoneTable),
	"tables/text-column/text-formatting-country-name": customerTable(textformatting.CountryNameTable),
	"tables/text-column/text-formatting-14":           productTable(textformatting.DollarsTable),
	"tables/text-column/text-formatting-money-with":   orderTable(textformatting.OwnCurrencyTable),
	"tables/text-column/text-formatting-15":           productTable(textformatting.DozensTable),
	"tables/text-column/text-formatting-16":           orderTable(textformatting.EurosTable),
	"tables/text-column/text-formatting-18":           productTable(textformatting.FilesTable),
	"tables/text-column/text-formatting-19":           productTable(textformatting.BulletedFilesTable),
	"tables/text-column/text-formatting-20":           productTable(textformatting.FirstFilesTable),
	"tables/text-column/text-formatting-21":           productTable(textformatting.ExpandableFilesTable),
	"tables/text-column/text-formatting-22":           orderTable(textformatting.NoteBadgesTable),
	"tables/text-column/text-formatting-24":           productTable(textformatting.DescriptionTable),
	"tables/editable-cells/toggle-column-1":           func() resource { return togglecolumn.Products() },
	"tables/editable-cells/toggle-column-colors": func() resource {
		return togglecolumn.Products().Table(func(p *models.Product) *table.Table { return table.New(togglecolumn.FeaturedColors(p)) })
	},
	"tables/editable-cells/4": func() resource {
		return orders().Form(selectcolumn.OrderForm).Table(func(o *models.Order) *table.Table { return table.New(editablecells.OrderStatus(o)) })
	},
	"tables/editable-cells/select-column-5": func() resource {
		return orders().Form(selectcolumn.OrderForm).Table(func(o *models.Order) *table.Table { return table.New(selectcolumn.BeforeDispatch(o)) })
	},
	"tables/editable-cells/select-column-7": func() resource {
		return products().
			Form(func(p *models.Product) *form.Form {
				return form.New(form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name))
			}).
			Table(func(p *models.Product) *table.Table { return table.New(selectcolumn.Category(p)) })
	},
	"tables/editable-cells/select-column-search": func() resource {
		return customers().
			Form(func(c *models.Customer) *form.Form { return form.New(form.NewTextInput(&c.Region)) }).
			Table(func(c *models.Customer) *table.Table { return table.New(selectcolumn.StateSearch(c)) })
	},
	"tables/editable-cells/select-column-placeholder": func() resource {
		return customers().
			Form(func(c *models.Customer) *form.Form { return form.New(form.NewTextInput(&c.Region)) }).
			Table(func(c *models.Customer) *table.Table { return table.New(selectcolumn.State(c)) })
	},
	"tables/editable-cells/select-column-required": func() resource {
		return customers().
			Form(func(c *models.Customer) *form.Form { return form.New(form.NewTextInput(&c.Region)) }).
			Table(func(c *models.Customer) *table.Table { return table.New(selectcolumn.KnownState(c)) })
	},
	"tables/editable-cells/text-input-column-6": func() resource {
		return products().
			Form(func(p *models.Product) *form.Form { return form.New(form.NewTextInput(&p.Stock)) }).
			Table(func(p *models.Product) *table.Table { return table.New(textinputcolumn.StockByTen(p)) })
	},
	"tables/editable-cells/text-input-column-prefix-icon": func() resource {
		return customers().
			Form(func(c *models.Customer) *form.Form { return form.New(form.NewTextInput(&c.Phone).Tel()) }).
			Table(func(c *models.Customer) *table.Table { return table.New(textinputcolumn.PhoneWithIcon(c)) })
	},
	"tables/editable-cells/toggle-column-4": func() resource {
		return togglecolumn.Products().Table(func(p *models.Product) *table.Table { return table.New(togglecolumn.Featured(p)) })
	},

	"tables/editable-cells/1": func() resource {
		return products().Form(editablecells.ProductForm).Table(editablecells.ProductsTable)
	},
	"tables/search/pagination-6": func() resource {
		return panels.NewResource[models.Category]().Policy(Policy[models.Category]{
			ViewAny: policies.ViewAnyCategories, Create: policies.CreateCategory, Update: policies.UpdateCategory, Delete: policies.DeleteCategory,
		}).Form(func(c *models.Category) *form.Form { return form.New(form.NewTextInput(&c.Name)) }).Table(pagination.CategoriesTable)
	},
	"tables/editable-cells/text-input-column-1": func() resource { return textinputcolumn.Products() },
	"tables/editable-cells/text-input-column-5": func() resource {
		return customers().
			Form(func(c *models.Customer) *form.Form { return form.New(form.NewTextInput(&c.Phone).Tel()) }).
			Table(func(c *models.Customer) *table.Table { return table.New(textinputcolumn.Phone(c)) })
	},
	"tables/editable-cells/text-input-column-7": func() resource {
		return products().
			Form(func(p *models.Product) *form.Form { return form.New(form.NewTextInput(&p.Price)) }).
			Table(func(p *models.Product) *table.Table { return table.New(textinputcolumn.Price(p)) })
	},
	"tables/editable-cells/text-input-column-8": func() resource {
		return customers().
			Form(func(c *models.Customer) *form.Form { return form.New(form.NewTextInput(&c.Email).Email()) }).
			Table(func(c *models.Customer) *table.Table { return table.New(textinputcolumn.EmailWithIcon(c)) })
	},
	"tables/editable-cells/select-column-1": func() resource {
		return orders().Form(selectcolumn.OrderForm).Table(selectcolumn.OrdersTable)
	},
	"tables/editable-cells/select-column-swatch": func() resource {
		return orders().Form(selectcolumn.OrderForm).Table(func(o *models.Order) *table.Table { return table.New(selectcolumn.ColoredStatus(o)) })
	},
	"tables/editable-cells/select-column-4": func() resource {
		return orders().Form(selectcolumn.OrderForm).Table(func(o *models.Order) *table.Table { return table.New(selectcolumn.ShippingStages(o)) })
	},

	"tables/search/1":                             func() resource { return tablesearch.Orders() },
	"tables/search/3":                             orderTable(tablesearch.WordedTable),
	"tables/search/6":                             customerTable(tablesearch.ContactsTable),
	"tables/search/sort-1":                        func() resource { return sorts.Orders() },
	"tables/sorting-and-pagination/default-sort":  orderTable(sorts.NewestFirst),
	"tables/search/sort-2":                        customerTable(sorts.CustomersTable),
	"tables/search/sort-3":                        orderTable(sorts.WaitingFirst),
	"tables/search/sort-4":                        orderTable(sorts.ShippedFirst),
	"tables/search/pagination-1":                  orderTable(pagination.OrdersTable),
	"tables/sorting-and-pagination/all-records":   orderTable(pagination.AllOrders),
	"tables/sorting-and-pagination/extreme-links": orderTable(paged(3, pagination.BothEnds)),
	"tables/search/pagination-2":                  customerTable(paged(2, pagination.CustomersTable)),
	"tables/filters/1":                            func() resource { return filterbasics.Orders() },
	"tables/filters/always-visible":               orderTable(filterbasics.StatusFirst),
	"tables/filters/promoted":                     orderTable(filterbasics.StatusInReach),
	"tables/filters/select-filter-3":              orderFilter(selectfilter.StageFilter),
	"tables/filters/select-filter-4":              productFilter(selectfilter.StatusFilter),
	"tables/filters/select-filter-placeholder":    productFilter(selectfilter.PromptedStatus),
	"tables/filters/select-filter-5":              customerFilter(selectfilter.RegionFilter),
	"tables/filters/select-filter-6":              orderFilter(selectfilter.OpenFilter),
	"tables/filters/select-filter-1":              orderFilter(selectfilter.CustomerFilter),
	"tables/filters/ternary-filter-3":             productFilter(ternaryfilter.Featured),
	"tables/filters/ternary-filter-1":             orderFilter(ternaryfilter.Shipped),
	"tables/filters/date-filter-1":                orderFilter(datefilter.PlacedDays),
	"tables/filters/date-filter-5":                orderFilter(datefilter.PlacedFilter),
	"tables/filters/query-filter-1":               productFilter(func(*models.Product) *table.QueryFilter { return queryfilter.LowStock() }),
	"tables/filters/query-filter-toggle":          productFilter(func(*models.Product) *table.QueryFilter { return queryfilter.LowStockToggle() }),
	"tables/filters/query-filter-4":               orderFilter(func(*models.Order) *table.QueryFilter { return queryfilter.ToShip() }),
	"tables/filters/query-filter-5":               productFilter(func(*models.Product) *table.FormQueryFilter[pricefilter.PriceRange] { return pricefilter.PriceFilter() }),
	"tables/filters/form-relationship": orderFilter(func(*models.Order) *table.FormQueryFilter[relatedfilter.CustomerOrders] {
		return relatedfilter.CustomerOrdersFilter()
	}),
	"tables/filters/indicators":                            productFilter(func(*models.Product) *table.FormQueryFilter[pricefilter.PriceRange] { return pricefilter.PriceChips() }),
	"tables/filters/indicator-removable":                   productFilter(func(*models.Product) *table.FormQueryFilter[pricefilter.PriceRange] { return pricefilter.PriceChip() }),
	"tables/filters/filter-layout-1":                       orderTable(filterlayout.InModal),
	"tables/filters/without-deferred-filters":              orderTable(filterlayout.Immediate),
	"tables/filters/filter-layout-5":                       orderTable(filterlayout.Modal),
	"tables/filters/filter-layout-6":                       productTable(filterlayout.Inventory),
	"tables/filters/query-builder-1":                       func() resource { return querybuilder.Orders() },
	"tables/query-builder/text":                            customerFilter(func(c *models.Customer) *table.QueryBuilder { return ruled(querybuilder.AnyEmail(c)) }),
	"tables/filters/query-builder-4":                       customerFilter(func(c *models.Customer) *table.QueryBuilder { return ruled(querybuilder.Email(c)) }),
	"tables/query-builder/number":                          productFilter(func(p *models.Product) *table.QueryBuilder { return ruled(querybuilder.Stock(p)) }),
	"tables/query-builder/date":                            orderFilter(func(o *models.Order) *table.QueryBuilder { return ruled(querybuilder.Placed(o)) }),
	"tables/filters/query-builder-5":                       productFilter(func(p *models.Product) *table.QueryBuilder { return ruled(querybuilder.Featured(p)) }),
	"tables/query-builder/select":                          orderFilter(func(o *models.Order) *table.QueryBuilder { return ruled(querybuilder.Stage(o)) }),
	"tables/query-builder/relationship":                    customerFilter(func(c *models.Customer) *table.QueryBuilder { return ruled(querybuilder.HasOrders(c)) }),
	"tables/query-builder/nullable":                        customerFilter(func(c *models.Customer) *table.QueryBuilder { return ruled(querybuilder.Region(c)) }),
	"tables/grouping/1":                                    func() resource { return grouping.Orders() },
	"tables/grouping/label":                                orderTable(grouping.ByDestination),
	"tables/grouping/labels":                               orderTable(grouping.ByStage),
	"tables/grouping/3":                                    orderTable(grouping.ByDay),
	"tables/grouping/2":                                    productTable(grouping.ProductsTable),
	"tables/grouping/default":                              orderTable(grouping.OpenByCountry),
	"tables/grouping/collapsible":                          orderTable(grouping.Folding),
	"tables/grouping/collapsed":                            orderTable(grouping.Folded),
	"tables/grouping/summaries-1":                          productTable(paged(2, summaries.StockTable)),
	"tables/summaries/average":                             productTable(paged(2, summaries.AverageTable)),
	"tables/grouping/summaries-2":                          orderTable(paged(2, summaries.OrdersTable)),
	"tables/grouping/summaries-count-icons":                orderTable(paged(2, summaries.PackingTable)),
	"tables/summaries/custom":                              orderTable(paged(2, summaries.CountriesTable)),
	"tables/grouping/summaries-4":                          productTable(paged(2, summaries.GermanTable)),
	"resources/drafts-and-publishing/publish":              func() resource { return drafts.Products() },
	"resources/drafts-and-publishing/several":              product(drafts.FeaturedForm),
	"resources/drafts-and-publishing/conditions":           product(drafts.StatusForm),
	"users-and-access/authorization/2":                     func() resource { return ordersaccess.Orders() },
	"users-and-access/authorization/field-authorization-1": order(fieldaccess.StatusForm),
	"users-and-access/impersonation/2":                     func() resource { return impersonation.Team() },
}

// The previews that draw what the staff see, whom a VisibleFor refuses a column
// and an EditableFor a field.
var staffScenes = []string{"tables/column-basics/1", "users-and-access/authorization/field-authorization-1"}

// The modal of an action on orders holds the fields.
var inputScenes = map[string]func() resource{
	"forms/date-time-picker/wall-time":       inputForm(datetimepicker.PickupFields),
	"forms/text-input/one-time-code-input-1": inputForm(phone.PhoneFields),
	"forms/text-input/one-time-code-input-2": inputForm(phone.EightDigits),
	"forms/rich-editor/13":                   inputForm(richeditor.OrderEmailFields),
	"forms/text-input/textarea-10":           inputForm(textarea.Snippet),
	"forms/text-input/33":                    inputForm(textinput.ListingFields),
	"forms/text-input/payment-gateway-key":   inputForm(textinput.GatewayFields),
	"forms/text-input/25":                    inputForm(textinput.QuoteFields),
	"forms/text-input/minor-units":           inputForm(textinput.RefundFields),
	"forms/text-input/7":                     inputForm(textinput.RevealableFields),
	"forms/text-input/merge-tags":            inputForm(textinput.NewsletterFields),
}

var pageScenes = map[string]pageScene{
	"infolists/entry-basics/13": {func() resource { return entrybasics.StatusOrders() }, "orders", "number"},
	"infolists/entry-basics/19": {func() resource { return entrybasics.ShippingOrders() }, "orders", "number"},
	"infolists/entry-basics/21": {func() resource { return entrybasics.PlacedOrders() }, "orders", "number"},

	"infolists/entries/header-url-action":  {viewPage(orders, func(o *models.Order) *string { return &o.Number }, entrybasics.CustomerSectionInfolist), "orders", "number"},
	"infolists/entries/suffix-url-action":  {viewPage(products, func(p *models.Product) *string { return &p.Name }, entrybasics.PreviewInfolist), "products", "slug"},
	"infolists/repeatable-entry/4":         {viewPage(customers, func(c *models.Customer) *string { return &c.Name }, repeatableentry.AddressesInfolist), "customers", "id"},
	"infolists/repeatable-entry/7":         {viewPage(customers, func(c *models.Customer) *string { return &c.Name }, repeatableentry.PlainAddressesInfolist), "customers", "id"},
	"infolists/repeatable-entry/addresses": {viewPage(customers, func(c *models.Customer) *string { return &c.Name }, repeatableentry.AddressCardsInfolist), "customers", "id"},

	"forms/relationship-select/14": {orderPage(relationshipselect.EditedCustomerForm), "orders", "number"},
	"forms/relationship-select/15": {orderPage(relationshipselect.CustomerTableForm), "orders", "number"},

	"resources/soft-deletes/trashed-filter-1": {func() resource { return deletedproducts.Products() }, "products", ""},

	"tables/layout/empty-state-2": {func() resource { return emptyaction.Products() }, "products", ""},

	"resources/creating-records/form":    {func() resource { return createpage.Customers() }, "customers", ""},
	"resources/pages/4":                  {func() resource { return emptyorders.Orders() }, "orders", ""},
	"resources/pages/5":                  {func() resource { return wideorders.Orders() }, "orders", ""},
	"resources/pages/edit-page-4":        {func() resource { return editpage.Customers().Form(editpage.NarrowForm).WithoutVersionCheck() }, "customers", "id"},
	"resources/pages/view-page-5":        {func() resource { return viewpage.Categories() }, "categories", ""},
	"resources/labels-and-urls/1":        {func() resource { return teamresource.Team() }, "team", ""},
	"resources/labels-and-urls/5":        {func() resource { return ordertitle.Orders() }, "orders", "number"},
	"resources/lifecycle-hooks/4":        {func() resource { return filledorder.Orders() }, "orders", "number"},
	"resources/definition/1":             {func() resource { return definition.Orders() }, "orders", "number"},
	"resources/pages/edit-page-5":        {func() resource { return editpage.Orders() }, "orders", "number"},
	"resources/pages/edit-page-6":        {func() resource { return editpage.LockedOrders() }, "orders", "number"},
	"resources/listing-records/restore":  {func() resource { return softdeletes.Customers() }, "customers", ""},
	"resources/pages/edit-page-7":        {func() resource { return editpage.SectionedProducts() }, "products", "slug"},
	"resources/index/2":                  {func() resource { return resources.Customers() }, "customers", ""},
	"resources/pages/1":                  {func() resource { return listpageactions.Orders() }, "orders", ""},
	"resources/pages/3":                  {func() resource { return listpagetabs.Orders() }, "orders", ""},
	"resources/pages/simple-resources-1": {func() resource { return simpleresources.Categories() }, "categories", ""},
	"resources/soft-deletes/3":           {func() resource { return softdeletes.Customers() }, "customers", ""},
	"resources/pages/view-page-1":        {func() resource { return viewpage.Orders() }, "orders", "number"},
	"resources/pages/view-page-3":        {func() resource { return viewpagereading.Orders() }, "orders", "number"},
	"resources/pages/view-page-4":        {func() resource { return viewpageheader.Orders() }, "orders", "number"},
}

// The Rust scene draws it as its one toast.
var toastScenes = map[string]func() *halogen.Notification{
	"resources/creating-records/welcome": func() *halogen.Notification { return createpage.Welcome("Ethan Carter") },
	"resources/editing-records/message":  func() *halogen.Notification { return editpage.Saved("Pulse Sport Earbuds", true) },

	"actions/results/1":                    func() *halogen.Notification { return resultsactions.Cancelled("10265", "/admin/customers/9/edit") },
	"actions/queued-actions/rate-limits-1": func() *halogen.Notification { return ratelimits.TooSoon(40) },

	"panels/notifications/database-5":   databasenotifications.LowStockNotification,
	"panels/notifications/action-looks": notificationoptions.RefundNotification,
	"panels/notifications/reference-1":  notificationoptions.SavedNotification,
	"panels/notifications/reference-2":  notificationoptions.ShippedNotification,
	"panels/notifications/reference-3":  notificationoptions.OutOfStockNotification,
	"panels/notifications/reference-4":  notificationoptions.ShippingFailedNotification,
	"panels/notifications/reference-5":  notificationoptions.StockNotification,
	"panels/notifications/reference-6":  notificationoptions.GiftNotification,
	"panels/notifications/reference-8":  notificationoptions.ColoredShippingNotification,
	"panels/notifications/reference-9":  notificationoptions.OrderNotification,
	"panels/notifications/reference-12": notificationoptions.PriceListNotification,
}

// The test registers it alone in Shop's panel, to serve its page on Shop's seed.
type pageScene struct {
	resource func() resource
	path     string
	key      string
}

// The resources whose records a page's sample relates to, which its panel
// registers beside it.
var besides = map[string][]func() resource{
	"resources/definition/1":       {func() resource { return resources.Customers() }},
	"forms/relationship-select/14": {func() resource { return resources.Customers() }},
	"forms/relationship-select/15": {func() resource { return resources.Customers() }},
}

type resource = halogen.PanelResource[models.User]

func TestEachPreviewedSampleDrawsItsPreview(t *testing.T) {
	client := tests.New(t)
	// The frame draws the other scenes as an admin, whom a VisibleFor shows everything.
	admin, staff := client.Create(factories.User), client.Create(factories.User.State(factories.Staff))
	for id, build := range scenes {
		t.Run(id, func(t *testing.T) {
			user := &admin
			if slices.Contains(staffScenes, id) {
				user = &staff
			}
			declared := halogentest.ResourceSchema(t, auth.WithUser(client.Context(), user), build())
			var scene struct {
				Form     any `json:"form"`
				Actions  any `json:"actions"`
				Infolist any `json:"infolist"`
				Resource struct {
					Table any `json:"table"`
				} `json:"resource"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			part, built, want := "form", any(declared.Form), scene.Form
			switch {
			case strings.HasPrefix(id, "actions/"):
				part, built, want = "recordActions", declared.Table.RecordActions, scene.Actions
				if len(declared.Table.RecordActions) == 0 {
					part, built = "toolbarActions", declared.Table.ToolbarActions
				}
				// A list draws them in its rows or its toolbar.
				if table, isList := scene.Resource.Table.(map[string]any); isList && want == nil {
					want = table[part]
				}
			case strings.HasPrefix(id, "tables/"), strings.HasPrefix(id, "panels/"),
				strings.HasPrefix(id, "users-and-access/impersonation/"):
				part, built, want = "table", declared.Table, scene.Resource.Table
			case strings.HasPrefix(id, "infolists/"):
				part, built, want = "infolist", declared.Infolist, scene.Infolist
			}
			compare(t, part, built, want)
		})
	}
}

// want is the part of the frozen preview that built draws.
func compare(t *testing.T, part string, built, want any) {
	t.Helper()
	got, err := json.Marshal(built)
	if err != nil {
		t.Fatal(err)
	}
	var drawn any
	if err := json.Unmarshal(got, &drawn); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(drawn, want) {
		wanted, _ := json.Marshal(want)
		t.Errorf("the Go sample's %s isn't its preview's\n got: %s\nwant: %s", part, got, wanted)
	}
}

func TestEachPreviewedPageDrawsItsPreview(t *testing.T) {
	for id, sample := range pageScenes {
		t.Run(id, func(t *testing.T) {
			var scene struct {
				ResourcePage  string         `json:"resourcePage"`
				Resource      any            `json:"resource"`
				HeaderActions any            `json:"headerActions"`
				Record        map[string]any `json:"record"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
				registered := []resource{sample.resource()}
				for _, beside := range besides[id] {
					registered = append(registered, beside())
				}
				panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(registered...)
				options.Packages = []laravel.Package{panel}
			}))
			admin := client.Create(factories.User)
			// The seed gives an order the status of its age, which the actions on it depend on.
			if status, ok := scene.Record["status"]; ok && sample.path == "orders" {
				if _, err := db.Table("orders").WhereEq("number", scene.Record["number"]).Update(client.Context(), db.Values{"status": status}); err != nil {
					t.Fatal(err)
				}
			}
			at := "/admin/" + sample.path
			if scene.ResourcePage == "create" {
				at += "/create"
			} else if scene.ResourcePage != "index" {
				at += fmt.Sprint("/", scene.Record[sample.key])
			}
			if scene.ResourcePage == "edit" {
				at += "/edit"
			}
			page := client.ActingAs(&admin).Get(at).AssertOK()
			resource := page.Prop[map[string]any]("resource")
			// The preview names its icons, and its frame loads their drawings.
			delete(resource, "iconNodes")
			compare(t, "resource", resource, scene.Resource)
			compare(t, "header actions", page.Prop[any]("headerActions"), scene.HeaderActions)
		})
	}
}

// An input struct's fields have no record and no resource, so the preview
// draws them as an empty Create form in the resource's default columns, which
// an action's modal doesn't carry: the test compares the fields alone.
func TestEachPreviewedInputSampleDrawsItsPreviewsFields(t *testing.T) {
	ctx := tests.New(t).Context()
	for id, build := range inputScenes {
		t.Run(id, func(t *testing.T) {
			declared := halogentest.ResourceSchema(t, ctx, build())
			var scene struct {
				Form struct {
					Components any `json:"components"`
				} `json:"form"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			compare(t, "fields", declared.Table.RecordActions[0].Action.Schema, scene.Form.Components)
		})
	}
}

func TestEachPreviewedNotificationDrawsItsPreviewsToast(t *testing.T) {
	for id, build := range toastScenes {
		t.Run(id, func(t *testing.T) {
			var scene struct {
				Toasts any `json:"toasts"`
			}
			read(t, filepath.Join(previews, id+".json"), &scene)
			compare(t, "toasts", []schema.Notification{build().Toast(t.Context())}, scene.Toasts)
		})
	}
}

// A region opens inside a function where its marker is indented.
var region = regexp.MustCompile(`(?m)^[ \t]*//#region (\S+)$`)

func registered() []string {
	return slices.Concat(
		slices.Collect(maps.Keys(scenes)),
		slices.Collect(maps.Keys(inputScenes)),
		slices.Collect(maps.Keys(pageScenes)),
		slices.Collect(maps.Keys(widgetScenes)),
		slices.Collect(maps.Keys(seededWidgetScenes)),
		slices.Collect(maps.Keys(tableWidgetScenes)),
		slices.Collect(maps.Keys(dashboardScenes)),
		slices.Collect(maps.Keys(toastScenes)),
		slices.Collect(maps.Keys(formPageScenes)),
		slices.Collect(maps.Keys(accountScenes)),
		slices.Collect(maps.Keys(accountActionScenes)),
		slices.Collect(maps.Keys(relatedScenes)),
		slices.Collect(maps.Keys(guideScenes)),
		[]string{calendarWidget, plannerWidget},
	)
}

func TestEachRegionWithAPreviewHasAScene(t *testing.T) {
	drawn := registered()
	held := map[string]bool{}
	err := filepath.WalkDir(filepath.Join("..", ".."), func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || filepath.Ext(path) != ".go" {
			return err
		}
		source, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		for _, match := range region.FindAllSubmatch(source, -1) {
			id := string(match[1])
			held[id] = true
			if _, err := os.Stat(filepath.Join(previews, id+".json")); err == nil && !slices.Contains(drawn, id) {
				t.Errorf("%s holds the region %s, which has a preview that no scene draws", path, id)
			}
		}

		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, id := range drawn {
		if !held[id] {
			t.Errorf("a scene draws %s, which no region of Go Shop holds", id)
		}
		if _, err := os.Stat(filepath.Join(previews, id+".json")); err != nil {
			t.Errorf("a scene draws %s, which has no preview: %v", id, err)
		}
	}
}

func read(t *testing.T, path string, value any) {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(data, value); err != nil {
		t.Fatal(err)
	}
}

func categories() *Resource[models.Category] {
	return panels.NewResource[models.Category]().
		Policy(Policy[models.Category]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		})
}

func category(build func(c *models.Category) *form.Form) func() resource {
	return func() resource {
		return categories().
			Form(build).
			Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) })
	}
}

func categoryInfolist(build func(c *models.Category) *entries.Infolist) func() resource {
	return func() resource {
		return categories().
			Form(func(c *models.Category) *form.Form { return form.New(form.NewTextInput(&c.Name)) }).
			Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
			Infolist(build)
	}
}

func categoryTable(build func(c *models.Category) *table.Table) func() resource {
	return func() resource {
		return categories().
			Form(func(c *models.Category) *form.Form { return form.New(form.NewTextInput(&c.Name)) }).
			Table(build)
	}
}

func customers() *Resource[models.Customer] {
	return panels.NewResource[models.Customer]().
		Policy(Policy[models.Customer]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		})
}

func customer(build func(c *models.Customer) *form.Form) func() resource {
	return func() resource {
		return customers().
			Form(build).
			Table(func(c *models.Customer) *table.Table { return table.New(table.NewTextColumn(&c.Name)) })
	}
}

func customerInfolist(build func(c *models.Customer) *entries.Infolist) func() resource {
	return func() resource {
		return customers().
			Form(func(c *models.Customer) *form.Form { return form.New(form.NewTextInput(&c.Name)) }).
			Table(func(c *models.Customer) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
			Infolist(build)
	}
}

func customerActions(actions ...action.Item) func() resource {
	return func() resource {
		return customers().
			Form(func(c *models.Customer) *form.Form { return form.New(form.NewTextInput(&c.Name)) }).
			Table(func(c *models.Customer) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
			RecordActions(actions...)
	}
}

func customerTable(build func(c *models.Customer) *table.Table) func() resource {
	return func() resource {
		return customers().
			Form(func(c *models.Customer) *form.Form { return form.New(form.NewTextInput(&c.Name)) }).
			Table(build)
	}
}

func products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		})
}

func product(build func(p *models.Product) *form.Form) func() resource {
	return func() resource {
		return products().
			Form(build).
			Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	}
}

func guide(build func(g *guides.Guide) *form.Form) func() resource {
	return func() resource {
		return panels.NewResource[guides.Guide]().
			Policy(keptByAdmins[guides.Guide]()).
			Form(build).
			Table(func(g *guides.Guide) *table.Table { return table.New(table.NewTextColumn(&g.Title)) })
	}
}

func supplier(build func(s *suppliers.Supplier) *form.Form) func() resource {
	return func() resource {
		return panels.NewResource[suppliers.Supplier]().
			Policy(keptByAdmins[suppliers.Supplier]()).
			Form(build).
			Table(func(s *suppliers.Supplier) *table.Table { return table.New(table.NewTextColumn(&s.Name)) })
	}
}

func keptByAdmins[M any]() Policy[M] {
	write := func(*M) auth.Ability[models.User] { return policies.CreateCategory() }

	return Policy[M]{ViewAny: policies.ViewAnyCategories, Create: policies.CreateCategory, Update: write, Delete: write}
}

func setting(build func(s *models.Setting) *form.Form) func() resource {
	return func() resource {
		return panels.NewResource[models.Setting]().
			Policy(Policy[models.Setting]{
				ViewAny: policies.ViewPanel,
				Create:  policies.UpdateSettings,
				Update:  func(*models.Setting) auth.Ability[models.User] { return policies.UpdateSettings() },
				Delete:  func(*models.Setting) auth.Ability[models.User] { return policies.UpdateSettings() },
			}).
			Form(build).
			Table(func(s *models.Setting) *table.Table { return table.New(table.NewTextColumn(&s.StoreName)) })
	}
}

func member(build func(u *models.User) *form.Form) func() resource {
	return func() resource {
		return panels.NewResource[models.User]().
			Policy(Policy[models.User]{
				ViewAny: policies.ViewPanel,
				Create:  policies.UpdateSettings,
				Update:  func(*models.User) auth.Ability[models.User] { return policies.UpdateSettings() },
				Delete:  func(*models.User) auth.Ability[models.User] { return policies.UpdateSettings() },
			}).
			Form(build).
			Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) })
	}
}

func productInfolist(build func(p *models.Product) *entries.Infolist) func() resource {
	return func() resource {
		return products().
			Form(func(p *models.Product) *form.Form { return form.New(form.NewTextInput(&p.Name)) }).
			Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) }).
			Infolist(build)
	}
}

func productActions(actions ...action.Item) func() resource {
	return func() resource {
		return products().
			Form(func(p *models.Product) *form.Form { return form.New(form.NewTextInput(&p.Name)) }).
			Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) }).
			RecordActions(actions...)
	}
}

// shippable keeps the action that Shop's AI access opens on a page the scene leaves out.
func shippable(orders *halogen.Resource[models.Order, models.User]) resource {
	return orders.ViewHeaderActions(action.NewRecordAction(shop.MarkAsShipped{}))
}

// readable gives orders an AI access of its own, as Shop's opens Shop's bulk action, which the sample replaces.
func readable(orders *halogen.Resource[models.Order, models.User]) resource {
	return orders.AI(func(*models.Order) *ai.Access { return ai.NewReadAccess() })
}

func productToolbar(actions ...action.Item) func() resource {
	return func() resource {
		return products().
			Form(func(p *models.Product) *form.Form { return form.New(form.NewTextInput(&p.Name)) }).
			Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) }).
			RecordActions().
			ToolbarActions(actions...)
	}
}

// A board writes the status through the form's field.
func statusForm(o *models.Order) *form.Form {
	return form.New(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).Required())
}

// A calendar writes the start and the end of a sale through the form's fields.
func saleForm(p *models.Product) *form.Form {
	return form.New(form.NewDateTimePicker(&p.SaleStartsAt), form.NewDateTimePicker(&p.SaleEndsAt))
}

// A planner writes a sale and its category through the form's fields.
func planForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name),
		form.NewDateTimePicker(&p.SaleStartsAt),
		form.NewDateTimePicker(&p.SaleEndsAt),
	)
}

// A board writes the category through the form's field.
func boardForm(p *models.Product) *form.Form {
	return form.New(form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name))
}

// A calendar whose orders move writes their date through the form's field.
func placedForm(o *models.Order) *form.Form {
	return form.New(form.NewDateTimePicker(&o.PlacedAt))
}

func productTable(build func(p *models.Product) *table.Table) func() resource {
	return func() resource {
		return products().
			Form(func(p *models.Product) *form.Form { return form.New(form.NewTextInput(&p.Name)) }).
			Table(build)
	}
}

func orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		})
}

func orderTable(build func(o *models.Order) *table.Table) func() resource {
	return func() resource {
		return orders().
			Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number)) }).
			Table(build)
	}
}

func orderInfolist(build func(o *models.Order) *entries.Infolist) func() resource {
	return func() resource {
		return orders().
			Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number)) }).
			Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) }).
			Infolist(build)
	}
}

func orderActions(actions ...action.Item) func() resource {
	return func() resource {
		return orders().
			Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number)) }).
			Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) }).
			RecordActions(actions...)
	}
}

// Its actions on no record stand in the toolbar, and no row has any.
func orderToolbar(actions ...action.Item) func() resource {
	return func() resource {
		return orders().
			Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number)) }).
			Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) }).
			RecordActions().
			ToolbarActions(actions...)
	}
}

func order(build func(o *models.Order) *form.Form) func() resource {
	return func() resource {
		return orders().
			Form(build).
			Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) })
	}
}

func orderPage(build func(o *models.Order) *form.Form) func() resource {
	return func() resource {
		return orders().
			RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
			Form(build).
			Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) })
	}
}

func banner(build func(b *morphmodels.Banner) *form.Form) func() resource {
	return func() resource {
		return panels.NewResource[morphmodels.Banner]().
			Policy(Policy[morphmodels.Banner]{
				ViewAny: policies.ViewPanel,
				Create:  policies.UpdateSettings,
				Update:  func(*morphmodels.Banner) auth.Ability[models.User] { return policies.UpdateSettings() },
				Delete:  func(*morphmodels.Banner) auth.Ability[models.User] { return policies.UpdateSettings() },
			}).
			Form(build).
			Table(func(b *morphmodels.Banner) *table.Table { return table.New(table.NewTextColumn(&b.Heading)) })
	}
}

func inputForm[I any](build func(in *I) []form.Component) func() resource {
	return orderActions(action.NewRecordAction(fields[I]{build: build}))
}

type fields[I any] struct {
	build func(in *I) []form.Component
}

func (f fields[I]) Definition(d *action.Definition[models.Order, I]) *action.Definition[models.Order, I] {
	return d.Schema(f.build)
}

func (fields[I]) Authorize(context.Context, *models.User, *models.Order) error {
	return nil
}

func (fields[I]) Handle(context.Context, *models.Order, *models.User, I) (*action.Result, error) {
	return action.Success(""), nil
}
