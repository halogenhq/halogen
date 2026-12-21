package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin/widgets"
	"shop/database/factories"
	overview "shop/docs/getting-started/tutorial-actions/dashboard/overview"
	revenue "shop/docs/getting-started/tutorial-actions/dashboard/revenue"
	"shop/docs/getting-started/tutorial/admin"
	initial "shop/docs/getting-started/tutorial/products/policies"
	"shop/docs/getting-started/tutorial/set-up/bootstrap"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTeamDashboard(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages, options.Commands = nil, nil
		bootstrap.Register(options)
	}))
	for _, email := range []string{"admin@example.com", "staff@example.com"} {
		browser := client.Client.NewBrowser().WithoutRedirects()
		browser.PostJSON("/admin/login", map[string]any{"email": email, "password": "password"}).AssertRedirect("/admin")
		browser.Get("/admin").AssertOK().AssertProp("dashboard.url", "/admin")
	}
}

func TestCatalogBeforeRoles(t *testing.T) {
	products := admin.Products().Policy(halogen.Policy[models.Product, models.User]{
		ViewAny: initial.ViewAnyProducts, Create: initial.CreateProduct, Update: initial.UpdateProduct, Delete: initial.DeleteProduct,
	})
	categories := admin.Categories().Policy(halogen.Policy[models.Category, models.User]{
		ViewAny: initial.ViewAnyCategories, Create: initial.CreateCategory, Update: initial.UpdateCategory, Delete: initial.DeleteCategory,
	})
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(products, categories)
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	client.ActingAs(&staff).Get("/admin/products/create").AssertOK()
	client.ActingAs(&staff).Get("/admin/categories").AssertOK().AssertProp("canCreate", true)
}

func TestCatalogAfterRoles(t *testing.T) {
	restricted := New(t)
	member := restricted.Create(factories.User.State(factories.Staff))
	restricted.ActingAs(&member).Get("/admin/products/create").AssertForbidden()
}

func TestViewAndDashboard(t *testing.T) {
	client := New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	item := client.Create(factories.OrderItem)
	other := client.Create(factories.OrderItem)
	order := client.Find[models.Order](item.OrderID)
	browser := client.ActingAs(&staff)
	manager := halogentest.NewRelationManager("/admin/orders/"+order.Number, "items")
	page := browser.Get(manager.ViewPageURL()).AssertOK()
	halogentest.ReadInfolist(t, page).AssertInfolistEntryState("number", order.Number)
	halogentest.ReadRelationManager(t, page, "items").AssertCanSeeTableRecords(item.ID).AssertCanNotSeeTableRecords(other.ID)
	home := browser.Get("/admin").AssertOK()
	stats := halogentest.StatsOverviewData[widgets.ShopOverview](t, home)
	weeks := halogentest.ChartData[widgets.RevenuePerWeek](t, home)
	statuses := halogentest.ChartData[widgets.OrdersByStatus](t, home)
	if len(stats.Stats) != 4 || len(weeks.Labels) != 16 || len(statuses.Labels) != 5 {
		t.Fatal("expected four stats, sixteen weeks and five statuses")
	}
}

func TestDashboardSteps(t *testing.T) {
	for _, dashboard := range []*halogen.Dashboard[models.User, struct{}]{overview.ShopDashboard(), revenue.ShopDashboard()} {
		halogentest.AssertPanelBoots(t, halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Dashboards(dashboard))
	}
}
