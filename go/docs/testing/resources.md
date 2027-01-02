# Testing Resources

Test the lists, forms, permissions, exports, pages and widgets of your panel as each role.

## Introduction

To test a resource, open one of its pages as a user and check what the page shows. After a save, check the database too. This page starts with the list and the form, then covers permissions, exports, pages and widgets.

This test searches the orders for a number, then opens the Edit page of the order that it finds:

```go title="tests/orders_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestStaffFindAnOrderByNumber(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	other := client.Create(factories.Order)
	browser := client.ActingAs(&staff)

	list := browser.Get("/admin/orders?search=" + order.Number).AssertOK()
	halogentest.ReadList(t, list).
		AssertTableColumnExists("number").
		AssertCountTableRecords(1).
		AssertCanSeeTableRecords(order.Number).
		AssertCanNotSeeTableRecords(other.Number)

	edit := browser.Get("/admin/orders/"+order.Number+"/edit").AssertOK().
		AssertProp("record.status", "pending")
	halogentest.ReadFormPage(t, edit).AssertFormFieldExists("number")
}

```

The test names an order by its number, because Shop uses the number in the address. The second order proves that the search leaves something out.

Read a list with `ReadList`, a form with `ReadFormPage` and a View page with `ReadInfolist`. Read any other value of the page with Laravel's `AssertProp` and `AssertPropMissing`.

## Testing the list

### Searching, sorting and filtering

You may combine a search, a sort and filters in one request. Check the order of the rows as well:

```go title="tests/products_test.go"
import (
	"fmt"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffFindActiveHeadphones(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	shelf := client.Create(factories.Category)
	product := factories.Product.For(shelf)
	active := func(name string) func(*models.Product) {
		return func(p *models.Product) {
			p.Name, p.Status = name, models.ProductStatusActive
		}
	}
	aria := client.Create(product, active("Aria headphones"))
	solo := client.Create(product, active("Solo headphones"))
	draft := client.Create(product, func(p *models.Product) { p.Name = "Echo headphones" })
	cable := client.Create(product, active("Studio cable"))

	url := fmt.Sprintf("/admin/products?search=headphones&sort=-name&filter[status]=active&filter[category]=%d", shelf.ID)
	page := client.ActingAs(&staff).Get(url).AssertOK()
	halogentest.ReadList(t, page).
		AssertTableFilterExists("status").
		AssertCountTableRecords(2).
		AssertCanSeeTableRecords(aria.Slug, solo.Slug).
		AssertCanNotSeeTableRecords(draft.Slug, cable.Slug)
	page.AssertProp("records.data.0.name", solo.Name)
}

```

The count covers every record that matches, on all pages. If the list has a [count limit](../tables/sorting-and-pagination.md#limiting-the-count), the number isn't exact above that limit. If the list [skips the count](../tables/sorting-and-pagination.md#skipping-the-count), you get the number of rows on this page.

Write the search, the sort and the filters in the address, as the browser does. For example, `sort=-status,placed_at` sorts by status from Z to A, then by date.

The address also takes `tab`, `group`, `page` and `per_page`. To search in one column, add `search_columns[email]`. The labels above a filtered list are in `filterIndicators`.

Some lists [load their rows after the page](../production/performance.md). Call `LoadTable` before you check these rows. If the page already has its rows, `LoadTable` returns it unchanged. To prove that the rows do load later, check first that `records` is missing.

### Testing tabs and saved views

This test opens the **Pending** tab. The tab must list a pending order and leave out a shipped one:

```go title="tests/orders_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestThePendingTabHoldsPendingOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusPending })
	shipped := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusShipped })

	response := client.ActingAs(&staff).Get("/admin/orders?tab=pending&search=" + pending.Number)

	halogentest.ReadList(t, response).AssertCanSeeTableRecords(pending.Number)

	response = client.ActingAs(&staff).Get("/admin/orders?tab=pending&search=" + shipped.Number)

	halogentest.ReadList(t, response).AssertCanNotSeeTableRecords(shipped.Number)
}

```

You may also test each step of a [saved view](../tables/tabs-and-saved-views.md):

- Save it with `SaveView` and a `View`, which has `Layout`, `Shared` and `IsDefault`.
- Read it with `SavedView`, or read them all with `SavedViews`.
- Change it with `UpdateView`, and delete it with `DeleteView`.
- Check that another user can't see it with `AssertSavedViewMissing`.

For a [lens](../resources/lenses.md), open its address, such as `/admin/products/lenses/low-stock`.

### Testing the global search

The page about [global search](../resources/global-search.md#testing-global-search) has a test that finds a record. Send a search with `GlobalSearch`, and read the answer with `AssertGlobalSearch`. Then check the results:

- Read what a resource found with `AssertGlobalSearchGroup`, or check that it found nothing with `AssertGlobalSearchGroupMissing`.
- Check which page a result opens with `AssertGlobalSearchResultURL`.
- Check that no result opens a page with `AssertGlobalSearchResultMissing`.

### Testing an editable column

A cell saves without the form, so test who may change it. In Shop, staff can't feature a product:

```go title="tests/products_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffCannotFeatureAProduct(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	product := client.Create(factories.Product, func(p *models.Product) { p.Name = "Linen armchair" })
	browser := client.ActingAs(&staff).Client
	page := browser.Get("/admin/products?search=Linen").AssertOK()
	halogentest.ReadList(t, page).AssertCanSeeTableRecords(product.Slug)
	halogentest.UpdateColumn(browser, "/admin/products/"+product.Slug, "featured", true, nil).AssertForbidden()
	stored := client.Find[models.Product](product.ID)
	if stored.Featured {
		t.Fatal("staff changed the home page")
	}
}

```

If the list sends the version of each record, pass it on as the last argument, which `TableRecordVersion` reads from the list. Without one, the kit writes over any version. To test [reordering](../tables/reordering.md), call `Reorder` with the keys in their new order. For a [tree](../tables/tree.md#testing-a-move), call `Move` with the record's new parent.

### Testing rows from another source

If your table reads its rows from [another source](../tables/custom-data.md), that source sorts them. Rows with equal values must always come in the same order, or a row may show up on two pages:

```go title="tests/shipping_rates_test.go"

func TestTiedRatesKeepTheirOrderAcrossPages(t *testing.T) {
	price := numeric.MustParse("8.50")
	rates := []admin.ShippingRate{
		{Service: "Priority", Price: price, Days: 2},
		{Service: "Ground", Price: numeric.MustParse("4.00"), Days: 5},
		{Service: "Express", Price: price, Days: 1},
		{Service: "Courier", Price: price, Days: 1},
	}
	page := admin.ShippingRatesPage(func(_ context.Context, user *models.User) ([]admin.ShippingRate, error) {
		if user.Role != models.RoleStaff {
			t.Fatalf("unexpected role %v", user.Role)
		}
		return rates, nil
	})
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Pages(page)
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff)
	const list = "/admin/shipping-rates?table[sort]=-price"
	first := browser.Get(list).AssertOK()
	halogentest.ReadFormPage(t, first)
	first.AssertProp("table.records.total", 4).
		AssertProp("table.records.data.0.service", "Courier").
		AssertProp("table.records.data.1.service", "Express")
	second := browser.Get(list + "&table[page]=2").AssertOK()
	halogentest.ReadFormPage(t, second)
	second.AssertProp("table.records.data.0.service", "Priority").
		AssertProp("table.records.data.1.service", "Ground")

	cheapest := browser.Get("/admin/shipping-rates").AssertOK()
	halogentest.ReadFormPage(t, cheapest)
	cheapest.AssertProp("table.records.data.0.service", "Ground")
}

```

## Testing a form

### Creating, editing and deleting

Read the record again after each save. Start an edit from `Submitted`, which holds everything that the open form would send. It leaves out the version of the record, so [add it](#testing-a-stale-save) if the save must notice other changes. Shop's test adds, renames and deletes a customer:

```go title="tests/customers_test.go"
import (
	"fmt"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnAdminAddsRenamesAndDeletesACustomer(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	browser := client.ActingAs(&admin).Client
	const list = "/admin/customers"
	customers := halogentest.ResourceAt(list)
	const email = "mai@example.com"
	customers.Store(t, browser, map[string]any{
		"name": "Mai Pham", "email": email, "country": "Vietnam",
	}).AssertRedirectContains("/edit")
	mai, err := model.Query[models.Customer]().WhereEq("email", email).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	record := fmt.Sprintf("%s/%d", list, mai.ID)
	input := halogentest.ReadFormPage(t, browser.Get(record+"/edit")).Submitted()
	input["name"] = "Mai Pham Thi"
	customers.Update(t, browser, mai.ID, input).AssertRedirect(record + "/edit")
	client.AssertDatabaseHas("customers", db.Values{"id": mai.ID, "name": "Mai Pham Thi"})

	halogentest.CallAction(browser, record, "delete", nil).AssertRedirect(list)
	client.AssertModelMissing(&mai)
}

```

You may want to test a few other saves:

- To save and create another record, send the form to the resource's address with `?_another=1`.
- To save one section of the form, send it to the record's address with `?_section=1`.
- To click a [button of the form](../resources/drafts-and-publishing.md), send it with `?_button=` and the name of the button.
- For a form that saves itself, use `Autosave`. This save shows no message.

Some resources have [no pages of their own](../resources/listing-records.md), and open their forms over the list. Open the list with `?edit=<key>` or `?create=1`, and read the form in `recordModal`:

```go title="tests/categories_test.go"
import (
	"fmt"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/tests"
)

func TestAnAdminRenamesACategoryInTheList(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	category := client.Create(factories.Category)
	browser := client.ActingAs(&admin).Client
	const list = "/admin/categories"
	browser.Get(fmt.Sprintf("%s?edit=%d", list, category.ID)).AssertOK().
		AssertProp("recordModal.record.name", category.Name)

	saved := halogentest.ResourceAt(list).Update(t, browser.From(list), category.ID,
		map[string]any{"name": "Studio sound", "slug": "studio-sound"}).
		AssertRedirect(list)
	halogentest.AssertNotified(t, saved, schema.StatusSuccess, "Category saved")
	client.AssertDatabaseHas("categories", db.Values{"id": category.ID, "slug": "studio-sound"})
}

```

### Testing validation

If a request asks for JSON, wrong values answer `422`. The form in the browser works differently: it goes back to its page and shows a message on each field. To test this, send the form from its page with `SubmittedFrom`, then open the page again:

```go title="tests/validation_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestACustomerNeedsAnEmail(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff).Client
	customers := halogentest.ResourceAt("/admin/customers")
	input := map[string]any{"name": "Mai Pham", "country": "Vietnam", "email": ""}
	customers.Store(t, browser, input).AssertUnprocessable().AssertInvalid("email")

	create := browser.Get("/admin/customers/create").AssertOK()
	rejected := customers.SubmittedFrom(t, create).Store(t, browser, input).
		AssertRedirectBackWithErrors("email")
	halogentest.ReadFormPage(t, rejected).AssertHasFormErrors("email")
	halogentest.AssertNotNotified(t, rejected)
}

```

If the save must succeed, check the page with `AssertHasNoFormErrors`.

To check the values without saving them, call Laravel's `WithPrecognition` on the browser. To check a single field, also send its name in the `Precognition-Validate-Only` header.

### Testing the fields

You may check that a form has a field, and read its settings:

```go title="tests/products_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestASKUIsRequiredAndShort(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)

	page := halogentest.ReadFormPage(t, client.ActingAs(&admin).Get("/admin/products/create")).
		AssertFormFieldExists("sku").
		AssertFormFieldExists("category_id").
		AssertFormFieldVisible("featured")
	sku := page.Field("sku")
	if sku["required"] != true || sku["maxLength"] != 32.0 {
		t.Errorf("the SKU is %v", sku)
	}
}

```

Each state of a field has its own check:

- **Missing:** the browser never receives the field. Use `AssertFormFieldDoesNotExist` to check that a role can't read it.
- **Hidden:** the browser receives the field but doesn't show it. Use `AssertFormFieldHidden`, or `AssertFormFieldVisible` for a field that shows.
- **Disabled:** the field shows, but the form doesn't send it. Use `AssertFormFieldDisabled` or `AssertFormFieldEnabled`.
- **Read-only:** the user can't change the field. Use `AssertFormFieldReadOnly`.

Name a field inside another one with dots, such as `items.product_id`.

### Testing a field that changes others

This test chooses a customer, and checks that the form fills in the country:

```go title="tests/orders_test.go"

// withLiveCustomer serves the page's orders, whose customer fills the
// shipping country, in place of the shop's own. A test of the app's own panel
// leaves it out of tests.New.
func withLiveCustomer(_ testing.TB, options *laravel.Options) {
	panel := halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(shop.Notifications).
		Resources(admin.Orders(), shop.Customers())
	options.Packages[len(options.Packages)-1] = panel
}

func TestTheCustomerFillsTheCountry(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withLiveCustomer))
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)

	halogentest.ResourceAt("/admin/orders").
		FormState(map[string]any{"number": "10264"}).
		Set("customer_id", customer.ID).
		Send(t, client.ActingAs(&staff).Client).
		AssertSet("shipping_country", customer.Country)
}

```

Check that a field stays as it was with `AssertNotSet`. To read all the changes, use `Patch`.

To test the Edit form, add `Record` with the key. For the form of an action, use `ActionFormState` with the action's address.

### Testing the choices of a select

Search a [relationship select](../forms/relationship-select.md) as the user who sees it. This test finds a customer by name:

```go title="tests/orders_test.go"
import (
	"strconv"
	"testing"

	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheCustomerSelectFindsACustomerByName(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	mai := client.Create(factories.Customer, func(c *models.Customer) { c.Name = "Mai Pham" })
	client.Create(factories.Customer, func(c *models.Customer) { c.Name = "Sam Rivera" })

	client.ActingAs(&staff).
		GetJSON("/admin/orders/fields/customer_id/options?search=mai").
		AssertOK().
		AssertExactJSON([]schema.SelectOption{{Value: strconv.FormatInt(mai.ID, 10), Label: "Mai Pham"}})
}

```

You may add these to the address:

- `values[]` reads the labels of records that are already chosen.
- `parent` sends the value of the field that the choices depend on. If that field holds several values, repeat `parent[]` for each.
- `record` names the record that you edit.

Selects in other places have their own addresses:

- The choices of a filter are at `{resource}/filters/{filter}/options`. For a select in a [filter's form](../tables/filters.md#schema), use `{resource}/filters/{filter}/fields/{field}/options`.
- The choices in an action's form are at the action's address, followed by `/fields/{field}/options`.

If a select opens a table, read its rows with `ReadSelectTable`.

If the select can create a record, its form is at `{resource}/fields/{field}/option-form`. To edit a choice, add its key. After the save, check `option.value` and `option.label` in the flash.

### Testing an upload

An upload answers with a token, and the form then sends this token in place of the file. Keep the cookies of the upload for the save:

```go title="tests/uploads_test.go"
import (
	"net/url"
	"strings"
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnAdminAddsAPhotoToAProduct(t *testing.T) {
	client := tests.New(t, laraveltest.FakeDisk("local", "public"))
	user := client.Create(factories.User)
	admin := client.ActingAs(&user)
	product, err := model.Query[models.Product]().WhereEq("slug", "linen-apron").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	uploaded := admin.WithHeader("Accept", "application/json").
		Upload("/admin/uploads?"+url.Values{"resource": {"products"}, "field": {"images"}, "record": {product.Slug}}.Encode(), nil,
			webtest.FakeImage("file", "aria.png", 800, 800)).
		AssertOK()
	token := uploaded.JSON[map[string]string]()["token"]

	input := halogentest.ReadFormPage(t, admin.Get("/admin/products/linen-apron/edit")).Submitted()
	input["images"] = []string{token}
	halogentest.ResourceAt("/admin/products").
		Update(t, admin.Client, product.Slug, input).
		AssertRedirect("/admin/products/linen-apron/edit")

	saved := client.Find[models.Product](product.ID)
	images := saved.Images.V
	if len(images) != 1 || !strings.HasPrefix(images[0], "products/") {
		t.Fatalf("the product's photos are %v", images)
	}
	client.Disk("public").AssertExists(images[0])
}

```

Check that the file is on its disk, as this test does. The token alone doesn't prove that the file was kept.

### Testing a stale save

Two people may edit the same order at once. To test this, keep `record.$version` from the first page, change the order, then save with that version, using `AtVersion`:

```go title="tests/conflict_test.go"
import (
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAStaleSaveKeepsTheOtherAddress(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.ShippingCountry = "Vietnam" })
	browser := client.ActingAs(&staff).Client
	const list = "/admin/orders"
	edit := browser.Get(list + "/" + order.Number + "/edit").AssertOK()
	input := halogentest.ReadFormPage(t, edit).Submitted()
	orders := halogentest.ResourceAt(list).SubmittedFrom(t, edit).
		AtVersion(edit.Prop[schema.RecordVersion]("record.$version"))
	input["shipping_country"] = "Japan"
	orders.Update(t, browser, order.Number, input).AssertRedirect(list + "/" + order.Number + "/edit")

	input["shipping_country"] = "Thailand"
	orders.Update(t, browser, order.Number, input).
		AssertFlash("conflict.theirs.shipping_country", "Japan")
	client.AssertDatabaseHas("orders", db.Values{"id": order.ID, "shipping_country": "Japan"})
}

```

The save must write nothing. The values that the other person saved are in `conflict.theirs`. Without a version, the kit saves over any version, as `If-Match: *` does.

### Filling the form from a link

A link may open the Create page with some values already filled in. Check the customer that the form starts with:

```go title="tests/create_test.go"
import (
	"fmt"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestAnOrderStartsWithTheChosenCustomer(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	url := fmt.Sprintf("/admin/orders/create?fill[customer_id]=%d", customer.ID)
	page := halogentest.ReadFormPage(t, client.ActingAs(&staff).Get(url).AssertOK())
	if value := page.Field("customer_id")["default"]; value != float64(customer.ID) {
		t.Fatalf("expected customer %d, got %v", customer.ID, value)
	}
}

```

## Testing the View page

Check the values that the page shows, and the buttons in its header:

```go title="tests/view_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestTheViewPageShowsTheOrder(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	view := client.ActingAs(&staff).Get("/admin/orders/" + order.Number).AssertOK()
	halogentest.ReadInfolist(t, view).
		AssertInfolistEntryState("number", order.Number).
		AssertInfolistEntryExists("shipped_at")
	halogentest.AssertHeaderActionVisible(t, view, "edit")
}

```

If only some roles may see a value, open the page as a role that may not. Check that the value is gone with `AssertInfolistEntryHidden`.

To read all the settings of an entry, use `Entry`. On a list, `Keys` returns the keys of the rows in their order.

## Testing related records

A [relation manager](../resources/managing-relationships.md) shows the related records under a record. This test adds a product to an order, then reads the order's lines:

```go title="tests/items_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestStaffAddAProductToAnOrder(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	product := client.Create(factories.Product)
	browser := client.ActingAs(&staff).Client
	items := halogentest.NewRelationManager("/admin/orders/"+order.Number, "items")

	items.Store(browser, map[string]any{
		"product_id": product.ID, "quantity": 2, "unit_price": product.Price,
	}).AssertOK()

	page := items.Page(browser).AssertOK()
	halogentest.ReadRelationManager(t, page, "items").AssertCountTableRecords(1)
	page.AssertProp("relationManager:items.records.data.0.quantity", 2)
}

```

The same helper tests the rest of the table:

- Search the lines with `Search` and `Query`.
- Open and save a line with `View`, `Edit` and `Update`.
- Load only the table again with `Reload`.
- Run an action with `CallAction` or `CallBulkAction`.
- Link records with `Link`, or with `AttachWith` if the link has values of its own.
- Find the records that a user may link with `Linkable` or `LinkableTable`.

For the form of the table, it also has `Options`, `SelectTable` and `FormState`. If you need an address, use `PageURL` for the Edit page and `ViewPageURL` for the View page. `Prop` tells you where the table is among the page's values.

For a [nested resource](../resources/nested-resources.md), use the full address, such as `/admin/customers/3/orders`. Then try a record of another parent, which must answer `404`.

## Testing permissions

First check what the page offers, then send the request that it doesn't offer. The second half matters most, because a hidden button protects nothing by itself:

```go title="tests/products_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffReadTheCatalogWithoutChangingIt(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	product := client.Create(factories.Product, func(p *models.Product) { p.Name = "Cedar bedside lamp" })
	browser := client.ActingAs(&staff).Client
	const list = "/admin/products"
	record := list + "/" + product.Slug
	page := browser.Get(list+"?search=Cedar").AssertOK().AssertProp("canCreate", false)
	halogentest.ReadList(t, page).
		AssertCanSeeTableRecords(product.Slug).
		AssertRecordForbidden(schema.RecordAbilityUpdate, product.Slug)
	browser.Get(record + "/edit").AssertForbidden()
	response := browser.From(list).WithHeader("If-Match", "*").PatchJSON(record, map[string]any{"name": "Renamed"})
	halogentest.AssertNotified(t, response, schema.StatusDanger, "Only an admin changes the catalog.")
	stored := client.Find[models.Product](product.ID)
	if stored.Name != product.Name {
		t.Fatalf("name changed to %q", stored.Name)
	}
}

```

To check a single row, use `AssertRecordAllowed` and `AssertRecordForbidden` with an ability, such as `delete`. For a single cell, use `AssertCellEnabled`, `AssertCellDisabled` and `AssertCellLabel`.

### Comparing what each role sees

You may keep the fields, columns and actions that a role sees in a file. If they change, the test fails, so nobody shows a field to a role by mistake:

```go title="tests/schema_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestOrdersByRole(t *testing.T) {
	client := tests.New(t)
	manager := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Orders(), &manager, models.RoleAdmin)
	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Orders(), &staff, models.RoleStaff)
}

```

The first run writes the file in `testdata/snapshots` and passes. Commit it with the test, because a missing file fails wherever `CI` is set. After a change, the test writes the file again and fails once. Read the difference before you commit it.

The file describes the form and the table, but holds no records. It leaves out the choices of a relationship filter. Dates, secrets and defaults that depend on the user are replaced with a placeholder. To test the values themselves, send a request.

## Testing exports and imports

### Testing an export

Read the rows of the file and check them. Set the columns and records that the user picks with an `ExportChoice`:

```go title="tests/exports_test.go"
import (
	"slices"
	"testing"

	"go.laravel.com/factory"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestThePendingOrdersExportAlone(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order)
	shipped := client.Create(factories.Order.State(func(_ *factory.Faker, order *models.Order) {
		order.Status = models.OrderStatusShipped
	}))
	browser := client.ActingAs(&staff).Client

	// The seed's orders wait on the tab too, so the search keeps this one.
	rows := halogentest.ExportRows(t, browser, "/admin/orders", halogentest.ExportChoice{
		Query: "tab=pending&search=" + pending.Number,
	})
	if len(rows) != 2 || !slices.Contains(rows[1], "#"+pending.Number) {
		t.Fatalf("the file holds %q, want the header and order #%s", rows, pending.Number)
	}

	rows = halogentest.ExportRows(t, browser, "/admin/orders", halogentest.ExportChoice{
		Columns: []string{"number"},
		Keys:    []string{shipped.Number},
	})
	if want := []string{"#" + shipped.Number}; len(rows) != 2 || !slices.Equal(rows[1], want) {
		t.Errorf("the file holds %q, want the header and %q", rows, want)
	}
}

```

Set the search and the filters with `Query`. If the user picks every row but a few, name those few in `Except`. If the dialog offers formats or options, set `Format` and `Options`. To test the download itself, use `Export`, and read the file with `ReadCSV`.

### Testing an export in the queue

A large export runs [in the queue](../production/queues-and-files.md). Its first job, the plan, chooses the records and queues the jobs that write them. Fake the queue and start the export, then follow these steps:

1. Run the job that `QueuedExportPlan` returns.
2. Check how many jobs the plan queued with `AssertExportQueued`, and run them.
3. Call `RunBatchThen` if the jobs succeeded, or `RunBatchCatch` if one failed. Then run the job that `QueuedExportFinish` returns.

### Testing a format of your own

If a plugin of yours exports to [a file format of its own](../resources/exporting.md#writing-your-own-format), you may use a fake format in your tests. Create it with an ID and a file extension, as in `NewFakeExportFormat("json-lines", "jsonl")`. Then add it to the formats of the export.

After an export, check the columns and the number of rows with `AssertWrote`. If the export must write no file, use `AssertNothingWritten`.

### Testing an import

Test a single row first, which needs no file. Include a row that must be refused, and check the reason:

```go title="tests/rows_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestASignUpSheetAddsItsCustomers(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	mapping := map[string]string{"name": "Full name"}

	added, err := halogentest.ImportRow(t, client.Context(), "admin", "", "customers", &staff, [][2]string{
		{"Full name", "Mai Pham"},
		{"Email", "mai@example.com"},
		{"Country", "Vietnam"},
	}, mapping)
	if err != nil {
		t.Fatal(err)
	}
	if added != halogentest.ImportOutcomeImported() {
		t.Errorf("Mai's row is %s", added)
	}

	refused, err := halogentest.ImportRow(t, client.Context(), "admin", "", "customers", &staff, [][2]string{
		{"Full name", "Sam Rivera"},
		{"Email", "not an address"},
		{"Country", "Canada"},
	}, mapping)
	if err != nil {
		t.Fatal(err)
	}
	if want := halogentest.ImportOutcomeFailed("The email field must be a valid email address."); refused != want {
		t.Errorf("Sam's row is %s, want %s", refused, want)
	}
}

```

If the import has options of its own, pass them with `ImportRowWith`, or with `ImportWith` for a file.

Then send a whole file once:

```go title="tests/imports_test.go"
import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestASignUpSheetIsImported(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	sheet := "Full name,Email,Country\nMai Pham,mai@example.com,Vietnam\n"

	browser := client.ActingAs(&staff).From("/admin/customers").Client
	halogentest.Import(browser, "/admin/customers", "sign-ups.csv", []byte(sheet), map[string]string{"name": "Full name"}).
		AssertRedirect("/admin/customers")
	mai, err := model.Query[models.Customer]().WhereEq("email", "mai@example.com").First(client.Context())
	if err != nil {
		t.Fatalf("Mai isn't imported: %v", err)
	}
	if mai.Country != "Vietnam" {
		t.Errorf("Mai lives in %q, want Vietnam", mai.Country)
	}
}

```

If you fake the queue, check the import with `AssertImportQueued`.

An import that [survives a restart](../production/queues-and-files.md#preparing-for-imports) runs as a workflow. Start it in your test with `RunImportWorkflow`. The workflow stops each time it waits for its jobs, and your test continues it:

1. Fake the queue, and run the jobs of the batch that `AssertImportQueued` returns.
2. Call `RunBatchFinally` with this batch.
3. Call `Advance` on the workflow, then `AssertCompleted`.

## Testing pages and widgets

### Testing the dashboard

Widgets load their numbers after the page. This test loads them, and compares the counts before and after three orders:

```go title="tests/dashboard_test.go"
import (
	"slices"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin/widgets"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheDashboardCountsTheMonthsOrdersByStatus(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	before := halogentest.ChartData[widgets.OrdersByStatus](t, client.ActingAs(&staff).Get("/admin"))
	client.Create(factories.Order)
	client.Create(factories.Order)
	client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusCancelled })

	home := client.ActingAs(&staff).Get("/admin").
		AssertOK().
		AssertProp("dashboard.url", "/admin")
	halogentest.AssertWidgetVisible[widgets.ShopOverview](t, home)
	halogentest.AssertWidgetVisible[widgets.RevenuePerWeek](t, home)

	overview := halogentest.StatsOverviewData[widgets.ShopOverview](t, home)
	if overview.Stats[0].Label != "Revenue" {
		t.Errorf("the overview opens on %s", overview.Stats[0].Label)
	}

	statuses := halogentest.ChartData[widgets.OrdersByStatus](t, home)
	if statuses.Labels[0] != "Pending" {
		t.Errorf("the statuses start with %s", statuses.Labels[0])
	}
	added := make([]float64, len(statuses.Datasets[0].Data))
	for i, count := range statuses.Datasets[0].Data {
		added[i] = count - before.Datasets[0].Data[i]
	}
	if !slices.Equal(added, []float64{2, 0, 0, 0, 1}) {
		t.Errorf("the new orders count as %v by status", added)
	}
}

```

Each kind of widget has its own helper: `StatsOverviewData`, `ChartData`, `TableWidgetData` or `CustomWidgetData`.

If a role may not see a widget, check this with `AssertWidgetHidden`. If the dashboard has filters, their values are in `filters`, and the labels of the chosen records are in `optionLabels`. Wrong values are in `filterErrors`.

### Testing a page with a form

This test sends the profile page without a name, and finds the message on the field:

```go title="tests/profile_test.go"
import (
	"net/url"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestAnEmptyNameGoesBackToItsField(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	const profile = "/admin/profile"

	refused := client.ActingAs(&staff).From(profile).
		Patch(profile, url.Values{"name": {""}}).
		AssertRedirectBackWithErrors("name")
	halogentest.ReadFormPage(t, refused).AssertHasFormErrors("name")
	halogentest.AssertNotNotified(t, refused)
}

```

You may also check these values of the page:

- `page.submit` is true if the page has a form to save.
- `page.submitDenial` holds the reason if this user may not save it.
- `subNavigation` holds the links to the other pages of a record or a cluster.

A [record page](../resources/record-pages.md) also has its record in `record`. You may read a whole page into its type with `ReadPage`.

### Testing a render hook

If a [render hook](../customization/render-hooks.md) computes its values on each request, check them with `AssertRenderHookProps`. It compares the values with the schema file of the component.

## Available methods

| Option | Method | Does |
|---|---|---|
| Open a page | `Get` | Open a page of the resource. |
| Address | The address | Get the address of a page. |
| Read a page | `ReadList`, `ReadFormPage`, `ReadInfolist`, `ReadPage` | Check the page by your model's fields. |
| Page values | `AssertProp`, `AssertPropMissing` | Check any value of the page. |
| List query | The address | Search, sort and filter the list. |
| Lens, parent | The address | Open a lens, a nested resource or a cluster. |
| Global search | `GlobalSearch`, `AssertGlobalSearch`, `AssertGlobalSearchGroup`, `AssertGlobalSearchGroupMissing`, `AssertGlobalSearchResultURL`, `AssertGlobalSearchResultMissing` | Search the whole panel. |
| Rows | `AssertCanSeeTableRecords`, `AssertCanNotSeeTableRecords`, `AssertCountTableRecords`, `Keys` | Check the rows and how many match. |
| Columns, filters | `AssertTableColumnExists`, `AssertTableFilterExists` | Check what the list has. |
| Late rows | `LoadTable` | Load what the page leaves for later. |
| Saved views | `SaveView`, `UpdateView`, `DeleteView`, `SavedView`, `SavedViews`, `AssertSavedViewMissing` | Test a saved view. |
| Cells, order | `UpdateColumn`, `Reorder`, `Move`, `TableRecordVersion` | Change a cell, the order of the rows or a row's place in a tree. |
| Save | `Store`, `Update`, `Autosave` | Save a record. |
| Form values | `Submitted`, `SubmittedFrom` | Send the form as the browser does. |
| Errors | `AssertHasFormErrors`, `AssertHasNoFormErrors` | Check the messages on the form. |
| Check without saving | `WithPrecognition` | Validate and save nothing. |
| Field | `Field`, `AssertFormFieldExists`, `AssertFormFieldDoesNotExist` | Read a field, or check that it's there. |
| Field state | `AssertFormFieldVisible`, `AssertFormFieldHidden`, `AssertFormFieldEnabled`, `AssertFormFieldDisabled`, `AssertFormFieldReadOnly` | Check how a field shows. |
| Field path | Dots | Name a field inside another. |
| Change a field | `FormState`, `Set`, `Record` | Change a field that updates others. |
| Field changes | `Patch`, `AssertSet`, `AssertNotSet` | Check what the change filled. |
| Choices | The address, `ReadSelectTable` | Read the choices of a select. |
| Create a choice | The address | Create or edit a choice. |
| Upload | `Upload` | Send a file. |
| View page | `Entry`, `AssertInfolistEntryExists`, `AssertInfolistEntryHidden`, `AssertInfolistEntryState` | Check a value on the View page. |
| Entry name | A string | Name an entry that isn't a column. |
| Related records | `NewRelationManager`, `ReadRelationManager` | Test a relation manager. |
| Row permissions | `AssertRecordAllowed`, `AssertRecordForbidden` | Check what the user may do with a row. |
| Cell permissions | `AssertCellEnabled`, `AssertCellDisabled`, `AssertCellLabel` | Check one cell. |
| Snapshot | `AssertSchemaSnapshot` | Compare what a role sees with a file. |
| Export | `Export`, `ExportRows`, `ReadCSV` | Test an export. |
| Queued export | `AssertExportQueued`, `QueuedExportPlan`, `QueuedExportFinish`, `RunBatchThen`, `RunBatchCatch` | Test an export in the queue. |
| Export format | `NewFakeExportFormat`, `AssertWrote`, `AssertNothingWritten` | Stand in for your own format. |
| Import | `Import`, `ImportWith`, `ImportRow`, `ImportRowWith`, `AssertImportQueued` | Test an import. |
| Import workflow | `RunImportWorkflow` | Run a durable import, up to its next jobs. |
| Pages | `Get`, `Patch` | Open and save a page. |
| Widgets | `StatsOverviewData`, `ChartData`, `TableWidgetData`, `CustomWidgetData`, `AssertWidgetVisible`, `AssertWidgetHidden` | Check a widget. |
| Render hook | `AssertRenderHookProps` | Check the values of a render hook. |
