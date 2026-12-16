package admin_test

import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestReorderingTheMenuKeepsTheCategoryTree(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	const list = "/admin/categories"
	keys := []any{"2", "1", "3", "4", "7", "8", "5", "6"}
	halogentest.Reorder(client.ActingAs(&staff).Client.WithoutRedirects(), list, keys...).AssertForbidden()
	halogentest.Reorder(client.ActingAs(&admin).Client.From(list).WithoutRedirects(), list, keys...).AssertFound()
	page := client.ActingAs(&admin).Get(list).AssertOK()
	page.AssertProp("records.data.0.name", "Kitchen").AssertProp("records.data.4.name", "Coffee")
	coffee, err := model.Query[models.Category]().WhereEq("slug", "coffee").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if coffee.Position != 5 || coffee.ParentID == nil || *coffee.ParentID != 2 {
		t.Fatalf("Coffee should be fifth, under Kitchen, got %+v", coffee)
	}
}

func TestTheTeamSharesAnOrderQueueGroupedByStatus(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	const list = "/admin/orders"
	orders := halogentest.ResourceAt(list)
	view := halogentest.View{Name: "By status", Query: "group=status&page=2", Shared: true, IsDefault: true}
	orders.SaveView(t, client.ActingAs(&admin).Client.From(list).WithoutRedirects(), view).AssertFound()
	client.ActingAs(&admin).Client.WithoutRedirects().Get(list).AssertRedirect(list + "?group=status")
	colleague := client.ActingAs(&staff).Client.WithoutRedirects()
	shared := halogentest.SavedView(t, colleague.Get(list).AssertOK(), view.Name)
	if shared.IsOwn || !shared.Shared || !shared.IsDefault || shared.State.Query != "group=status" {
		t.Fatalf("unexpected team view %+v", shared)
	}
	orders.SaveView(t, colleague.From(list), view).AssertForbidden()
	queue := colleague.Get(list + "?" + shared.State.Query).AssertOK()
	queue.AssertProp("groups.0.title", "Pending")
	queue.ReloadOnly("allSummaries").AssertProp("allSummaries.number.count", 320)
	pending, err := model.Query[models.Order]().WhereEq("status", models.OrderStatusPending).Count(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	queue.AssertProp("groups.0.summaries.number.count", pending)
}

func TestTheStockCellChecksTheProductForm(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	browser := client.ActingAs(&admin).Client.WithoutRedirects().From("/admin/products")
	const record = "/admin/products/aria-wireless-headphones"
	halogentest.UpdateColumn(browser, record, "stock", -1, nil).AssertUnprocessable().AssertInvalid("stock")
	halogentest.UpdateColumn(browser, record, "stock", 30, nil).AssertFound()
	halogentest.UpdateColumn(browser, record, "status", "archived", nil).AssertFound()
	product, err := model.Query[models.Product]().WhereEq("slug", "aria-wireless-headphones").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if product.Stock != 30 || product.Status != models.ProductStatusArchived {
		t.Fatalf("stock %d, status %s", product.Stock, product.Status)
	}
}

func TestTheOrderItemFooterCountsUnitsAcrossPages(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	items, err := model.Query[models.OrderItem]().Get(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	var units int64
	for _, item := range items {
		units += int64(item.Quantity)
	}
	footer := client.ActingAs(&admin).Get("/admin/order-items").AssertOK().ReloadOnly("allSummaries")
	footer.AssertProp("allSummaries.quantity.sum", units)
	footer.AssertProp("allSummaries.quantity.average", float64(units)/float64(len(items)))
}

func TestTheStoresMenuOpensWithATopLevelCategory(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	const list = "/admin/categories"
	browser := client.ActingAs(&admin).Client.From(list)
	halogentest.Reorder(browser.WithoutRedirects(), list, "5", "1", "2", "3", "4", "6", "7", "8").AssertForbidden()
	first, err := model.Query[models.Category]().OrderBy("position").OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if first.Name != "Audio" {
		t.Fatalf("a refused reorder put %s first", first.Name)
	}
	page := halogentest.Reorder(browser, list, "2", "1", "3", "4", "5", "6", "7", "8").AssertOK()
	toasts := halogentest.Toasts(t, page)
	if len(toasts) != 1 || toasts[0].Title != "Kitchen opens the store's menu" {
		t.Fatalf("expected the menu's first category in a toast, got %+v", toasts)
	}
}
