// Package billing runs the panel of the Go edition's page "Require a tenant
// subscription" apart from the other samples, since the subscriptions table it
// migrates needs a test database of its own.
package billing

import (
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	"shop/docs/tenancy/billing/admin"
	categories "shop/docs/tenancy/billing/categories"
	"shop/docs/tenancy/billing/migrations"
	billing "shop/docs/tenancy/billing/models"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestAStoreWithoutASubscriptionGoesToBilling(t *testing.T) {
	categoriesResource := categories.Categories()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Migrations = append(o.Migrations, migrations.All...)
		o.Packages = append(o.Packages, admin.Panel().Resources(categoriesResource))
	}))
	ctx := client.Context()
	audio, books := models.Store{Name: "Audio", Slug: "audio"}, models.Store{Name: "Books", Slug: "books"}
	for _, store := range []*models.Store{&audio, &books} {
		if err := model.Create(ctx, store); err != nil {
			t.Fatal(err)
		}
	}
	if err := model.Create(ctx, &billing.Subscription{StoreID: books.ID, EndsAt: time.Now().Add(24 * time.Hour)}); err != nil {
		t.Fatal(err)
	}
	user := client.Create(factories.User)
	member := client.ActingAs(&user).WithoutRedirects()
	member.Get("/shops/audio").AssertRedirect("/shops/audio/billing")
	member.WithHeader("Accept", "application/json").Get("/shops/audio").AssertStatus(402)
	member.Get("/shops/audio/billing").AssertRedirect("https://billing.example.com/portal/audio")
	member.Get("/shops/audio/categories").AssertOK()
	member.Get("/shops/books").AssertOK()
}

func TestTheBootRefusesARequirementWithoutAProvider(t *testing.T) {
	err := halogen.NewPanel("shops", policies.ViewPanel()).Renderer(react.New()).Tenant[models.Store]().RequiresTenantSubscription().Check()
	if err == nil || !strings.Contains(err.Error(), "TenantBillingProvider") {
		t.Fatalf("the boot error is %v", err)
	}
	t.Log(err)
}
