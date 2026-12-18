package samples

import (
	"context"
	"fmt"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/extending/custom-components/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestThePanelBootsWithEachStockComponent(t *testing.T) {
	for name, products := range map[string]*halogen.Resource[models.Product, models.User]{
		"field":            admin.Products(),
		"column and entry": admin.Products().Table(admin.StockTable).Infolist(admin.StockInfolist),
		"filter":           admin.Products().Table(admin.FilteredProducts),
		"layout":           admin.Products().Form(admin.PricesForm),
	} {
		t.Run(name, func(t *testing.T) {
			halogentest.AssertPanelBoots(t, admin.Panel().Resources(products))
		})
	}
}

func TestTheStockSliderKeepsWhatLiesBetweenItsThumbs(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
			Resources(admin.Products().Table(admin.FilteredProducts), shop.Categories(), shop.Tags()).
			AssetModules(halogen.NewEmbeddedAssetModule(react.New(), "stock-slider", elements, "elements.js").Components("StockStepper", "StockSlider"))
	}))
	user := client.Create(factories.User)
	stocked := func(stock int) models.Product {
		return client.Create(factories.Product, func(p *models.Product) { p.Name, p.Stock = "Shelf lamp", stock })
	}
	low, between, high := stocked(9), stocked(40), stocked(41)

	page := client.ActingAs(&user).Get("/admin/products?search=Shelf+lamp&filter[stock][min]=10&filter[stock][max]=40").AssertOK()
	halogentest.ReadList(t, page).AssertCanSeeTableRecords(between.Slug).AssertCanNotSeeTableRecords(low.Slug, high.Slug)
	every := client.ActingAs(&user).Get("/admin/products?search=Shelf+lamp&filter[stock][min]=ten").AssertOK()
	halogentest.ReadList(t, every).AssertCanSeeTableRecords(low.Slug, between.Slug, high.Slug)
}

func TestACustomFilterWithoutAQueryStopsTheBoot(t *testing.T) {
	err := admin.Panel().Resources(admin.Products().Table(func(p *models.Product) *table.Table {
		return table.New(table.NewTextColumn(&p.Name)).Filters(table.NewCustomFilter[admin.StockBounds]("stock", "StockSlider"))
	})).Check()
	if want := "the stock filter has no query: give it one with QueryFunc"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error %v doesn't say %s", err, want)
	}
}

// A pinner is a customer who pins one of their orders, which a plugin's
// table would hold.
type pinner struct {
	ID          int64     `json:"id"`
	Name        string    `json:"name"`
	PinnedOrder *int64    `json:"pinned_order" db:"-"`
	UpdatedAt   time.Time `json:"updated_at"`
}

func (pinner) TableName() string { return "customers" }

// pinnedOrders pins each customer's first order until they pin another, and
// refuses an order of another customer's.
type pinnedOrders struct{}

func (pinnedOrders) Load(ctx context.Context, records []*pinner) ([]*int64, error) {
	pinned := make([]*int64, len(records))
	for i, customer := range records {
		ids, err := model.Query[models.Order]().WhereEq("customer_id", customer.ID).OrderBy("id").Limit(1).Pluck[int64](ctx, "id")
		if err != nil {
			return nil, err
		}
		if len(ids) > 0 {
			pinned[i] = &ids[0]
		}
	}

	return pinned, nil
}

func (pinnedOrders) Save(context.Context, *pinner, *int64, *form.Save) (*form.Change, error) {
	return nil, nil
}

func (pinnedOrders) Check(ctx context.Context, customer *pinner, order *int64, check *form.Check) error {
	if order == nil {
		return nil
	}
	if customer != nil {
		theirs, err := model.Query[models.Order]().WhereEq("id", *order).WhereEq("customer_id", customer.ID).Exists(ctx)
		if err != nil || theirs {
			return err
		}
	}
	var invalid validation.Errors
	invalid.Add(check.Field, "Pin one of the customer's own orders.")

	return &web.InputError{Fields: invalid}
}

// servePinners serves the pinners' resource and the phone cards' with the
// components that draw their fields.
func servePinners(t *testing.T) *laraveltest.Client {
	t.Helper()
	pinners := panels.NewResource[pinner]().Policy(allowed[pinner]()).
		WithoutCreatePage().
		Form(func(p *pinner) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required(), form.NewRelatedCustomField[pinner](&p.PinnedOrder, "OrderPicker", pinnedOrders{}))
		}).
		Infolist(func(p *pinner) *entries.Infolist {
			return entries.New(entries.NewRelatedCustomEntry(&p.PinnedOrder, "PinnedOrderCard"))
		}).
		Table(func(p *pinner) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	cardholders := panels.NewResource[cardholder]().Policy(allowed[cardholder]()).
		WithoutCreatePage().
		Form(func(c *cardholder) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required(), form.NewRelatedCustomField[cardholder](&c.Card, "PhoneCard", phoneCards{}))
		}).
		Table(func(c *cardholder) *table.Table { return table.New(table.NewTextColumn(&c.Name)) })

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(pinners, cardholders).
			AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "pinners", elements, "elements.js").Components("OrderPicker", "PinnedOrderCard", "PhoneCard"))
	}))
}

func TestAnEditsCheckReadsTheRecordThatTheEditChanges(t *testing.T) {
	client := servePinners(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order, theirs := client.Create(factories.Order), client.Create(factories.Order)
	edit := fmt.Sprintf("/admin/pinners/%d", order.CustomerID)
	browser := client.ActingAs(&staff).WithoutRedirects()
	pinning := func(order int64) map[string]any { return map[string]any{"name": "Ada", "pinned_order": order} }

	browser.PatchJSON(edit, pinning(theirs.ID)).AssertUnprocessable().AssertInvalidMessage("pinned_order", "Pin one of the customer's own orders.")
	browser.WithPrecognition().PatchJSON(edit, pinning(theirs.ID)).AssertUnprocessable().AssertInvalid("pinned_order")
	browser.WithPrecognition().PatchJSON(edit, pinning(order.ID)).AssertSuccessfulPrecognition()
	browser.PatchJSON(edit, pinning(order.ID)).AssertFound()
}

func TestACustomEntryShowsWhatARelatedValuesFieldLoads(t *testing.T) {
	client := servePinners(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)

	page := client.ActingAs(&staff).Get(fmt.Sprintf("/admin/pinners/%d", order.CustomerID)).AssertOK()
	halogentest.ReadInfolist(t, page).AssertInfolistEntryExists("pinned_order").AssertInfolistEntryState("pinned_order", order.ID)
}

// A cardholder is a customer with a phone card, which a plugin draws.
type cardholder struct {
	ID    int64      `json:"id"`
	Name  string     `json:"name"`
	Phone *string    `json:"phone"`
	Card  *phoneCard `json:"phone_card" db:"-"`
}

func (cardholder) TableName() string { return "customers" }

type phoneCard struct {
	Phone *string `json:"phone"`
	Link  string  `json:"link"`
}

var signatures atomic.Int64

// phoneCards gives each customer's phone with a link to call it, which each
// read signs again, as a media collection's URLs are.
type phoneCards struct{}

func (phoneCards) Load(_ context.Context, records []*cardholder) ([]*phoneCard, error) {
	cards := make([]*phoneCard, len(records))
	for i, customer := range records {
		cards[i] = &phoneCard{Phone: customer.Phone, Link: fmt.Sprintf("/phones/%d?signature=%d", customer.ID, signatures.Add(1))}
	}

	return cards, nil
}

func (phoneCards) Save(context.Context, *cardholder, *phoneCard, *form.Save) (*form.Change, error) {
	return nil, nil
}

func (phoneCards) Version(card *phoneCard) any {
	return card.Phone
}

func TestTheEditPagesVersionHoldsWhatARelatedValueVersions(t *testing.T) {
	client := servePinners(t)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	edit := fmt.Sprintf("/admin/cardholders/%d/edit", customer.ID)
	browser := client.ActingAs(&staff).Client.From(edit)
	save := func(name string, change func()) *webtest.Response {
		page := browser.Get(edit).AssertOK()
		input := halogentest.ReadFormPage(t, page).Submitted()
		input["name"], input["version"] = name, page.Prop[any]("record.version")
		change()
		return halogentest.ResourceAt("/admin/cardholders").SubmittedFrom(t, page).Update(t, browser, customer.ID, input)
	}

	// The save reads the card again, with a link that it signs again.
	save("Ada", func() {}).AssertFlashMissing("conflict")
	save("Bea", func() {
		if _, err := db.Table("customers").Where("id", "=", customer.ID).Update(client.Context(), db.Values{"phone": "+1 555 0100"}); err != nil {
			t.Fatal(err)
		}
	}).AssertFlash("conflict.theirs.phone_card.phone", "+1 555 0100")
}
