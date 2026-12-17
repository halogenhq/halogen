package samples

import (
	"context"
	"net/url"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	shop "shop/admin"
	"shop/database/factories"
	shelf "shop/docs/resources/record-pages/shelf"
	reports "shop/docs/widgets/dashboards/filters/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// delivery is a supplier's delivery, which an admin books in with its slip.
type delivery struct {
	Supplier  string  `json:"supplier"`
	Reference string  `json:"reference"`
	Slip      *string `json:"slip"`
}

func deliveryPage(booked *delivery) *halogen.Page[delivery, models.User] {
	return halogen.NewPage[delivery]("Delivery", policies.ViewPanel).
		Form(func(d *delivery) *form.Form {
			return form.New(
				form.NewTextInput(&d.Supplier).Required().AfterStateUpdated(func(_ context.Context, state *form.State) error {
					if supplier, ok := state.Get(&d.Supplier); ok {
						state.Set(&d.Reference, strings.ToUpper(supplier)+"-1")
					}

					return nil
				}),
				form.NewTextInput(&d.Reference).Required(),
				form.NewFileUpload(&d.Slip).Disk("public").Directory("slips").AcceptedFileTypes("application/pdf"),
			)
		}).
		SubmitFor(policies.UpdateSettings).
		SubmitFunc(func(_ context.Context, _ *models.User, d delivery) (*halogen.Notification, error) {
			*booked = d

			return nil, nil
		})
}

func pdf(name string) webtest.File {
	return webtest.File{Field: "file", Name: name, Content: []byte("%PDF-1.4\n1 0 obj << >> endobj\n%%EOF\n")}
}

func upload(browser *webtest.Client, page, field string, file webtest.File) *webtest.Response {
	return browser.WithHeader("Accept", "application/json").
		Upload("/admin/uploads?"+url.Values{"page": {page}, "field": {field}}.Encode(), nil, file)
}

func offers(options []schema.SelectOption, label string) bool {
	return slices.ContainsFunc(options, func(option schema.SelectOption) bool { return option.Label == label })
}

func withPanel(panel *halogen.Panel[models.User]) laraveltest.Option {
	return laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = panel
	})
}

func TestAPagesLiveFieldAndUploadFollowItsSubmit(t *testing.T) {
	var booked delivery
	client := tests.New(t, withPanel(shop.Panel().Pages(deliveryPage(&booked))), laraveltest.FakeDisk("local", "public"))
	user := client.Create(factories.User)
	member := client.Create(factories.User.State(factories.Staff))
	admin, staff := client.ActingAs(&user).Client, client.ActingAs(&member).Client
	const page = "/admin/delivery"

	blank := map[string]any{"supplier": "", "reference": "", "slip": nil}
	state := halogentest.ResourceAt(page).FormState(blank).Set("supplier", "Saigon")
	state.Send(t, admin).AssertSet("reference", "SAIGON-1").AssertNotSet("slip")
	state.Send(t, staff).Response.AssertForbidden()
	halogentest.ResourceAt(page).FormState(blank).Set("reference", "A1").Send(t, admin).Response.AssertNotFound()

	upload(staff, "delivery", "slip", pdf("slip.pdf")).AssertForbidden()
	upload(admin, "delivery", "supplier", pdf("slip.pdf")).AssertNotFound()
	upload(admin, "delivery", "slip", webtest.FakeImage("file", "slip.png", 16, 16)).AssertUnprocessable().AssertInvalid("file")
	token := upload(admin, "delivery", "slip", pdf("slip.pdf")).AssertOK().JSON[map[string]string]()["token"]

	admin.WithoutRedirects().
		PatchJSON(page, map[string]any{"supplier": "Saigon", "reference": "SAIGON-1", "slip": token}).
		AssertRedirect(page)
	if booked.Reference != "SAIGON-1" || booked.Slip == nil || !strings.HasPrefix(*booked.Slip, "slips/") {
		t.Fatalf("the page booked %+v", booked)
	}
	client.Disk("public").AssertExists(*booked.Slip)
}

// restock orders a category's products again.
type restock struct {
	CategoryID int64            `json:"category_id"`
	Category   *models.Category `json:"category,omitzero" model:"belongs_to"`
}

func TestASchemaPagesSelectOffersTheCategoriesToWhomMaySubmit(t *testing.T) {
	var chosen int64
	restocks := halogen.NewPage[restock]("Restock", policies.ViewPanel).
		Form(func(r *restock) *form.Form {
			return form.New(form.NewSelect(&r.CategoryID).Relationship(&r.Category, "name").Required())
		}).
		MountFunc(func(context.Context, *models.User) (*restock, error) { return &restock{CategoryID: chosen}, nil }).
		SubmitFor(policies.UpdateSettings).
		SubmitFunc(func(_ context.Context, _ *models.User, r restock) (*halogen.Notification, error) {
			chosen = r.CategoryID

			return nil, nil
		})
	client := tests.New(t, withPanel(shop.Panel().Pages(restocks)))
	user := client.Create(factories.User)
	member := client.Create(factories.User.State(factories.Staff))
	admin, staff := client.ActingAs(&user).Client, client.ActingAs(&member).Client
	category, err := model.Query[models.Category]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	chosen = category.ID
	const page = "/admin/restock"

	staff.Get(page).AssertOK().
		AssertPropMissing("page.submit").
		AssertProp("optionLabels.category_id", category.Name)
	options := page + "/fields/category_id/options?search=" + url.QueryEscape(category.Name)
	if found := admin.GetJSON(options).AssertOK().JSON[[]schema.SelectOption](); !offers(found, category.Name) {
		t.Errorf("the search for %s finds %v", category.Name, found)
	}
	staff.GetJSON(options).AssertForbidden()
	admin.GetJSON(page + "/fields/no_such_field/options").AssertNotFound()

	admin.From(page).PatchJSON(page, map[string]any{"category_id": 0}).AssertInvalid("category_id")
}

func TestARecordPageLoadsOptionsAndKeepsItsUpload(t *testing.T) {
	products := shop.Products().RecordSubNavigation(panels.NewSubNavigation[models.Product]().Edit().Page(shelf.ShelfPage()))
	client := tests.New(t, withPanel(shop.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).
		Renderer(react.New()).
		Resources(products, shop.Categories(), shop.Tags())), laraveltest.FakeDisk("local", "public"))
	user := client.Create(factories.User)
	member := client.Create(factories.User.State(factories.Staff))
	admin, staff := client.ActingAs(&user).Client, client.ActingAs(&member).Client
	product, err := model.Query[models.Product]().With("category").WhereEq("slug", "linen-apron").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	const record = "/admin/products/linen-apron"
	const page = record + "/shelf"

	admin.Get(page).AssertOK().AssertInertia("Halogen/Pages/Show").
		AssertProp("record.sku", product.SKU).
		AssertProp("optionLabels.category_id", product.Category.Name).
		AssertProp("page.submit", true).
		AssertProp("subNavigation.1.url", page).
		AssertProp("breadcrumbs.2.title", "Shelf")
	// The staff open every product, and only the admins save one.
	staff.Get(page).AssertOK().AssertPropMissing("page.submit")
	staff.PatchJSON(page, map[string]any{"sku": product.SKU}).AssertForbidden()
	admin.Get("/admin/products/no-such-product/shelf").AssertNotFound()
	admin.Get(record + "/no-such-page").AssertNotFound()

	options := page + "/fields/category_id/options?search=" + url.QueryEscape(product.Category.Name)
	found := admin.GetJSON(options).AssertOK().JSON[[]schema.SelectOption]()
	if !offers(found, product.Category.Name) {
		t.Errorf("the search for %s finds %v", product.Category.Name, found)
	}
	staff.GetJSON(options).AssertForbidden()
	admin.GetJSON(page + "/fields/sku/options").AssertNotFound()

	const place = "products/linen-apron/shelf"
	upload(staff, place, "manual", pdf("manual.pdf")).AssertForbidden()
	token := upload(admin, place, "manual", pdf("manual.pdf")).AssertOK().JSON[map[string]string]()["token"]
	admin.WithoutRedirects().
		PatchJSON(page, map[string]any{"sku": product.SKU, "category_id": product.CategoryID, "manual": token}).
		AssertRedirect(page)
	saved := client.Find[models.Product](product.ID)
	if saved.Manual == nil || !strings.HasPrefix(*saved.Manual, "manuals/") {
		t.Fatalf("the product's manual is %v", saved.Manual)
	}
	client.Disk("public").AssertExists(*saved.Manual)
}

func TestADashboardReadsItsFiltersFromTheQuery(t *testing.T) {
	client := client(t, shop.Panel().Dashboards(reports.ReportsDashboard()))
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff).Client
	category, err := model.Query[models.Category]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	const dashboard = "/admin/reports"

	query := url.Values{"filters[from]": {"2026-11-01"}, "filters[to]": {"2026-11-30"}, "filters[category_id]": {strconv.FormatInt(category.ID, 10)}}
	browser.Get(dashboard+"?"+query.Encode()).AssertOK().
		AssertInertia("Halogen/Dashboard").
		AssertProp("filters.from", "2026-11-01").
		AssertProp("filters.to", "2026-11-30").
		AssertProp("optionLabels.category_id", category.Name).
		AssertPropCount("filterErrors", 0)
	garden := models.Category{ID: 1_234_567, Name: "Garden", Slug: "garden"}
	if err := model.Create(client.Context(), &garden); err != nil {
		t.Fatal(err)
	}
	browser.Get(dashboard+"?filters[category_id]=1234567").AssertOK().
		AssertProp("optionLabels.category_id", garden.Name)
	refused := browser.Get(dashboard + "?" + url.Values{"filters[from]": {"soon"}}.Encode()).AssertOK()
	if errs := refused.Prop[map[string]string]("filterErrors"); errs["from"] == "" {
		t.Errorf("the dashboard refuses the first day soon with %v", errs)
	}

	found := browser.GetJSON(dashboard + "/fields/category_id/options?search=" + url.QueryEscape(category.Name)).
		AssertOK().JSON[[]schema.SelectOption]()
	if !offers(found, category.Name) {
		t.Errorf("the search for %s finds %v", category.Name, found)
	}
	browser.GetJSON(dashboard + "/fields/from/options").AssertNotFound()
}
