package samples

import (
	"context"
	"fmt"
	"maps"
	"slices"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/admin/plugins"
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
			halogentest.AssertPanelBoots(t, admin.Panel().Resources(products).
				AssetModules(halogen.NewEmbeddedAssetModule(react.New(), "stock-parts", elements, "elements.js").
					Components("StockLevel", "StockLevelEntry", "StockSlider", "ShelfTag")))
		})
	}
}

func TestThePanelBootsWithEachRelatedValue(t *testing.T) {
	for name, products := range map[string]*halogen.Resource[models.Product, models.User]{
		"default":        admin.Products().Form(admin.StockForm),
		"columns":        admin.Products().Form(reorderForm).Table(admin.ReorderTable).Infolist(admin.ReorderInfolist),
		"custom columns": admin.Products().Form(reorderForm).Table(admin.MarkedTable).Infolist(admin.MarkedInfolist),
		"tags":           admin.Products().Form(admin.TagsForm),
		"certificates":   admin.Products().Form(admin.CertificatesForm),
	} {
		t.Run(name, func(t *testing.T) {
			halogentest.AssertPanelBoots(t, relatedPanel(products))
		})
	}
	err := relatedPanel(admin.Products().Form(func(p *models.Product) *form.Form {
		return form.New(form.NewRelatedCustomField[models.Product](&p.TagSlugs, "TagPicker", admin.TagSlugs{}))
	})).Check()
	if want := "the tag limit is 0"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error %v doesn't say %s", err, want)
	}
}

func TestThePanelBootsWithAnActionThatTakesASignature(t *testing.T) {
	halogentest.AssertPanelBoots(t, shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		DatabaseNotifications(shop.Notifications).
		Resources(ownActions(shop.Orders().RecordActions(action.NewRecordAction(admin.SignForDelivery{}))), shop.Products(), shop.Customers(), shop.OrderItems(), shop.Categories(), shop.Tags()).
		AssetModules(halogen.NewEmbeddedAssetModule(react.New(), "signatures", elements, "elements.js").Components("SignatureBox")))
}

func reorderForm(p *models.Product) *form.Form {
	return form.New(form.NewRelatedCustomField[models.Product](&p.ReorderBelow, "StockAlertsReorderPoint", plugins.ReorderPoints{}))
}

func relatedPanel(products *halogen.Resource[models.Product, models.User]) *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		Resources(products, shop.Categories(), shop.Tags()).
		AssetModules(halogen.NewEmbeddedAssetModule(react.New(), "related-values", elements, "elements.js").
			Components("StockStepper", "StockAlertsReorderPoint", "TagPicker", "CertificatesInput", "ReorderMark", "ReorderMarkEntry"))
}

func TestTheTagPickerChecksAndSavesTheTagsItSearches(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = relatedPanel(admin.Products().Form(admin.TagsForm))
	}))
	user, product := client.Create(factories.User), client.Create(factories.Product)
	if err := db.Table("tags").Insert(client.Context(), db.Values{"name": "Zebra print", "slug": "zebra-print"}); err != nil {
		t.Fatal(err)
	}

	found, err := admin.TagSlugs{}.Search(client.Context(), "ebra pr")
	if err != nil || len(found) != 1 || found[0].Value != "zebra-print" {
		t.Fatalf("the search found %v: %v", found, err)
	}
	edit := "/admin/products/" + product.Slug
	editor := client.ActingAs(&user).Client.WithoutRedirects()
	editor.WithHeader("If-Match", "*").PatchJSON(edit, map[string]any{"name": "Vase", "stock": 1, "tag_slugs": []string{"zebra-print"}}).AssertFound()
	client.AssertDatabaseHas("product_tag", db.Values{"product_id": product.ID})
	editor.WithHeader("If-Match", "*").PatchJSON(edit, map[string]any{"name": "Vase", "stock": 1, "tag_slugs": []string{"nowhere"}}).AssertUnprocessable()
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

	browser.WithHeader("If-Match", "*").PatchJSON(edit, pinning(theirs.ID)).AssertUnprocessable().AssertInvalidMessage("pinned_order", "Pin one of the customer's own orders.")
	browser.WithPrecognition().PatchJSON(edit, pinning(theirs.ID)).AssertUnprocessable().AssertInvalid("pinned_order")
	browser.WithPrecognition().PatchJSON(edit, pinning(order.ID)).AssertSuccessfulPrecognition()
	browser.WithHeader("If-Match", "*").PatchJSON(edit, pinning(order.ID)).AssertFound()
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
		input["name"] = name
		change()
		return halogentest.ResourceAt("/admin/cardholders").SubmittedFrom(t, page).AtVersion(page.Prop[schema.RecordVersion]("record.$version")).Update(t, browser, customer.ID, input)
	}

	// The save reads the card again, with a link that it signs again.
	save("Ada", func() {}).AssertFlashMissing("conflict")
	save("Bea", func() {
		if _, err := db.Table("customers").Where("id", "=", customer.ID).Update(client.Context(), db.Values{"phone": "+1 555 0100"}); err != nil {
			t.Fatal(err)
		}
	}).AssertFlash("conflict.theirs.phone_card.phone", "+1 555 0100")
}

// A staffedStore is a store with the team members who run it, which a plugin's
// table would hold.
type staffedStore struct {
	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	Slug      string    `json:"slug"`
	Staff     []string  `json:"staff" db:"-"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

func (staffedStore) TableName() string { return "stores" }

// storeStaff keeps a store's team by their emails, in the store_user rows.
// An import's cell names them one after another. Each save notes the name
// that the store's row holds as it writes beside it.
type storeStaff struct{ named *[]string }

func (storeStaff) Load(ctx context.Context, records []*staffedStore) ([][]string, error) {
	staff := make([][]string, len(records))
	for i, store := range records {
		emails, err := staffOf(ctx, store.ID)
		if err != nil {
			return nil, err
		}
		staff[i] = emails
	}

	return staff, nil
}

func (storeStaff) Check(ctx context.Context, _ *staffedStore, emails []string, check *form.Check) error {
	var invalid validation.Errors
	for i, email := range emails {
		found, err := model.Query[models.User]().WhereEq("email", email).Exists(ctx)
		if err != nil {
			return err
		}
		if !found {
			invalid.Add(fmt.Sprintf("%s.%d", check.Field, i), "Pick one of the team.")
		}
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

func (s storeStaff) Save(ctx context.Context, store *staffedStore, emails []string, save *form.Save) (*form.Change, error) {
	names, err := db.Table("stores").Where("id", "=", store.ID).Pluck[string](ctx, "name")
	if err != nil {
		return nil, err
	}
	*s.named = append(*s.named, names...)
	var old []string
	if !save.Created {
		if old, err = staffOf(ctx, store.ID); err != nil {
			return nil, err
		}
	}
	ids, err := model.Query[models.User]().WhereIn("email", emails).Pluck[int64](ctx, "id")
	if err != nil {
		return nil, err
	}
	if _, err := db.Table("store_user").Where("store_id", "=", store.ID).Delete(ctx); err != nil {
		return nil, err
	}
	for _, id := range ids {
		if err := db.Table("store_user").Insert(ctx, db.Values{"store_id": store.ID, "user_id": id}); err != nil {
			return nil, err
		}
	}
	current, err := staffOf(ctx, store.ID)
	if err != nil || !save.Created && slices.Equal(old, current) {
		return nil, err
	}
	// A create had no team before it.
	change := &form.Change{New: current}
	if !save.Created {
		change.Old = old
	}

	return change, nil
}

func (storeStaff) Import(_ context.Context, cell string) ([]string, error) {
	return strings.Split(cell, ", "), nil
}

// staffOf returns the emails of the team that runs the store whose key is
// store, in their order.
func staffOf(ctx context.Context, store int64) ([]string, error) {
	ids, err := db.Table("store_user").Where("store_id", "=", store).Pluck[int64](ctx, "user_id")
	if err != nil || len(ids) == 0 {
		return []string{}, err
	}

	return model.Query[models.User]().WhereIn("id", ids).OrderBy("email").Pluck[string](ctx, "email")
}

// renameStore puts "Outlet" after the store's name, which the toast's Undo
// takes back.
type renameStore struct{}

func (renameStore) Definition(d *action.Definition[staffedStore, struct{}]) *action.Definition[staffedStore, struct{}] {
	return d.Undoable()
}

func (renameStore) Authorize(context.Context, *models.User, *staffedStore) error {
	return nil
}

func (renameStore) Handle(ctx context.Context, store *staffedStore, _ *models.User, _ struct{}) (*action.Result, error) {
	return action.Success("Renamed."), model.Update(ctx, store, db.Values{"name": store.Name + " Outlet"})
}

// serveStores serves the stores' resource, whose form keeps each store's
// team, and notes in named the name that each save of the team finds.
func serveStores(t *testing.T, named *[]string) *laraveltest.Client {
	t.Helper()
	stores := panels.NewResource[staffedStore]().Slug("stores").Policy(allowed[staffedStore]()).
		Form(func(s *staffedStore) *form.Form {
			return form.New(
				form.NewTextInput(&s.Name).Required(),
				form.NewTextInput(&s.Slug).Required(),
				form.NewRelatedCustomField[staffedStore](&s.Staff, "StaffInput", storeStaff{named: named}),
			)
		}).
		Table(func(s *staffedStore) *table.Table { return table.New(table.NewTextColumn(&s.Name)) }).
		RecordActions(action.NewRecordAction(renameStore{})).
		Import(func(s *staffedStore) *imports.Importer {
			return imports.New(imports.NewColumn(&s.Name), imports.NewColumn(&s.Slug), imports.NewColumn(&s.Staff))
		})

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
			DatabaseNotifications(shop.Notifications).
			Resources(stores).
			AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "stores", elements, "elements.js").Components("StaffInput"))
	}))
}

func TestARelatedValueGoesThroughEveryWriteOfItsRecord(t *testing.T) {
	var named []string
	client := serveStores(t, &named)
	ctx := client.Context()
	staff := client.Create(factories.User.State(factories.Staff))
	for _, email := range []string{"ada@example.com", "bea@example.com"} {
		client.Create(factories.User, func(u *models.User) { u.Email = email })
	}
	events := eventtest.New(client, eventtest.Only(halogen.RecordCreated{}, halogen.RecordUpdated{}))
	browser := client.ActingAs(&staff).Client.From("/admin/stores")
	stores := halogentest.ResourceAt("/admin/stores")
	staffChange := func(changes []halogen.FieldChange) string {
		for _, change := range changes {
			if change.Field == "staff" {
				return string(change.Old) + " -> " + string(change.New)
			}
		}
		return ""
	}

	stores.Store(t, browser.WithoutRedirects(), map[string]any{"name": "Hanoi", "slug": "hanoi", "staff": []string{"bea@example.com", "ada@example.com"}}).AssertFound()
	store, err := model.Query[staffedStore]().WhereEq("slug", "hanoi").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if got, err := staffOf(ctx, store.ID); err != nil || !slices.Equal(got, []string{"ada@example.com", "bea@example.com"}) {
		t.Fatalf("the created store's team is %v, %v", got, err)
	}
	if created := events.Dispatched[halogen.RecordCreated](); len(created) != 1 || staffChange(created[0].Changes) != `null -> ["ada@example.com","bea@example.com"]` {
		t.Errorf("the create's event tells %+v", created)
	}

	// An edit writes the team after the store's row, whose new name the team's save finds.
	edit := fmt.Sprintf("/admin/stores/%d/edit", store.ID)
	page := browser.Get(edit).AssertOK()
	input := halogentest.ReadFormPage(t, page).Submitted()
	input["name"], input["staff"] = "Hanoi Old Quarter", []string{"ada@example.com"}
	stores.SubmittedFrom(t, page).AtVersion(page.Prop[schema.RecordVersion]("record.$version")).Update(t, browser.From(edit), store.ID, input).AssertFlashMissing("conflict")
	if want := []string{"Hanoi", "Hanoi Old Quarter"}; !slices.Equal(named, want) {
		t.Errorf("the team's saves found the store's row named %v, not %v", named, want)
	}
	if updated := events.Dispatched[halogen.RecordUpdated](); len(updated) != 1 || staffChange(updated[0].Changes) != `["ada@example.com","bea@example.com"] -> ["ada@example.com"]` {
		t.Errorf("the edit's event tells %+v", updated)
	}

	// A save of the team alone moves the version, so the page opened before it conflicts.
	page = browser.Get(edit).AssertOK()
	opened := halogentest.ReadFormPage(t, page).Submitted()
	alone := maps.Clone(opened)
	alone["staff"] = []string{"bea@example.com"}
	client.Travel(time.Minute)
	stores.Update(t, browser.WithoutRedirects(), store.ID, alone).AssertFound()
	opened["staff"] = []string{"ada@example.com", "bea@example.com"}
	stores.SubmittedFrom(t, page).AtVersion(page.Prop[schema.RecordVersion]("record.$version")).Update(t, browser.From(edit), store.ID, opened).AssertFlash("conflict.theirs.staff", []any{"bea@example.com"})
	if got, err := staffOf(ctx, store.ID); err != nil || !slices.Equal(got, []string{"bea@example.com"}) {
		t.Fatalf("the stale save left the team %v, %v", got, err)
	}

	// An undo of a run that renamed the store puts the name back and keeps the team.
	ran := halogentest.CallAction(browser, fmt.Sprintf("/admin/stores/%d", store.ID), "rename-store", nil)
	halogentest.AssertNotified(t, browser.PostJSON(halogentest.UndoURL(t, ran), map[string]any{}), schema.StatusSuccess, "Change undone")
	client.AssertDatabaseHas("stores", db.Values{"id": store.ID, "name": "Hanoi Old Quarter"})
	if got, err := staffOf(ctx, store.ID); err != nil || !slices.Equal(got, []string{"bea@example.com"}) {
		t.Fatalf("the undo left the team %v, %v", got, err)
	}

	row := func(slug, staff string) [][2]string {
		return [][2]string{{"Name", "Store " + slug}, {"Slug", slug}, {"Staff", staff}}
	}
	imported, err := halogentest.ImportRow(t, ctx, "admin", "", "stores", &staff, row("saigon", "bea@example.com, ada@example.com"), nil)
	if err != nil || imported != halogentest.ImportOutcomeImported() {
		t.Fatalf("the import's row was %v, %v", imported, err)
	}
	saigon, err := model.Query[staffedStore]().WhereEq("slug", "saigon").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if got, err := staffOf(ctx, saigon.ID); err != nil || !slices.Equal(got, []string{"ada@example.com", "bea@example.com"}) {
		t.Errorf("the imported store's team is %v, %v", got, err)
	}
	refused, err := halogentest.ImportRow(t, ctx, "admin", "", "stores", &staff, row("hue", "cy@example.com"), nil)
	if err != nil || refused != halogentest.ImportOutcomeFailed("Pick one of the team.") {
		t.Errorf("an unknown member's row was %v, %v", refused, err)
	}
}
